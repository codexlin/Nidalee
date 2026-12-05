import { readonly, shallowRef } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getChampionName } from '@/lib'
import { opggRuneSelection } from '@/shared/models/opggRecommendation'
import { useBuildPresetStore } from '@/shared/stores/features/buildPresetStore'
import {
  cloneRuneSelection,
  validateRuneSelection,
  type BuildPreset,
  type BuildTarget,
  type RecommendedRuneSnapshot,
  type RuneSelection
} from '@/shared/models/buildPreset'

export interface RecommendationContext {
  target: BuildTarget
  region: string
  mode: string
  tier: string
}

export function runeSelectionFromOpgg(perk: OpggPerk): RuneSelection {
  const selection = opggRuneSelection(perk)
  const validationError = validateRuneSelection(selection)
  if (validationError) throw new Error(`推荐符文不完整：${validationError}`)

  return selection
}

export function runeSnapshotFromOpgg(perk: OpggPerk, context: RecommendationContext): RecommendedRuneSnapshot {
  const selection = runeSelectionFromOpgg(perk)

  return {
    target: {
      ...context.target,
      championName: context.target.championName || getChampionName(context.target.championId)
    },
    selection,
    source: {
      kind: 'opgg',
      provider: 'opgg',
      region: context.region,
      mode: context.mode,
      tier: context.tier,
      capturedAt: Date.now()
    }
  }
}

export function useBuildApplication() {
  const presetStore = useBuildPresetStore()
  const applying = shallowRef(false)
  const lastError = shallowRef<string | null>(null)
  const lastAppliedLabel = shallowRef<string | null>(null)

  async function applyRuneSelection(pageLabel: string, selection: RuneSelection): Promise<string> {
    const validationError = validateRuneSelection(selection)
    if (validationError) throw new Error(validationError)

    const label = pageLabel.trim()
    applying.value = true
    lastError.value = null
    try {
      const result = await invoke<string>('apply_rune_selection', {
        pageLabel: label,
        selection: cloneRuneSelection(selection)
      })
      lastAppliedLabel.value = label
      return result
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
      throw error instanceof Error ? error : new Error(lastError.value)
    } finally {
      applying.value = false
    }
  }

  async function applyPreset(preset: BuildPreset): Promise<string> {
    const result = await applyRuneSelection(preset.name, preset.components.runes)
    try {
      await presetStore.recordUsage(preset.id)
    } catch (error) {
      console.warn('[BuildApplication] 符文已应用，但使用次数保存失败:', error)
    }
    return result
  }

  async function applyRecommendation(championId: number, perk: OpggPerk): Promise<string> {
    return applyRuneSelection(getChampionName(championId), runeSelectionFromOpgg(perk))
  }

  return {
    applying: readonly(applying),
    lastError: readonly(lastError),
    lastAppliedLabel: readonly(lastAppliedLabel),
    applyRuneSelection,
    applyPreset,
    applyRecommendation
  }
}
