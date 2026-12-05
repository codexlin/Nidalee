<script setup lang="ts">
import { getItemIconUrl } from '@/lib'
import { useItems } from '@/shared/composables/data/useVersionedData'

defineProps<{
  rows: OpggItem[]
  title?: string
  highlightFirst?: boolean
}>()

const dataStore = useDataStore()
const gameVersion = computed(() => dataStore.gameVersion)
const { data: itemsResponse } = useItems()
const allItems = computed(() => itemsResponse.value?.data || {})
const nameOf = (id: number) => allItems.value[String(id)]?.name || `物品${id}`

function labelOf(ids: number[]) {
  if (!ids.length) return '—'
  const parts: { name: string; count: number }[] = []
  for (const id of ids) {
    const name = nameOf(id)
    const last = parts[parts.length - 1]
    if (last?.name === name) last.count += 1
    else parts.push({ name, count: 1 })
  }
  return parts.map((part) => (part.count > 1 ? `${part.name} ×${part.count}` : part.name)).join(' + ')
}

const pct = (rate: number) => (Number.isFinite(rate) ? `${(rate * 100).toFixed(1)}%` : '—')

function onImageError(event: Event) {
  ;(event.target as HTMLImageElement).style.opacity = '0.35'
}
</script>

<template>
  <div class="surface-inset @container min-w-0 overflow-hidden rounded-xl">
    <Table class="table-fixed tabular-nums" :class="title && 'text-xs'">
      <caption v-if="title" class="sr-only">
        {{
          title
        }}
      </caption>
      <colgroup>
        <col />
        <col class="w-12 @min-[26rem]:w-16" />
        <col class="w-14 @min-[26rem]:w-16" />
        <col v-if="title" class="w-14 @min-[26rem]:w-18" />
      </colgroup>
      <TableHeader :class="!title && 'sr-only'">
        <TableRow class="border-border/50 hover:bg-transparent">
          <TableHead scope="col" class="h-9 px-3 text-sm text-foreground">{{ title || '装备' }}</TableHead>
          <TableHead scope="col" class="h-9 px-1.5 text-right">胜率</TableHead>
          <TableHead scope="col" class="h-9 px-1.5 text-right">选取率</TableHead>
          <TableHead v-if="title" scope="col" class="h-9 pl-1.5 pr-3 text-right">场次</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="(item, index) in rows"
          :key="item.ids.join('-') + ':' + index"
          class="border-border/40 hover:bg-transparent"
          :class="highlightFirst && index === 0 && 'bg-primary/8 hover:bg-primary/8'"
        >
          <th scope="row" class="px-3 py-2 text-left align-middle font-medium">
            <div
              class="flex min-w-0 gap-x-2 gap-y-1.5"
              :class="
                title && item.ids.length > 1
                  ? 'flex-col items-start @min-[23rem]:flex-row @min-[23rem]:items-center'
                  : 'items-center'
              "
            >
              <div class="flex max-w-full shrink-0 flex-wrap gap-1">
                <Tooltip v-for="(id, slot) in item.ids" :key="`${id}:${slot}`">
                  <TooltipTrigger as-child>
                    <img
                      :src="getItemIconUrl(id, gameVersion)"
                      alt=""
                      class="size-6 rounded-md @min-[23rem]:size-7"
                      @error="onImageError"
                    />
                  </TooltipTrigger>
                  <TooltipContent>{{ nameOf(id) }}</TooltipContent>
                </Tooltip>
              </div>
              <div class="min-w-0">
                <span
                  :class="title ? 'text-sm break-words [overflow-wrap:anywhere]' : 'block truncate'"
                  :title="labelOf(item.ids)"
                >
                  {{ labelOf(item.ids) }}
                </span>
                <span v-if="highlightFirst && index === 0" class="block text-xs font-medium text-primary">最常选</span>
              </div>
            </div>
          </th>
          <TableCell
            class="px-1.5 py-2 text-right text-sm font-medium"
            :class="!title && 'text-sky-600 dark:text-sky-400'"
          >
            {{ title && item.play <= 0 ? '—' : pct(item.play > 0 ? item.win / item.play : 0) }}
          </TableCell>
          <TableCell class="px-1.5 py-2 text-right text-sm text-muted-foreground">
            {{ title && item.play <= 0 ? '—' : pct(item.pickRate) }}
          </TableCell>
          <TableCell v-if="title" class="py-2 pl-1.5 pr-3 text-right text-muted-foreground">
            {{ item.play > 0 ? item.play.toLocaleString('zh-CN') : '—' }}
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
