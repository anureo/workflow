import { Ban, Check, Circle, Loader2, MoreHorizontal, X } from 'lucide-react'
import { StatusBadge } from '@/components/status-badge'
import { ProgressBar } from '@/components/progress-bar'
import { RunExportMenu } from '@/components/run-export-menu'
import { Button } from '@/components/ui/button'
import { formatElapsed, formatRelativeTime, formatTokens } from '@/lib/format'
import { cn } from '@/lib/utils'
import type { PhaseDetail, RunCheckpoint } from '@/api/types'

interface RunSummaryCardProps {
  run: RunCheckpoint
  events?: unknown[]
  onCancel?: () => void
  cancelPending?: boolean
  onShowMetrics?: () => void
  showMetrics?: boolean
  onToggleDensity?: () => void
  density?: 'comfortable' | 'compact'
  onShowShortcuts?: () => void
  selectedPhaseId?: number | null
  onSelectPhase?: (phaseId: number) => void
}

export function RunSummaryCard({
  run,
  events,
  onCancel,
  cancelPending = false,
  onShowMetrics,
  showMetrics = false,
  onToggleDensity,
  density,
  onShowShortcuts,
  selectedPhaseId,
  onSelectPhase,
}: RunSummaryCardProps) {
  const agents = run.phases.flatMap((phase) => phase.agents)
  const finishedAgents = agents.filter((agent) => agent.status === 'done' || agent.status === 'failed').length
  const agentProgress = agents.length > 0 ? Math.round((finishedAgents / agents.length) * 100) : 0
  const activePhaseId = selectedPhaseId ?? run.current_phase

  function phaseStatusIcon(phase: PhaseDetail) {
    if (phase.status === 'completed') return <Check className="h-3 w-3" />
    if (phase.status === 'running') return <Loader2 className="h-3 w-3 animate-spin" />
    if (phase.status === 'pending') return <Circle className="h-3 w-3" />
    return <X className="h-3 w-3" />
  }

  return (
    <section className="rounded-lg border border-border bg-card p-4 sm:p-5">
      <div className="flex flex-col gap-4">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
          <div className="min-w-0">
            <h1 className="truncate font-display text-xl font-semibold">{run.task}</h1>
            <div className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted-foreground">
              <span>{formatRelativeTime(run.started_at)}</span>
              <span aria-hidden="true">·</span>
              <span>{formatElapsed(run.elapsed_ms)}</span>
              <span aria-hidden="true">·</span>
              <span className="font-mono">#{run.run_id}</span>
            </div>
          </div>
          <StatusBadge status={run.status} className="self-start" />
        </div>

        <div className="flex flex-wrap items-center gap-x-3 gap-y-1 border-y border-border py-2 text-xs text-muted-foreground">
          <span>{run.current_phase} / {run.phases.length} phases</span>
          <span aria-hidden="true">·</span>
          <span>{agents.length} agents</span>
          <span aria-hidden="true">·</span>
          <span>{formatTokens(run.total_tokens)} tokens</span>
          <span aria-hidden="true">·</span>
          <span>{formatElapsed(run.elapsed_ms)}</span>
        </div>

        <div className="-mx-1 flex gap-1 overflow-x-auto px-1 pb-1 sm:gap-0">
          {run.phases.map((phase, index) => {
            const done = phase.agents.filter((agent) => agent.status === 'done').length
            const isActive = phase.phase_id === activePhaseId
            return (
              <div key={phase.phase_id} className="flex w-[132px] shrink-0 items-center sm:w-[148px]">
                <button
                  type="button"
                  onClick={() => onSelectPhase?.(phase.phase_id)}
                  title={phase.label}
                  className={cn(
                    'flex min-w-0 flex-1 items-center gap-2 rounded-md border px-2 py-1.5 text-left transition-colors',
                    isActive ? 'border-primary/50 bg-primary/8' : 'border-transparent hover:border-border hover:bg-muted/50',
                  )}
                  aria-current={isActive ? 'step' : undefined}
                >
                  <span className={cn(
                    'flex h-5 w-5 shrink-0 items-center justify-center rounded border text-[10px] font-mono',
                    phase.status === 'completed' && 'border-primary/40 bg-primary/12 text-primary',
                    phase.status === 'running' && 'border-foreground/40 text-foreground',
                    phase.status === 'pending' && 'border-border text-muted-foreground',
                  )}>
                    P{phase.phase_id}
                  </span>
                  <span className="min-w-0">
                    <span className={cn('block truncate text-xs font-medium', isActive ? 'text-foreground' : 'text-muted-foreground')}>
                      {phase.label}
                    </span>
                    <span className="block text-[10px] text-muted-foreground">
                      {phase.agents.length > 0 ? `${done}/${phase.agents.length} agents` : phase.status === 'pending' ? '等待中' : '无 agents'}
                    </span>
                  </span>
                  <span className="ml-auto shrink-0 text-muted-foreground">{phaseStatusIcon(phase)}</span>
                </button>
                {index < run.phases.length - 1 && <span className="mx-1 hidden h-px w-3 shrink-0 bg-border sm:block" />}
              </div>
            )
          })}
        </div>

        <div className="flex flex-col gap-3">
          <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
            <div className="text-xs text-muted-foreground">
              <span className="font-medium text-foreground">当前阶段</span>
              <span className="mx-1.5">·</span>
              Phase {run.current_phase} / {run.phases.length}
              <span className="mx-1.5">·</span>
              Agent {finishedAgents} / {agents.length} 已完成
            </div>
            <div className="flex flex-wrap items-center gap-2">
              {run.status === 'running' && onCancel && (
                <Button
                  variant="outline"
                  size="sm"
                  onClick={onCancel}
                  disabled={cancelPending}
                  className="text-destructive hover:text-destructive"
                >
                  <Ban className="h-3.5 w-3.5" />
                  取消运行
                </Button>
              )}
              <RunExportMenu run={run} events={events} />
              {onShowMetrics && (
                <Button variant="ghost" size="sm" onClick={onShowMetrics} className={cn(showMetrics && 'text-primary')}>
                  分析
                </Button>
              )}
              {onToggleDensity && (
                <Button variant="ghost" size="sm" onClick={onToggleDensity} title={`Density: ${density}`}>
                  密度
                </Button>
              )}
              {onShowShortcuts && (
                <Button variant="ghost" size="icon" onClick={onShowShortcuts} title="Keyboard shortcuts" aria-label="Keyboard shortcuts">
                  <MoreHorizontal className="h-4 w-4" />
                </Button>
              )}
            </div>
          </div>
          <ProgressBar
            current={finishedAgents}
            total={agents.length}
            percent={agentProgress}
            label="Agent 完成度"
            showShimmer={run.status === 'running'}
          />
        </div>
      </div>
    </section>
  )
}
