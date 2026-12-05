import { onScopeDispose, shallowRef } from 'vue'

export function useRunePageReplacement() {
  const pending = shallowRef<RunePageLimit | null>(null)
  let resolveChoice: ((revision: string | null) => void) | undefined
  let disposed = false

  function chooseRunePage(limit: RunePageLimit): Promise<string | null> {
    if (disposed) return Promise.resolve(null)
    return new Promise((resolve) => {
      pending.value = limit
      resolveChoice = resolve
    })
  }

  function finishChoice(revision: string | null) {
    resolveChoice?.(revision)
    resolveChoice = undefined
    pending.value = null
  }

  onScopeDispose(() => {
    disposed = true
    finishChoice(null)
  })

  return { pending, chooseRunePage, finishChoice }
}
