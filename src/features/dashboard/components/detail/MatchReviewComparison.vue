<script setup lang="ts">
import { CircleHelp } from 'lucide-vue-next'

import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { getChampionIconUrl, getChampionName } from '@/lib'

const props = defineProps<{
  comparison: OpponentCompareCard | null
  me?: ParticipantInfo
  opponent?: ParticipantInfo
}>()

const players = computed(() => {
  const comparison = props.comparison
  if (!comparison) return []
  return [
    { role: '我', championId: comparison.myChampionId, name: props.me?.summonerName },
    { role: '对位', championId: comparison.opponentChampionId, name: props.opponent?.summonerName }
  ]
})

const phaseMetrics = [
  { label: '经济差', key: 'goldDiff' },
  { label: '补刀差', key: 'csDiff' },
  { label: '经验差', key: 'xpDiff' }
] as const

const numberFormat = new Intl.NumberFormat('zh-CN', { signDisplay: 'exceptZero' })
const formatSigned = (value: number) => numberFormat.format(Math.round(value))
const formatCompact = (value: number) => (Math.abs(value) >= 1000 ? `${(value / 1000).toFixed(1)}k` : String(value))

function compareTone(value: number) {
  if (value > 0) return 'text-emerald-700 dark:text-emerald-400'
  if (value < 0) return 'text-rose-700 dark:text-rose-400'
  return 'text-foreground'
}

function kda(stats: ParticipantInfo['stats']) {
  return ((stats.kills + stats.assists) / Math.max(1, stats.deaths)).toFixed(1)
}

const finalMetrics = computed(() => {
  if (!props.me || !props.opponent) return []
  const me = props.me.stats
  const opponent = props.opponent.stats
  return [
    { label: 'KDA', mine: kda(me), theirs: kda(opponent) },
    {
      label: '对英雄伤害',
      mine: formatCompact(me.totalDamageDealtToChampions),
      theirs: formatCompact(opponent.totalDamageDealtToChampions)
    },
    { label: '经济', mine: formatCompact(me.goldEarned), theirs: formatCompact(opponent.goldEarned) },
    { label: '视野得分', mine: me.visionScore ?? '—', theirs: opponent.visionScore ?? '—' }
  ]
})
</script>

<template>
  <section class="flex min-w-0 flex-col gap-2">
    <h4 class="flex min-h-8 items-center text-sm font-bold">对位比较</h4>
    <div v-if="comparison" class="surface-inset divide-y divide-border/50 px-3 sm:px-4">
      <div class="grid grid-cols-2 gap-3 py-3">
        <div v-for="player in players" :key="player.role" class="flex min-w-0 items-center gap-2">
          <Avatar class="size-9 shrink-0 rounded-lg border border-border/60" aria-hidden="true">
            <AvatarImage v-if="player.championId" :src="getChampionIconUrl(player.championId)" alt="" />
            <AvatarFallback class="rounded-lg">
              <CircleHelp class="size-4 text-muted-foreground" />
            </AvatarFallback>
          </Avatar>
          <div class="min-w-0">
            <p class="truncate text-sm font-medium">
              <span class="me-1 text-xs text-muted-foreground">{{ player.role }}</span>
              {{ player.championId ? getChampionName(player.championId) : '未知英雄' }}
            </p>
            <p
              v-if="player.name && player.name !== '未知玩家'"
              class="truncate text-xs text-muted-foreground"
              :title="player.name"
            >
              {{ player.name }}
            </p>
          </div>
        </div>
      </div>

      <section v-if="comparison.phases.length" class="flex flex-col gap-1.5 py-3">
        <h5 class="text-sm font-bold">综合对位差</h5>
        <p class="text-xs text-muted-foreground">各阶段末的经济、补刀与经验加权对比</p>
        <table class="w-full table-fixed text-right text-xs tabular-nums">
          <thead class="text-muted-foreground">
            <tr>
              <th scope="col" class="w-18 py-1 text-left font-medium">指标</th>
              <th v-for="phase in comparison.phases" :key="phase.phase" scope="col" class="py-1 font-medium">
                {{ phase.label }}
              </th>
            </tr>
          </thead>
          <tbody class="divide-y divide-border/50">
            <tr>
              <th scope="row" class="py-1 text-left font-medium">综合差</th>
              <td
                v-for="phase in comparison.phases"
                :key="phase.phase"
                class="py-1 text-sm font-bold"
                :class="compareTone(Math.round(phase.overallAdvantagePct))"
              >
                {{ formatSigned(phase.overallAdvantagePct) }}%
              </td>
            </tr>
            <tr v-for="metric in phaseMetrics" :key="metric.key">
              <th scope="row" class="py-1 text-left font-medium text-muted-foreground">{{ metric.label }}</th>
              <td v-for="phase in comparison.phases" :key="phase.phase" class="py-1">
                {{ formatSigned(phase[metric.key]) }}
              </td>
            </tr>
          </tbody>
        </table>
      </section>

      <section v-if="finalMetrics.length" class="flex flex-col gap-1.5 py-3">
        <h5 class="text-sm font-bold">全场数据</h5>
        <table class="w-full table-fixed text-right text-xs tabular-nums">
          <thead class="text-muted-foreground">
            <tr>
              <th scope="col" class="w-24 py-1 text-left font-medium">指标</th>
              <th scope="col" class="py-1 font-medium">我</th>
              <th scope="col" class="py-1 font-medium">对位</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-border/50">
            <tr v-for="metric in finalMetrics" :key="metric.label">
              <th scope="row" class="py-1 text-left font-medium text-muted-foreground">{{ metric.label }}</th>
              <td class="py-1">{{ metric.mine }}</td>
              <td class="py-1">{{ metric.theirs }}</td>
            </tr>
          </tbody>
        </table>
      </section>
    </div>
    <p v-else class="surface-inset px-3 py-3 text-sm text-muted-foreground">本局未能识别同位置对手。</p>
  </section>
</template>
