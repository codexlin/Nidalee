<script setup lang="ts">
const props = defineProps<{ skills: OpggSkills }>()

const skillColors: Record<string, string> = {
  Q: 'bg-sky-500/20 text-sky-700 dark:text-sky-300',
  W: 'bg-violet-500/20 text-violet-700 dark:text-violet-300',
  E: 'bg-amber-500/20 text-amber-800 dark:text-amber-300',
  R: 'bg-rose-500/20 text-rose-700 dark:text-rose-300'
}
const levels = computed(() => props.skills.order.slice(0, 18).map((skill) => skill.toUpperCase()))
const priority = computed(() => props.skills.masteries.join(' → '))
const pct = (rate: number) => (Number.isFinite(rate) ? `${(rate * 100).toFixed(1)}%` : '—')
</script>

<template>
  <section class="surface-inset @container min-w-0 rounded-xl p-3">
    <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-2">
      <h4 class="text-sm font-medium">技能加点</h4>
      <dl v-if="skills.play > 0" class="flex flex-wrap gap-x-3 gap-y-1 text-xs tabular-nums">
        <div class="flex items-baseline gap-1.5">
          <dt class="text-muted-foreground">胜率</dt>
          <dd class="font-bold text-sky-600 dark:text-sky-400">{{ pct(skills.win / skills.play) }}</dd>
        </div>
        <div class="flex items-baseline gap-1.5">
          <dt class="text-muted-foreground">选取率</dt>
          <dd>{{ pct(skills.pickRate) }}</dd>
        </div>
      </dl>
    </div>
    <p v-if="priority" class="mt-2 flex flex-wrap items-baseline gap-x-2 text-xs text-muted-foreground">
      优先升满 <span class="text-sm font-bold text-foreground">{{ priority }}</span>
    </p>
    <ol
      v-if="levels.length"
      aria-label="逐级加点"
      class="mt-2 grid grid-cols-6 gap-x-1 gap-y-2 @min-[20rem]:grid-cols-9 @min-[33rem]:grid-cols-[repeat(18,minmax(0,1fr))]"
    >
      <li v-for="(skill, index) in levels" :key="index" class="flex min-w-0 flex-col items-stretch gap-0.5 text-center">
        <span class="text-xs text-muted-foreground tabular-nums">
          <span class="sr-only">等级</span>{{ index + 1 }}
        </span>
        <span
          class="rounded-md py-0.5 text-xs font-bold"
          :class="skillColors[skill] || 'bg-muted text-muted-foreground'"
        >
          {{ skill }}
        </span>
      </li>
    </ol>
    <p v-else class="mt-2 text-sm text-muted-foreground">暂无逐级加点数据</p>
  </section>
</template>
