<script setup lang="ts">
import { ChevronDown } from 'lucide-vue-next'

import { Button } from '@/components/ui/button'
import { useFormatters } from '@/shared/composables/utils/useFormatters'

const props = defineProps<{ moments: ProcessKeyMoment[] }>()
const { formatGameTime } = useFormatters()
const expanded = ref(false)
const timelineId = useId()

const dragonNames = new Map([
  ['AIR_DRAGON', '云端亚龙'],
  ['EARTH_DRAGON', '山脉亚龙'],
  ['FIRE_DRAGON', '炼狱亚龙'],
  ['WATER_DRAGON', '海洋亚龙'],
  ['HEXTECH_DRAGON', '海克斯科技亚龙'],
  ['CHEMTECH_DRAGON', '炼金科技亚龙'],
  ['ELDER_DRAGON', '远古巨龙']
])

function isResourceMoment(moment: ProcessKeyMoment) {
  return /^(参与|错过|己方)/.test(moment.label)
}

const momentsByTime = computed(() => [...props.moments].sort((a, b) => a.timestampMs - b.timestampMs))
const highlights = computed(() => {
  const events = momentsByTime.value
  const resources = events.filter(isResourceMoment)
  const otherEvents = events.filter((moment) => !isResourceMoment(moment))
  const previewCount = 4
  const preview = new Set([
    ...resources.slice(0, previewCount - Math.min(2, otherEvents.length)),
    ...otherEvents.slice(0, previewCount - Math.min(2, resources.length))
  ])
  return events.filter((moment) => preview.has(moment))
})

const rows = computed(() => {
  const events = expanded.value ? momentsByTime.value : highlights.value
  return events.map((moment) => {
    const detail = moment.detail?.trim()
    // 旧事件在没有位置时会把资源类型放在 detail 中。
    const resourceCode = detail && isResourceMoment(moment) && /^[A-Z][A-Z0-9_]*$/.test(detail) ? detail : null
    const dragon = resourceCode ? dragonNames.get(resourceCode) : undefined
    let label = dragon ? moment.label.replace('小龙', dragon) : moment.label
    if (label.startsWith('错过')) label = `敌方拿下${label.slice(2)}`
    if (label.startsWith('参与')) label = `参与击杀${label.slice(2)}`

    const seconds = Math.max(0, Math.floor(moment.timestampMs / 1000))
    return {
      label,
      seconds,
      time: formatGameTime(seconds),
      myActivity: resourceCode ? null : detail,
      opponentActivity: moment.opponentDetail,
      tone: moment.label.startsWith('参与')
        ? 'bg-emerald-500'
        : moment.label.startsWith('错过')
          ? 'bg-rose-500'
          : isResourceMoment(moment)
            ? 'bg-muted-foreground'
            : 'bg-amber-500'
    }
  })
})
</script>

<template>
  <section class="flex min-w-0 flex-col gap-2">
    <header class="flex min-h-8 flex-wrap items-center justify-between gap-x-3">
      <h4 class="text-sm font-bold">关键事件</h4>
      <Button
        v-if="moments.length > highlights.length"
        type="button"
        variant="ghost"
        size="sm"
        class="rounded-2xl text-xs text-muted-foreground"
        :aria-expanded="expanded"
        :aria-controls="timelineId"
        @click="expanded = !expanded"
      >
        {{ expanded ? '收起事件' : `展开 ${moments.length} 条事件` }}
        <ChevronDown class="size-3.5 motion-safe:transition-transform" :class="{ 'rotate-180': expanded }" />
      </Button>
    </header>

    <ol v-if="rows.length" :id="timelineId" class="surface-inset divide-y divide-border/50 px-3 sm:px-4">
      <li
        v-for="(row, index) in rows"
        :key="`${row.seconds}-${index}`"
        class="grid min-w-0 grid-cols-[3.25rem_minmax(0,1fr)] items-baseline gap-x-2 py-2.5"
      >
        <time :datetime="`PT${row.seconds}S`" class="text-sm tabular-nums text-muted-foreground">
          {{ row.time }}
        </time>
        <div class="min-w-0">
          <p class="flex items-baseline gap-2 text-sm font-medium">
            <span class="size-1.5 shrink-0 self-center rounded-full" :class="row.tone" aria-hidden="true" />
            {{ row.label }}
          </p>
          <p
            v-if="row.myActivity || row.opponentActivity"
            class="mt-1 flex flex-wrap gap-x-3 ps-3.5 text-xs text-muted-foreground"
          >
            <span v-if="row.myActivity">我 · {{ row.myActivity }}</span>
            <span v-if="row.opponentActivity">对位 · {{ row.opponentActivity }}</span>
          </p>
        </div>
      </li>
    </ol>
    <p v-else class="surface-inset px-3 py-3 text-sm text-muted-foreground">本局没有可展示的关键事件。</p>
  </section>
</template>
