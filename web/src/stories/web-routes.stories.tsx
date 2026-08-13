import { lazy, Suspense, useMemo } from 'react'
import type { ComponentType } from 'react'
import type { Meta, StoryObj } from '@storybook/react-vite'
import { MemoryRouter, Route, Routes } from 'react-router-dom'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { TooltipProvider } from '@/components/ui/tooltip'
import { TopNav } from '@/components/layout/top-nav'
import { updateApiConfig } from '@/api/config'

// Route stories are deliberately backed by the deterministic in-repo API.
// This keeps every page reviewable in Storybook without a running daemon.
updateApiConfig({ mode: 'mock' })

type PageComponent = ComponentType

const DashboardPage = lazy(() => import('@/pages/dashboard').then((m) => ({ default: m.Dashboard })))
const RunsPage = lazy(() => import('@/pages/runs').then((m) => ({ default: m.RunsPage })))
const RunDetailPage = lazy(() => import('@/pages/run-detail').then((m) => ({ default: m.RunDetailPage })))
const WorkflowsPage = lazy(() => import('@/pages/workflows').then((m) => ({ default: m.WorkflowsPage })))
const BackendsPage = lazy(() => import('@/pages/backends').then((m) => ({ default: m.BackendsPage })))
const MetricsPage = lazy(() => import('@/pages/metrics').then((m) => ({ default: m.MetricsPage })))
const LivePage = lazy(() => import('@/pages/live').then((m) => ({ default: m.LivePage })))
const ReportsPage = lazy(() => import('@/pages/reports').then((m) => ({ default: m.ReportsPage })))
const NotFoundPage = lazy(() => import('@/pages/not-found').then((m) => ({ default: m.NotFoundPage })))

interface RouteStoryProps {
  page: PageComponent
  path: string
  route: string
  withNavigation?: boolean
}

function RouteStory({ page: Page, path, route, withNavigation = false }: RouteStoryProps) {
  const queryClient = useMemo(
    () => new QueryClient({ defaultOptions: { queries: { retry: false, staleTime: 30_000 } } }),
    [],
  )

  return (
    <QueryClientProvider client={queryClient}>
      <TooltipProvider>
        <MemoryRouter initialEntries={[path]}>
          {withNavigation && <TopNav />}
          <main className="mx-auto min-h-[calc(100vh-3.5rem)] max-w-7xl bg-bg-base px-6 py-6">
            <Routes>
              <Route
                path={route}
                element={
                  <Suspense fallback={<div className="p-8 text-sm text-muted-foreground">Loading page…</div>}>
                    <Page />
                  </Suspense>
                }
              />
            </Routes>
          </main>
        </MemoryRouter>
      </TooltipProvider>
    </QueryClientProvider>
  )
}

const meta = {
  title: 'Web/Routes',
  component: RouteStory,
  parameters: { layout: 'fullscreen' },
  argTypes: {
    withNavigation: { control: 'boolean' },
  },
} satisfies Meta<typeof RouteStory>

export default meta
type Story = StoryObj<typeof meta>

export const Dashboard: Story = {
  args: { page: DashboardPage, path: '/', route: '*', withNavigation: true },
}

export const Runs: Story = {
  args: { page: RunsPage, path: '/runs', route: '*', withNavigation: true },
}

export const RunDetail: Story = {
  // r4f2a003 has a complete checkpoint with phases, agents, findings, events,
  // logs, and artifacts in the mock API.
  args: { page: RunDetailPage, path: '/runs/r4f2a003', route: '/runs/:runId', withNavigation: true },
}

export const Workflows: Story = {
  args: { page: WorkflowsPage, path: '/workflows', route: '*', withNavigation: true },
}

export const WorkflowDetail: Story = {
  args: { page: WorkflowsPage, path: '/workflows/research-review', route: '*', withNavigation: true },
}

export const Backends: Story = {
  args: { page: BackendsPage, path: '/backends', route: '*', withNavigation: true },
}

export const Metrics: Story = {
  args: { page: MetricsPage, path: '/metrics', route: '*', withNavigation: true },
}

export const LiveMonitor: Story = {
  args: { page: LivePage, path: '/live', route: '*', withNavigation: true },
}

export const Reports: Story = {
  args: { page: ReportsPage, path: '/reports', route: '*', withNavigation: true },
}

export const NotFound: Story = {
  args: { page: NotFoundPage, path: '/missing', route: '*', withNavigation: true },
}
