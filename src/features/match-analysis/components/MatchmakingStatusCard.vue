<script setup lang="ts">
import { CircleCheck, Gamepad2, Search, TriangleAlert, X } from 'lucide-vue-next'

import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Spinner } from '@/components/ui/spinner'

interface Props {
  estimatedSeconds: number | null
  elapsedSeconds: number | null
  lowPriority: boolean
  queueError: string
  autoAccept: boolean
  cancelling?: boolean
}

const props = defineProps<Props>()

defineEmits<{
  cancel: []
}>()

const hasQueueIssue = computed(() => props.lowPriority || Boolean(props.queueError))
const statusTitle = computed(() => {
  if (props.queueError) return '匹配出现异常'
  if (props.lowPriority) return '低优先级队列'
  if (props.elapsedSeconds === null) return '正在同步匹配状态'
  return '正在寻找对局'
})
const estimatedDuration = computed(() => {
  const seconds = props.estimatedSeconds
  if (hasQueueIssue.value || seconds === null || !Number.isFinite(seconds) || seconds <= 0) return null
  return Math.ceil(seconds)
})
const estimatePassed = computed(
  () =>
    estimatedDuration.value !== null && props.elapsedSeconds !== null && props.elapsedSeconds > estimatedDuration.value
)

function formatDuration(value: number) {
  const minutes = Math.floor(value / 60)
  const seconds = value % 60
  return `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`
}
</script>

<template>
  <Card class="w-full max-w-md gap-0 overflow-hidden py-0">
    <div class="flex items-center gap-3 px-5 pt-5 pb-4" role="status">
      <div
        class="relative flex size-10 shrink-0 items-center justify-center rounded-xl"
        :class="hasQueueIssue ? 'bg-amber-500/10 text-amber-700 dark:text-amber-300' : 'bg-primary/10 text-primary'"
        aria-hidden="true"
      >
        <TriangleAlert v-if="hasQueueIssue" class="size-5" />
        <Search v-else class="size-5" />
        <span
          v-if="!hasQueueIssue && elapsedSeconds !== null && !cancelling"
          class="absolute top-1.5 right-1.5 size-1.5 rounded-full bg-primary motion-safe:animate-pulse"
        />
      </div>
      <div class="min-w-0 flex-1">
        <h2 class="text-lg font-bold text-foreground">{{ statusTitle }}</h2>
        <p v-if="queueError" class="mt-0.5 text-xs wrap-break-word text-muted-foreground">{{ queueError }}</p>
      </div>
    </div>

    <dl class="surface-inset mx-5 grid grid-cols-2 items-start rounded-xl px-4 py-3.5">
      <div class="min-w-0">
        <dt class="text-xs text-muted-foreground">已等待</dt>
        <dd class="mt-1 text-2xl leading-none font-bold tabular-nums text-foreground">
          <span role="timer">{{ elapsedSeconds === null ? '—' : formatDuration(elapsedSeconds) }}</span>
        </dd>
      </div>
      <div class="min-w-0 self-stretch border-l border-border/60 pl-4">
        <dt class="text-xs text-muted-foreground">
          <span aria-live="polite">{{ estimatePassed ? '已超过预估' : '客户端预估' }}</span>
        </dt>
        <dd class="mt-1 flex min-h-6 items-baseline text-lg leading-none font-medium tabular-nums">
          <span v-if="estimatedDuration !== null">{{ formatDuration(estimatedDuration) }}</span>
          <span v-else class="text-sm text-muted-foreground">暂无预估</span>
        </dd>
      </div>
    </dl>

    <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 px-5 py-4">
      <p class="flex items-center gap-1.5 text-xs text-muted-foreground">
        <CircleCheck v-if="autoAccept" class="size-4 shrink-0 text-primary" aria-hidden="true" />
        <Gamepad2 v-else class="size-4 shrink-0" aria-hidden="true" />
        {{ autoAccept ? '自动接受已开启' : '找到对局后，请在客户端确认' }}
      </p>
      <Button type="button" variant="outline" class="ml-auto" :disabled="cancelling" @click="$emit('cancel')">
        <Spinner v-if="cancelling" class="motion-reduce:animate-none" aria-hidden="true" data-icon="inline-start" />
        <X v-else aria-hidden="true" data-icon="inline-start" />
        {{ cancelling ? '正在取消' : '取消匹配' }}
      </Button>
    </div>
  </Card>
</template>
