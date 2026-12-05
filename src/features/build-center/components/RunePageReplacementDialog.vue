<script setup lang="ts">
import { shallowRef } from 'vue'

defineProps<{ limit: RunePageLimit }>()
const emit = defineEmits<{ finish: [revision: string | null] }>()
const selected = shallowRef<string>()

function onOpenChange(open: boolean) {
  if (!open) emit('finish', null)
}
</script>

<template>
  <Dialog :open="true" @update:open="onOpenChange">
    <DialogContent>
      <DialogHeader>
        <DialogTitle>符文页位已满</DialogTitle>
        <DialogDescription>
          选择一张符文页交给 Nidalee 管理。确认后会替换该页的名称和符文，后续自动应用会复用这一页。
        </DialogDescription>
      </DialogHeader>
      <Select v-model="selected">
        <SelectTrigger aria-label="选择要替换的符文页" class="w-full">
          <SelectValue placeholder="请选择一张符文页" />
        </SelectTrigger>
        <SelectContent>
          <SelectGroup>
            <SelectItem v-for="page in limit.pages" :key="page.revision" :value="page.revision">
              {{ page.name }}{{ page.current ? '（当前页）' : '' }}
            </SelectItem>
          </SelectGroup>
        </SelectContent>
      </Select>
      <DialogFooter>
        <Button variant="outline" @click="emit('finish', null)">取消</Button>
        <Button variant="destructive" :disabled="!selected" @click="selected && emit('finish', selected)">
          替换并应用
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
