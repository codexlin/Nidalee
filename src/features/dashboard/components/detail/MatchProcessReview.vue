<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

import { Badge } from '@/components/ui/badge'
import { Spinner } from '@/components/ui/spinner'

import MatchReviewComparison from './MatchReviewComparison.vue'
import MatchReviewTimeline from './MatchReviewTimeline.vue'

const props = defineProps<{
  gameId: number | null
  puuid: string | null
  cachedEvidence: MatchEvidence | null
  participants?: ParticipantInfo[] | null
  myParticipantId?: number | null
}>()

const loading = ref(false)
const error = ref<string | null>(null)
const review = shallowRef<GameProcessReview | null>(null)

const insight = computed(() => review.value?.insight ?? null)
const opponentCompare = computed(() => review.value?.opponentCompare ?? null)
const myParticipant = computed(() => props.participants?.find((p) => p.participantId === props.myParticipantId))
const opponentParticipant = computed(() => {
  const id = opponentCompare.value?.opponentParticipantId
  return props.participants?.find((p) => p.participantId === id)
})

const highlights = computed(() => {
  const chips: { label: string; tone?: string }[] = []
  const death = insight.value?.deathBreakdown
  if (death && death.totalDeaths > 0) {
    const breakdown = [
      { count: death.gankOrMulti, label: '多人集火' },
      { count: death.solo, label: '被单杀' },
      { count: death.towerOrMinion, label: '塔刀或处决' }
    ].sort((a, b) => b.count - a.count)
    const top = breakdown[0]
    if (top.count > 0) {
      chips.push({
        label: `${death.totalDeaths} 次阵亡中 ${top.count} 次${top.label}`,
        tone: 'bg-amber-500/10 text-amber-800 dark:text-amber-300'
      })
    }
  }

  const objectives = insight.value?.objectiveProcess
  if (objectives) {
    const seen = objectives.dragonsSeen + objectives.heraldsSeen + objectives.baronsSeen
    const taken = objectives.dragonsTaken + objectives.heraldsTaken + objectives.baronsTaken
    const missed = objectives.dragonsMissed + objectives.heraldsMissed + objectives.baronsMissed
    if (seen > 0) chips.push({ label: `参与大型资源 ${taken}/${seen}` })
    if (missed > 0) chips.push({ label: `敌方获取时未参与 ${missed} 次` })
  }

  return chips
})

const topActions = computed(() => insight.value?.actions.slice(0, 2) ?? [])

watch(
  () => [props.gameId, props.puuid, props.cachedEvidence?.gameId] as const,
  async ([gameId, puuid], _, onCleanup) => {
    let stale = false
    onCleanup(() => {
      stale = true
    })
    review.value = null
    error.value = null
    loading.value = false

    if (gameId === null) return
    if (!puuid) {
      error.value = '未找到当前召唤师，无法做过程复盘。'
      return
    }

    loading.value = true
    try {
      const result = await invoke<GameProcessReview>('get_game_process_review', {
        puuid,
        gameId,
        cachedEvidence: props.cachedEvidence
      })
      if (!stale) review.value = result
    } catch (err: unknown) {
      if (!stale) error.value = (err instanceof Error ? err.message : String(err)) || '过程复盘加载失败'
    } finally {
      if (!stale) loading.value = false
    }
  },
  { immediate: true }
)
</script>

<template>
  <section class="surface-raised @container flex min-w-0 flex-col gap-4 p-4">
    <header class="flex items-baseline justify-between gap-2">
      <h3 class="text-lg font-bold">过程复盘</h3>
      <span v-if="review?.fromCache" class="text-xs text-muted-foreground">来自缓存</span>
    </header>

    <p v-if="loading" class="flex items-center gap-2 border-t border-border/60 pt-3 text-sm text-muted-foreground">
      <Spinner class="size-4 text-primary" />
      正在整理本局过程…
    </p>
    <p v-else-if="error" class="border-t border-border/60 pt-3 text-sm text-muted-foreground" role="alert">
      {{ error }}
    </p>
    <template v-else-if="review && insight">
      <p v-if="insight.degradationMessage" class="border-t border-border/60 pt-3 text-sm text-muted-foreground">
        {{ insight.degradationMessage }}
      </p>
      <template v-if="insight.hasTimeline">
        <section v-if="highlights.length || topActions.length" class="surface-inset flex flex-col gap-2.5 px-4 py-3">
          <h4 class="text-sm font-bold">本局要点与建议</h4>
          <div v-if="highlights.length" class="flex flex-wrap gap-1.5">
            <Badge
              v-for="highlight in highlights"
              :key="highlight.label"
              variant="outline"
              class="min-h-6 rounded-xl px-2 text-xs font-medium whitespace-normal tabular-nums"
              :class="highlight.tone ?? 'bg-muted/50 text-muted-foreground'"
            >
              {{ highlight.label }}
            </Badge>
          </div>
          <ul v-if="topActions.length" class="flex flex-col gap-2">
            <li v-for="action in topActions" :key="action.key" class="text-sm leading-relaxed">
              <span class="font-medium">{{ action.title }}</span>
              <span class="ms-2 text-muted-foreground">{{ action.detail }}</span>
            </li>
          </ul>
        </section>

        <div class="grid min-w-0 items-start gap-4 @min-[49rem]:grid-cols-[minmax(0,1.05fr)_minmax(0,1fr)]">
          <MatchReviewTimeline :moments="review.keyMoments" />
          <MatchReviewComparison :comparison="opponentCompare" :me="myParticipant" :opponent="opponentParticipant" />
        </div>
      </template>
    </template>
  </section>
</template>
