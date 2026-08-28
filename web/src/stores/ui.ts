import { create } from 'zustand'

interface UIState {
  theme: 'light' | 'dark'
  agentCardDensity: 'compact' | 'comfortable'
  eventStreamPaused: boolean
  selectedPhaseId: number | null
  runDialogOpen: boolean
  commandPaletteOpen: boolean

  toggleDensity: () => void
  toggleEventPause: () => void
  setSelectedPhase: (id: number | null) => void
  setRunDialogOpen: (open: boolean) => void
  setCommandPaletteOpen: (open: boolean) => void
  runDetailShowMetrics: boolean
  setRunDetailShowMetrics: (show: boolean) => void
  setTheme: (theme: 'light' | 'dark') => void
  toggleTheme: () => void
}

function getInitialTheme(): 'light' | 'dark' {
  if (typeof window === 'undefined') return 'dark'
  const saved = window.localStorage.getItem('anureo-workflow-theme') ?? window.localStorage.getItem('maestro-theme')
  if (saved === 'light' || saved === 'dark') return saved
  return window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark'
}

function applyTheme(theme: 'light' | 'dark') {
  if (typeof document !== 'undefined') {
    document.documentElement.classList.toggle('light', theme === 'light')
    document.documentElement.style.colorScheme = theme
  }
}

const initialTheme = getInitialTheme()
applyTheme(initialTheme)

export const useUIStore = create<UIState>((set) => ({
  theme: initialTheme,
  agentCardDensity: 'compact',
  eventStreamPaused: false,
  selectedPhaseId: null,
  runDialogOpen: false,
  commandPaletteOpen: false,

  toggleDensity: () =>
    set((s) => ({
      agentCardDensity: s.agentCardDensity === 'compact' ? 'comfortable' : 'compact',
    })),
  toggleEventPause: () => set((s) => ({ eventStreamPaused: !s.eventStreamPaused })),
  setSelectedPhase: (id) => set({ selectedPhaseId: id }),
  setRunDialogOpen: (open) => set({ runDialogOpen: open }),
  setCommandPaletteOpen: (open) => set({ commandPaletteOpen: open }),
  runDetailShowMetrics: false,
  setRunDetailShowMetrics: (show) => set({ runDetailShowMetrics: show }),
  setTheme: (theme) => {
    applyTheme(theme)
    window.localStorage.setItem('anureo-workflow-theme', theme)
    set({ theme })
  },
  toggleTheme: () => set((state) => {
    const theme = state.theme === 'dark' ? 'light' : 'dark'
    applyTheme(theme)
    window.localStorage.setItem('anureo-workflow-theme', theme)
    return { theme }
  }),
}))
