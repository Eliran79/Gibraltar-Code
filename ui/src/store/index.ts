import { create } from 'zustand'
import { persist } from 'zustand/middleware'

export type Theme = 'light' | 'dark' | 'system'
export type Tab = 'sessions' | 'messages' | 'tasks' | 'state' | 'locks' | 'status' | 'enterprise'

interface AppState {
  // UI State
  theme: Theme
  currentTab: Tab
  sidebarOpen: boolean
  selectedSessionId: string | null

  // Actions
  setTheme: (theme: Theme) => void
  setCurrentTab: (tab: Tab) => void
  toggleSidebar: () => void
  setSidebarOpen: (open: boolean) => void
  setSelectedSession: (sessionId: string | null) => void
}

export const useAppStore = create<AppState>()(
  persist(
    (set) => ({
      // Initial state
      theme: 'system',
      currentTab: 'sessions',
      sidebarOpen: true,
      selectedSessionId: null,

      // Actions
      setTheme: (theme) => {
        set({ theme })
        applyTheme(theme)
      },
      setCurrentTab: (tab) => set({ currentTab: tab }),
      toggleSidebar: () => set((state) => ({ sidebarOpen: !state.sidebarOpen })),
      setSidebarOpen: (open) => set({ sidebarOpen: open }),
      setSelectedSession: (sessionId) => set({ selectedSessionId: sessionId }),
    }),
    {
      name: 'gibraltar-code-ui-storage',
      partialize: (state) => ({
        theme: state.theme,
        sidebarOpen: state.sidebarOpen,
      }),
    }
  )
)

/**
 * Apply theme to document
 */
function applyTheme(theme: Theme) {
  const root = window.document.documentElement

  if (theme === 'system') {
    const systemTheme = window.matchMedia('(prefers-color-scheme: dark)').matches
      ? 'dark'
      : 'light'
    root.classList.toggle('dark', systemTheme === 'dark')
  } else {
    root.classList.toggle('dark', theme === 'dark')
  }
}

// Initialize theme on load
if (typeof window !== 'undefined') {
  const stored = localStorage.getItem('gibraltar-code-ui-storage')
  if (stored) {
    try {
      const { state } = JSON.parse(stored)
      if (state?.theme) {
        applyTheme(state.theme)
      }
    } catch {
      applyTheme('system')
    }
  } else {
    applyTheme('system')
  }

  // Listen for system theme changes
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
    const currentTheme = useAppStore.getState().theme
    if (currentTheme === 'system') {
      applyTheme('system')
    }
  })
}
