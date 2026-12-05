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

type ChooseRunePage = (limit: RunePageLimit) => Promise<string | null>

function isRunePageLimit(error: unknown): error is RunePageLimit {
  return (
    typeof error === 'object' &&
    error !== null &&
    'kind' in error &&
    error.kind === 'runePageLimit' &&
    'message' in error &&
    typeof error.message === 'string' &&
    'pages' in error &&
    Array.isArray(error.pages)
  )
}

export function useBuildApplication(chooseRunePage?: ChooseRunePage) {
  const presetStore = useBuildPresetStore()
  const applying = shallowRef(false)
  const lastError = shallowRef<string | null>(null)
  const lastAppliedLabel = shallowRef<string | null>(null)

  async function applyRuneSelection(pageLabel: string, selection: RuneSelection): Promise<string | null> {
    const validationError = validateRuneSelection(selection)
    if (validationError) throw new Error(validationError)
    if (applying.value) throw new Error('正在应用符文')
    applying.value = true
    lastError.value = null
    const input = { pageLabel: pageLabel.trim(), selection: cloneRuneSelection(selection) }
    try {
      let result: string
      try {
        result = await invoke<string>('apply_rune_selection', input)
      } catch (error) {
        if (!isRunePageLimit(error) || !chooseRunePage || !error.pages.length) throw error
        const replacementRevision = await chooseRunePage(error)
        if (replacementRevision === null) return null
        result = await invoke<string>('apply_rune_selection', { ...input, replacementRevision })
      }
      lastAppliedLabel.value = input.pageLabel
      return result
    } catch (error) {
      lastError.value = error instanceof Error || isRunePageLimit(error) ? error.message : String(error)
      throw error instanceof Error ? error : new Error(lastError.value)
    } finally {
      applying.value = false
    }
  }

  async function applyPreset(preset: BuildPreset): Promise<string | null> {
    const result = await applyRuneSelection(preset.name, preset.components.runes)
    if (result === null) return null
    try {
      await presetStore.recordUsage(preset.id)
    } catch (error) {
      console.warn('[BuildApplication] 符文已应用，但使用次数保存失败:', error)
    }
    return result
  }

  async function applyRecommendation(championId: number, perk: OpggPerk): Promise<string | null> {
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
