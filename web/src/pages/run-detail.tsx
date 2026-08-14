import { useState, useMemo, useCallback, useEffect } from 'react'
import { useParams, Link } from 'react-router-dom'
import { ArrowLeft, ChevronRight } from 'lucide-react'
import { useLiveRunDetail } from '@/hooks/useLiveRunDetail'
import { useRunLogs } from '@/hooks/useRunLogs'
import { useRunArtifacts } from '@/hooks/useRunArtifacts'
import { useCancelRun } from '@/hooks/useCancelRun'
import { useKeyboardShortcuts } from '@/hooks/useKeyboardShortcuts'
import { RunSummaryCard } from '@/components/run-summary-card'
import { DetailDrawer } from '@/components/detail-drawer'
import { EventStream } from '@/components/event-stream'
import { AgentCard } from '@/components/agent-card'
import { TokenBreakdown } from '@/components/token-breakdown'
import { RunLogsPanel } from '@/components/run-logs-panel'
import { RunArtifactsPanel } from '@/components/run-artifacts-panel'
import { RunMetricsSummary } from '@/components/run-metrics-summary'
import { PhaseTokenChart } from '@/components/phase-token-chart'
import { Skeleton } from '@/components/ui/skeleton'
import { Button } from '@/components/ui/button'
import { useUIStore } from '@/stores/ui'
import { cn } from '@/lib/utils'
import type { AgentResultCache } from '@/api/types'

function agentKey(phaseId: number, agent: AgentResultCache): string {
  return `${phaseId}:${agent.agent_id}`
}

export function RunDetailPage() {
  const { runId } = useParams<{ runId: string }>()
  const { data: run, events, isLoading } = useLiveRunDetail(runId!)
  const { data: logsData } = useRunLogs(runId!)
  const { data: artifactsData } = useRunArtifacts(runId!)
  const cancelRun = useCancelRun()

  const [selectedAgentKey, setSelectedAgentKey] = useState<string | null>(null)
  const [hasUserSelectedAgent, setHasUserSelectedAgent] = useState(false)
  const [drawerOpen, setDrawerOpen] = useState(false)
  const [showShortcuts, setShowShortcuts] = useState(false)

  const selectedPhaseId = useUIStore((s) => s.selectedPhaseId)
  const setSelectedPhase = useUIStore((s) => s.setSelectedPhase)
  const density = useUIStore((s) => s.agentCardDensity)
  const toggleDensity = useUIStore((s) => s.toggleDensity)
  const toggleEventPause = useUIStore((s) => s.toggleEventPause)
  const showMetrics = useUIStore((s) => s.runDetailShowMetrics)
  const setShowMetrics = useUIStore((s) => s.setRunDetailShowMetrics)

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

  const selectedAgent = useMemo(
    () => phaseAgents.find((agent) => activePhase && agentKey(activePhase.phase_id, agent) === selectedAgentKey) ?? null,
    [activePhase, phaseAgents, selectedAgentKey],
  )

  useEffect(() => {
    setSelectedPhase(null)
    setSelectedAgentKey(null)
    setHasUserSelectedAgent(false)
    setDrawerOpen(false)
  }, [runId, setSelectedPhase])

  useEffect(() => {
    if (activePhase && selectedPhaseId !== activePhase.phase_id) setSelectedPhase(activePhase.phase_id)
  }, [activePhase, selectedPhaseId, setSelectedPhase])

  useEffect(() => {
    if (activePhase && (!hasUserSelectedAgent || !activePhase.agents.some((agent) => agentKey(activePhase.phase_id, agent) === selectedAgentKey))) {
      const latestIndex = activePhase.agents.length - 1
      const latestAgent = activePhase.agents[latestIndex] ?? null
      setSelectedAgentKey(latestAgent ? agentKey(activePhase.phase_id, latestAgent) : null)
      setDrawerOpen(latestAgent != null)
      if (!activePhase.agents.some((agent) => agentKey(activePhase.phase_id, agent) === selectedAgentKey)) {
        setHasUserSelectedAgent(false)
      }
    }
  }, [activePhase, hasUserSelectedAgent, selectedAgentKey])

  const openAgent = useCallback((key: string) => {
    setSelectedAgentKey(key)
    setHasUserSelectedAgent(true)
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
  const hasArtifacts = Boolean(artifactsData && artifactsData.artifacts.length > 0)
  const hasSidebarContent = findingsCount > 0 || hasArtifacts
  const hasAgentDetail = drawerOpen && selectedAgent != null
  const workspaceColumns = hasSidebarContent
    ? hasAgentDetail
      ? 'lg:grid-cols-[220px_minmax(320px,1fr)_minmax(380px,0.95fr)]'
      : 'lg:grid-cols-[220px_minmax(0,1fr)]'
    : hasAgentDetail
      ? 'lg:grid-cols-[minmax(320px,1fr)_minmax(380px,0.95fr)]'
      : 'lg:grid-cols-1'

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <Button variant="ghost" size="sm" asChild>
          <Link to="/runs"><ArrowLeft className="h-3.5 w-3.5" /> 返回列表</Link>
        </Button>
        <ChevronRight className="h-3 w-3" />
        <span className="text-foreground font-mono">#{runId}</span>
      </div>

      <RunSummaryCard
        run={run}
        events={events}
        onCancel={() => cancelRun.mutate(runId!)}
        cancelPending={cancelRun.isPending}
        onShowMetrics={() => setShowMetrics(!showMetrics)}
        showMetrics={showMetrics}
        onToggleDensity={toggleDensity}
        density={density}
        onShowShortcuts={() => setShowShortcuts((s) => !s)}
        selectedPhaseId={selectedPhaseId}
        onSelectPhase={(id) => setSelectedPhase(id)}
      />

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

      <div className={cn('grid min-h-[640px] grid-cols-1 overflow-hidden rounded-lg border border-border bg-bg-surface', workspaceColumns)}>
        {hasSidebarContent && <aside className="min-h-0 overflow-y-auto border-r border-border p-4">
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

          {hasArtifacts && artifactsData && (
            <RunArtifactsPanel artifacts={artifactsData.artifacts} />
          )}
        </aside>}

        <div className={cn(
          'min-h-0 min-w-0 overflow-y-auto p-4',
          !hasAgentDetail && 'mx-auto w-full max-w-3xl',
        )}>
          {activePhase ? (
            <>
              <div className="mb-4 max-w-2xl">
                <div className="flex items-start justify-between gap-3">
                  <div className="min-w-0">
                    <h2 className="truncate font-display text-lg font-semibold">Phase {activePhase.phase_id} — {activePhase.label}</h2>
                    <p className="mt-1 text-xs text-muted-foreground">{activePhase.description ?? 'Agents executing in this phase'}</p>
                  </div>
                  <span className="shrink-0 font-mono text-xs text-muted-foreground">{phaseAgents.length}/{activePhase.agents.length} agents</span>
                </div>
              </div>
              <div className="max-w-2xl space-y-2">
                {phaseAgents.map((agent) => {
                  const key = agentKey(activePhase.phase_id, agent)
                  return (
                  <div key={key} className={cn('rounded-lg', selectedAgentKey === key && 'ring-1 ring-primary/60')}>
                    <AgentCard agent={agent} compact onClick={() => openAgent(key)} />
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

        {hasAgentDetail && (
          <DetailDrawer
            agent={selectedAgent}
            events={events ?? []}
            phaseLabel={activePhase?.label}
            open={drawerOpen}
            onOpenChange={setDrawerOpen}
          />
        )}
      </div>

      <div className="space-y-2">
        {logsData && logsData.lines.length > 0 && <RunLogsPanel logs={logsData.lines} hasMore={logsData.has_more} />}
        {events && events.length > 0 && <EventStream events={events} />}
      </div>
    </div>
  )
}
