<script setup lang="ts">
import { ChevronDown } from 'lucide-vue-next'
import ItemRows from './ItemRows.vue'

const props = defineProps<{ items?: OpggItems }>()
const showMore = shallowRef(false)
const followUpId = useId()
const previewSize = 3

const core = computed(() =>
  (props.items?.coreItems ?? [])
    .slice()
    .sort((a, b) => b.pickRate - a.pickRate)
    .slice(0, 4)
)
const highlightFirst = computed(() => {
  const [first, second] = core.value
  return !!second && first.play > 0 && first.pickRate > second.pickRate
})
const followUp = computed(() => {
  const coreIds = new Set((props.items?.coreItems ?? []).map((item) => item.id))
  return (props.items?.lastItems ?? [])
    .filter((item) => !coreIds.has(item.id))
    .sort((a, b) => b.pickRate - a.pickRate)
    .slice(0, 6)
})
const visibleFollowUp = computed(() => (showMore.value ? followUp.value : followUp.value.slice(0, previewSize)))
const moreCount = computed(() => followUp.value.length - previewSize)
const earlyGroups = computed(() =>
  [
    { title: '出门装备', rows: (props.items?.startItems ?? []).slice(0, 3) },
    { title: '鞋子', rows: (props.items?.boots ?? []).slice(0, 3) }
  ].filter((group) => group.rows.length > 0)
)
</script>

<template>
  <section class="@container flex min-w-0 flex-col gap-3">
    <h4 class="text-base font-medium">装备路线</h4>
    <template v-if="core.length || followUp.length || earlyGroups.length">
      <div
        v-if="core.length || followUp.length"
        class="grid items-start gap-3"
        :class="core.length > 0 && followUp.length > 0 && '@min-[54rem]:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]'"
      >
        <ItemRows v-if="core.length" title="核心装备" :rows="core" :highlight-first="highlightFirst" />
        <div v-if="followUp.length" class="flex min-w-0 flex-col items-start gap-1">
          <ItemRows :id="followUpId" class="w-full" title="后续装备" :rows="visibleFollowUp" />
          <Button
            v-if="moreCount > 0"
            size="sm"
            variant="ghost"
            :aria-controls="followUpId"
            :aria-expanded="showMore"
            @click="showMore = !showMore"
          >
            {{ showMore ? '收起后续装备' : `展开其余 ${moreCount} 件` }}
            <ChevronDown data-icon="inline-end" :class="showMore && 'rotate-180'" />
          </Button>
        </div>
      </div>
      <div
        v-if="earlyGroups.length"
        class="grid items-start gap-3"
        :class="earlyGroups.length > 1 && '@min-[42rem]:grid-cols-2'"
      >
        <ItemRows v-for="group in earlyGroups" :key="group.title" :title="group.title" :rows="group.rows" />
      </div>
    </template>
    <p v-else class="text-sm text-muted-foreground">当前筛选暂无出装数据</p>
  </section>
</template>
