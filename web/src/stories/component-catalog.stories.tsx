import type { Meta, StoryObj } from '@storybook/react-vite'
import { BarChart } from '@/components/charts/bar-chart'
import { DonutChart } from '@/components/charts/donut-chart'
import { CodeEditor } from '@/components/code-editor'
import { PhaseTokenChart } from '@/components/phase-token-chart'
import { ProgressBar } from '@/components/progress-bar'
import { RunMetricsSummary } from '@/components/run-metrics-summary'
import { RunStatsBar } from '@/components/run-stats-bar'
import { StatCard } from '@/components/stat-card'
import { StatusBadge } from '@/components/status-badge'
import { TokenBreakdown } from '@/components/token-breakdown'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Progress } from '@/components/ui/progress'
import { Separator } from '@/components/ui/separator'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import type { RunCheckpoint } from '@/api/types'
import { fixturePhases } from './fixtures'

const fixtureRun: RunCheckpoint = {
  run_id: 'catalog-run',
  task: 'Review the authentication flow and produce a concise report',
  status: 'completed',
  current_phase: 3,
  phases: fixturePhases,
  findings: [
    { id: 'f-1', severity: 'high', message: 'Token expiration is not handled', source: 'reviewer-03' },
    { id: 'f-2', severity: 'low', message: 'Add a regression test for refresh failures' },
  ],
  total_tokens: 24_800,
  total_tokens_detail: { input: 15_400, output: 9_400 },
  started_at: '2026-08-13T10:40:00.000Z',
  elapsed_ms: 248_000,
}

function Catalog() {
  return (
    <div className="min-h-screen space-y-8 bg-bg-base p-6 text-foreground sm:p-10">
      <div>
        <p className="text-xs font-semibold uppercase tracking-widest text-primary">Anureo Workflow Web</p>
        <h1 className="mt-2 text-2xl font-semibold font-display">Component catalog</h1>
        <p className="mt-1 text-sm text-muted-foreground">Shared states used across the dashboard and run workspace.</p>
      </div>

      <section className="space-y-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-muted-foreground">Controls</h2>
        <Card className="flex flex-wrap items-center gap-3 p-4">
          <Button>Primary action</Button>
          <Button variant="secondary">Secondary</Button>
          <Button variant="outline">Outline</Button>
          <Button variant="ghost">Ghost</Button>
          <Button variant="destructive">Delete</Button>
          <Badge>Default</Badge>
          <Badge variant="secondary">Secondary</Badge>
          <Badge variant="destructive">Error</Badge>
          <Badge variant="outline">Outline</Badge>
          <Input className="w-56" placeholder="Search workflows…" />
        </Card>
      </section>

      <section className="space-y-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-muted-foreground">Run status</h2>
        <Card className="space-y-5 p-4">
          <div className="flex flex-wrap items-center gap-3">
            <StatusBadge status="pending" />
            <StatusBadge status="running" />
            <StatusBadge status="done" />
            <StatusBadge status="completed" />
            <StatusBadge status="failed" />
            <StatusBadge status="cancelled" />
          </div>
          <div className="grid gap-4 md:grid-cols-2">
            <ProgressBar current={2} total={5} showShimmer />
            <ProgressBar current={5} total={5} />
          </div>
          <Progress value={68} />
          <Separator />
          <div className="grid gap-3 sm:grid-cols-4">
            <StatCard value="24.8k" label="Tokens" />
            <StatCard value={12} label="Agents" />
            <StatCard value="4m 08s" label="Elapsed" />
            <StatCard value="98%" label="Success rate" />
          </div>
        </Card>
      </section>

      <section className="space-y-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-muted-foreground">Run analytics</h2>
        <Card className="space-y-5 p-4">
          <RunStatsBar run={fixtureRun} />
          <RunMetricsSummary run={fixtureRun} />
          <div className="grid gap-6 lg:grid-cols-2">
            <TokenBreakdown tokens={fixtureRun.total_tokens_detail} />
            <PhaseTokenChart phases={fixtureRun.phases} />
          </div>
        </Card>
      </section>

      <section className="space-y-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-muted-foreground">Charts and editor</h2>
        <Card className="grid gap-8 p-4 lg:grid-cols-2">
          <BarChart
            data={[{ label: 'Mon', value: 12 }, { label: 'Tue', value: 27 }, { label: 'Wed', value: 19 }, { label: 'Thu', value: 34 }, { label: 'Fri', value: 22 }]}
            formatValue={(value) => `${value} runs`}
          />
          <DonutChart
            segments={[
              { label: 'Completed', value: 18, color: '#00e676' },
              { label: 'Running', value: 4, color: '#3b82f6' },
              { label: 'Failed', value: 2, color: '#ef4444' },
            ]}
            centerValue={24}
            centerLabel="Runs"
          />
          <div className="h-64 overflow-hidden rounded-md border border-border bg-card lg:col-span-2">
            <CodeEditor value={'phase({ label = "Review", planned = 2 })\nagent({ role = "adversary", prompt = "Inspect the output" })'} readOnly />
          </div>
        </Card>
      </section>

      <section className="space-y-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-muted-foreground">Tabs and loading</h2>
        <Card className="p-4">
          <Tabs defaultValue="overview">
            <TabsList>
              <TabsTrigger value="overview">Overview</TabsTrigger>
              <TabsTrigger value="events">Events</TabsTrigger>
              <TabsTrigger value="output">Output</TabsTrigger>
            </TabsList>
            <TabsContent value="overview" className="pt-4 text-sm text-muted-foreground">A composed panel state.</TabsContent>
            <TabsContent value="events" className="pt-4 text-sm text-muted-foreground">Agent events appear here.</TabsContent>
            <TabsContent value="output" className="pt-4 text-sm text-muted-foreground">Final output appears here.</TabsContent>
          </Tabs>
          <div className="mt-6 grid gap-3 sm:grid-cols-3">
            <Skeleton className="h-10" />
            <Skeleton className="h-10" />
            <Skeleton className="h-10" />
          </div>
        </Card>
      </section>
    </div>
  )
}

const meta = {
  title: 'Web/Component Catalog',
  component: Catalog,
  parameters: { layout: 'fullscreen' },
} satisfies Meta<typeof Catalog>

export default meta
type Story = StoryObj<typeof meta>

export const AllStates: Story = {}
