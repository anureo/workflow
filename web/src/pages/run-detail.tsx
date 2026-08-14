import { useState, useMemo, useCallback, useEffect } from 'react'
import { useParams, Link } from 'react-router-dom'
import { ArrowLeft, ChevronRight, Ban, Rows3, Columns3, BarChart3, Keyboard } from 'lucide-react'
import { useLiveRunDetail } from '@/hooks/useLiveRunDetail'
import { useRunLogs } from '@/hooks/useRunLogs'
import { useRunArtifacts } from '@/hooks/useRunArtifacts'
import { useCancelRun } from '@/hooks/useCancelRun'
import { useKeyboardShortcuts } from '@/hooks/useKeyboardShortcuts'
import { StatusBadge } from '@/components/status-badge'
import { ProgressBar } from '@/components/progress-bar'
import { DetailDrawer } from '@/components/detail-drawer'
import { EventStream } from '@/components/event-stream'
import { Timeline } from '@/components/timeline'
import { AgentCard } from '@/components/agent-card'
import { TokenBreakdown } from '@/components/token-breakdown'
import { RunLogsPanel } from '@/components/run-logs-panel'
import { RunArtifactsPanel } from '@/components/run-artifacts-panel'
import { RunMetricsSummary } from '@/components/run-metrics-summary'
import { PhaseTokenChart } from '@/components/phase-token-chart'
import { RunExportMenu } from '@/components/run-export-menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Button } from '@/components/ui/button'
import { useUIStore } from '@/stores/ui'
import { formatTokens, formatElapsed, formatRelativeTime } from '@/lib/format'
import { cn } from '@/lib/utils'
import type { AgentResultCache } from '@/api/types'

function agentKey(phaseId: number, agent: AgentResultCache, index: number): string {
  return `${phaseId}:${agent.agent_id}:${index}`
}

export function RunDetailPage() {
  const { runId } = useParams<{ runId: string }>()
  const { data: run, events, isLoading } = useLiveRunDetail(runId!)
  const { data: logsData } = useRunLogs(runId!)
  const { data: artifactsData } = useRunArtifacts(runId!)
  const cancelRun = useCancelRun()

  const [selectedAgent, setSelectedAgent] = useState<AgentResultCache | null>(null)
  const [selectedAgentKey, setSelectedAgentKey] = useState<string | null>(null)
  const [drawerOpen, setDrawerOpen] = useState(false)
  const [showShortcuts, setShowShortcuts] = useState(false)

  const selectedPhaseId = useUIStore((s) => s.selectedPhaseId)
  const setSelectedPhase = useUIStore((s) => s.setSelectedPhase)
  const density = useUIStore((s) => s.agentCardDensity)
  const toggleDensity = useUIStore((s) => s.toggleDensity)
  const toggleEventPause = useUIStore((s) => s.toggleEventPause)
  const showMetrics = useUIStore((s) => s.runDetailShowMetrics)
  const setShowMetrics = useUIStore((s) => s.setRunDetailShowMetrics)

  const allAgents = useMemo(
    () => run?.phases.flatMap((p) => p.agents) ?? [],
    [run],
  )
  const totalAgentCount = allAgents.length

  const activePhase = run?.phases.find((phase) => phase.phase_id === selectedPhaseId)
    ?? run?.phases.find((phase) => phase.phase_id === run.current_phase)
    ?? run?.phases[0]

  const phaseAgents = useMemo(() => {
    const agents = activePhase?.agents ?? []
    const nameCounts = new Map<string, number>()
    for (const agent of agents) {
      if (agent.name) nameCounts.set(agent.name, (nameCounts.get(agent.name) ?? 0) + 1)
    }
    return agents.map((agent) => {
      if (!agent.name || nameCounts.get(agent.name) === 1) return agent
      return {
        ...agent,
        display_name: `${agent.name} (${agent.short_id || (typeof agent.agent_id === 'string' ? agent.agent_id.slice(0, 7) : 'unknown')})`,
      }
    })
  }, [activePhase])

  useEffect(() => {
    if (activePhase && selectedPhaseId !== activePhase.phase_id) setSelectedPhase(activePhase.phase_id)
  }, [activePhase, selectedPhaseId, setSelectedPhase])

  useEffect(() => {
    if (activePhase && !activePhase.agents.some((agent, index) => agentKey(activePhase.phase_id, agent, index) === selectedAgentKey)) {
      setSelectedAgent(activePhase.agents[0] ?? null)
      setSelectedAgentKey(activePhase.agents[0] ? agentKey(activePhase.phase_id, activePhase.agents[0], 0) : null)
    }
  }, [activePhase, selectedAgentKey])

  const openAgent = useCallback((agent: AgentResultCache, key: string) => {
    setSelectedAgent(agent)
    setSelectedAgentKey(key)
    setDrawerOpen(true)
  }, [])

  useKeyboardShortcuts({
    onClose: () => {
      if (drawerOpen) setDrawerOpen(false)
    },
    onToggleDensity: toggleDensity,
    onTogglePause: toggleEventPause,
  })

  if (isLoading || !run) {
    return (
      <div className="space-y-4">
        <Skeleton className="h-8 w-64" />
        <Skeleton className="h-16" />
        <div className="flex gap-4">
          <Skeleton className="h-64 w-48" />
          <Skeleton className="h-64 flex-1" />
        </div>
      </div>
    )
  }

  const findingsCount = run.findings.length

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <Button variant="ghost" size="sm" asChild>
          <Link to="/runs"><ArrowLeft className="h-3.5 w-3.5" /> 返回列表</Link>
        </Button>
        <ChevronRight className="h-3 w-3" />
        <span className="text-foreground font-mono">#{runId}</span>
      </div>

      <div className="rounded-lg border border-border bg-card p-5">
        <div className="flex items-start justify-between mb-3">
          <div className="min-w-0 flex-1">
            <h1 className="text-xl font-semibold font-display truncate">{run.task}</h1>
            <div className="mt-1 flex items-center gap-3 text-xs text-muted-foreground">
              <span>{formatRelativeTime(run.started_at)}</span>
              <span>·</span>
              <span>{formatElapsed(run.elapsed_ms)}</span>
              <span>·</span>
              <span>{run.phases.length} phases</span>
              <span>·</span>
              <span>{totalAgentCount} agents</span>
            </div>
          </div>
          <div className="flex items-center gap-3 shrink-0">
            <div className="text-right">
              <div className="font-mono text-lg font-semibold text-foreground">
                {formatTokens(run.total_tokens)}
              </div>
              <div className="text-xs text-muted-foreground">tokens</div>
            </div>
            {run.status === 'running' && (
              <Button
                variant="outline"
                size="sm"
                onClick={() => cancelRun.mutate(runId!)}
                disabled={cancelRun.isPending}
                className="text-destructive hover:text-destructive"
              >
                <Ban className="h-3.5 w-3.5" />
                Cancel
              </Button>
            )}
            <RunExportMenu run={run} events={events} />
            <Button
              variant="ghost"
              size="sm"
              onClick={() => setShowMetrics(!showMetrics)}
              title={showMetrics ? 'Hide run analytics' : 'Show run analytics'}
              aria-label={showMetrics ? 'Hide run analytics' : 'Show run analytics'}
              aria-pressed={showMetrics}
              className={cn(showMetrics && 'text-primary')}
            >
              <BarChart3 className="h-3.5 w-3.5" />
            </Button>
            <Button
              variant="ghost"
              size="sm"
              onClick={toggleDensity}
              title={`Density: ${density}`}
            >
              {density === 'compact' ? (
                <Rows3 className="h-3.5 w-3.5" />
              ) : (
                <Columns3 className="h-3.5 w-3.5" />
              )}
            </Button>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => setShowShortcuts((s) => !s)}
              title="Keyboard shortcuts"
            >
              <Keyboard className="h-3.5 w-3.5" />
            </Button>
            <StatusBadge status={run.status} />
          </div>
        </div>
        <div className="flex items-center justify-between gap-6">
          <ProgressBar
            current={run.current_phase}
            total={run.phases.length}
            showShimmer={run.status === 'running'}
            className="text-sm"
          />
        </div>
      </div>

      {showShortcuts && (
        <div className="rounded-lg border border-border bg-card p-3">
          <div className="flex flex-wrap gap-4 text-xs text-muted-foreground">
            <span><kbd className="rounded border border-border px-1.5 py-0.5 font-mono">j</kbd> / <kbd className="rounded border border-border px-1.5 py-0.5 font-mono">k</kbd> Navigate</span>
            <span><kbd className="rounded border border-border px-1.5 py-0.5 font-mono">d</kbd> Toggle density</span>
            <span><kbd className="rounded border border-border px-1.5 py-0.5 font-mono">p</kbd> Pause events</span>
            <span><kbd className="rounded border border-border px-1.5 py-0.5 font-mono">Esc</kbd> Close drawer</span>
          </div>
        </div>
      )}

      {showMetrics && (
        <div className="space-y-4">
          <RunMetricsSummary run={run} />
          <div className="grid gap-4 lg:grid-cols-[minmax(0,0.8fr)_minmax(0,1.2fr)]">
            <div className="rounded-lg border border-border bg-card p-4">
              <div className="mb-3 text-xs font-semibold uppercase tracking-wide text-muted-foreground">
                Token Breakdown
              </div>
              <TokenBreakdown tokens={run.total_tokens_detail} />
            </div>
            <PhaseTokenChart phases={run.phases} />
          </div>
        </div>
      )}

      <div className="grid min-h-[640px] grid-cols-1 overflow-hidden rounded-lg border border-border bg-bg-surface lg:grid-cols-[220px_minmax(320px,1fr)_minmax(380px,0.95fr)]">
        <aside className="min-h-0 overflow-y-auto border-r border-border p-4">
          <div className="rounded-lg border border-border bg-card p-4">
            <div className="flex items-center justify-between mb-3">
              <span className="text-xs font-semibold text-muted-foreground uppercase tracking-wide">
                Timeline
              </span>
              {selectedPhaseId != null && (
                  <Button
                    type="button"
                    variant="link"
                    size="sm"
                    onClick={() => setSelectedPhase(null)}
                    className="h-auto p-0 text-[10px] text-foreground"
                  >
                    Show all
                  </Button>
              )}
            </div>
            <Timeline
              phases={run.phases}
              selectedPhaseId={selectedPhaseId}
              onSelectPhase={(id) => setSelectedPhase(selectedPhaseId === id ? null : id)}
            />
          </div>

          {findingsCount > 0 && (
            <div className="rounded-lg border border-border bg-card p-4">
              <div className="text-xs font-semibold text-muted-foreground uppercase tracking-wide mb-2">
                Findings
              </div>
              <div className="text-2xl font-bold font-display text-foreground">{findingsCount}</div>
              <div className="mt-2 space-y-1">
                {['critical', 'high', 'medium', 'low'].map((sev) => {
                  const count = run.findings.filter((f) => f.severity === sev).length
                  if (count === 0) return null
                  return (
                    <div key={sev} className="flex items-center justify-between text-xs">
                      <span className={cn(
                        sev === 'critical' && 'text-destructive',
                        sev === 'high' && 'text-muted-foreground',
                        sev === 'medium' && 'text-muted-foreground',
                        sev === 'low' && 'text-muted-foreground',
                      )}>
                        {sev}
                      </span>
                      <span className="font-mono text-muted-foreground">{count}</span>
                    </div>
                  )
                })}
              </div>
            </div>
          )}

          {artifactsData && artifactsData.artifacts.length > 0 && (
            <RunArtifactsPanel artifacts={artifactsData.artifacts} />
          )}
        </aside>

        <div className="min-h-0 min-w-0 overflow-y-auto p-4">
          {activePhase ? (
            <>
              <div className="mb-4">
                <div className="flex items-start justify-between gap-3">
                  <div className="min-w-0">
                    <h2 className="truncate font-display text-lg font-semibold">Phase {activePhase.phase_id} — {activePhase.label}</h2>
                    <p className="mt-1 text-xs text-muted-foreground">{activePhase.description ?? 'Agents executing in this phase'}</p>
                  </div>
                  <span className="shrink-0 font-mono text-xs text-muted-foreground">{phaseAgents.length}/{activePhase.agents.length} agents</span>
                </div>
              </div>
              <div className="space-y-2">
                {phaseAgents.map((agent, index) => {
                  const key = agentKey(activePhase.phase_id, agent, index)
                  return (
                  <div key={key} className={cn('rounded-lg', selectedAgentKey === key && drawerOpen && 'ring-1 ring-primary/60')}>
                    <AgentCard agent={agent} compact onClick={() => openAgent(agent, key)} />
                  </div>
                  )
                })}
                {phaseAgents.length === 0 && <div className="py-12 text-center text-sm text-muted-foreground">No agents available in this phase.</div>}
              </div>
            </>
          ) : (
            <div className="flex h-full items-center justify-center text-sm text-muted-foreground">No phases available</div>
          )}
        </div>

        <DetailDrawer
          agent={selectedAgent}
          events={events ?? []}
          phaseLabel={activePhase?.label}
          open={drawerOpen}
          onOpenChange={setDrawerOpen}
        />
      </div>

      <div className="space-y-2">
        {logsData && logsData.lines.length > 0 && <RunLogsPanel logs={logsData.lines} hasMore={logsData.has_more} />}
        {events && events.length > 0 && <EventStream events={events} />}
      </div>
    </div>
  )
}
