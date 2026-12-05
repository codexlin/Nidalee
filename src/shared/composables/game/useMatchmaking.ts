import { invoke } from '@tauri-apps/api/core'

/**
 * 匹配管理 Composable
 * 职责：提供匹配相关的操作方法和状态访问
 * 数据来源：matchmakingStore（由 useAppEvents 统一监听更新）
 */
export function useMatchmaking() {
  const matchmakingStore = useMatchmakingStore()
  const matchInfo = ref<MatchInfo | null>(null)

  // 从 store 获取响应式状态
  const matchmakingState = computed(() => matchmakingStore.state)
  const handleCancelMatch = () => invoke('stop_matchmaking')

  const handleAcceptMatch = async () => {
    try {
      await invoke('accept_match')
    } catch (error) {
      console.error('接受对局失败:', error)
      throw error
    }
  }

  const handleDeclineMatch = async () => {
    try {
      await invoke('decline_match')
    } catch (error) {
      console.error('拒绝对局失败:', error)
    }
  }

  return {
    matchmakingState,
    matchInfo,
    handleCancelMatch,
    handleAcceptMatch,
    handleDeclineMatch
  }
}
