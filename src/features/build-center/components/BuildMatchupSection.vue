<script setup lang="ts">
import { getChampionIconUrl, getChampionName } from '@/lib'

const props = defineProps<{ counters?: OpggCounters }>()

const groups = computed(() => [
  { title: '胜率高于 50%', rows: (props.counters?.strongAgainst ?? []).slice(0, 6) },
  { title: '胜率不高于 50%', rows: (props.counters?.weakAgainst ?? []).slice(0, 6) }
])

function formatWinRate(rate: number) {
  const percent = rate * 100
  if (percent > 50 && percent.toFixed(1) === '50.0') return '>50%'
  return `${percent.toFixed(1)}%`
}
</script>

<template>
  <section class="@container flex min-w-0 flex-col gap-3">
    <h4 class="text-base font-medium">克制关系</h4>
    <div v-if="groups.some((group) => group.rows.length)" class="grid items-start gap-3 @min-[36rem]:grid-cols-2">
      <div v-for="group in groups" :key="group.title" class="surface-inset min-w-0 overflow-hidden rounded-xl">
        <Table class="table-fixed tabular-nums">
          <caption class="sr-only">
            {{
              group.title
            }}
          </caption>
          <TableHeader>
            <TableRow class="border-border/50 hover:bg-transparent">
              <TableHead scope="col" class="h-9 px-3 text-foreground">{{ group.title }}</TableHead>
              <TableHead scope="col" class="h-9 w-20 px-1.5 text-right text-xs">对局胜率</TableHead>
              <TableHead scope="col" class="h-9 w-18 pl-1.5 pr-3 text-right text-xs">场次</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow v-if="!group.rows.length" class="hover:bg-transparent">
              <TableCell colspan="3" class="px-3 py-3 text-xs text-muted-foreground">暂无符合条件的对局</TableCell>
            </TableRow>
            <TableRow
              v-for="counter in group.rows"
              :key="counter.championId"
              class="border-border/40 hover:bg-transparent"
            >
              <th scope="row" class="px-3 py-1.5 text-left align-middle font-medium">
                <div class="flex items-center gap-2">
                  <img :src="getChampionIconUrl(counter.championId)" alt="" class="size-6 shrink-0 rounded-md" />
                  <span class="min-w-0 [overflow-wrap:anywhere]">{{ getChampionName(counter.championId) }}</span>
                </div>
              </th>
              <TableCell class="px-1.5 py-1.5 text-right font-medium">{{ formatWinRate(counter.winRate) }}</TableCell>
              <TableCell class="py-1.5 pl-1.5 pr-3 text-right text-xs text-muted-foreground">
                {{ counter.play > 0 ? counter.play.toLocaleString('zh-CN') : '—' }}
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </div>
    </div>
    <p v-else class="text-sm text-muted-foreground">当前筛选暂无对局数据</p>
  </section>
</template>
