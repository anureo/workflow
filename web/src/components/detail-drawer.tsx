import { useMemo } from 'react'
import { Wrench, X } from 'lucide-react'
import { AgentMessages } from '@/components/agent-messages'
import { StatusBadge } from '@/components/status-badge'
import { Button } from '@/components/ui/button'
import { formatElapsed, formatTokens } from '@/lib/format'
import { cn } from '@/lib/utils'
import type { AgentEvent, AgentResultCache } from '@/api/types'

const roleStyles: Record<string, string> = {
  producer: 'bg-muted text-muted-foreground',
  adversary: 'bg-muted text-muted-foreground',
  voter: 'bg-muted text-muted-foreground',
  default: 'bg-muted text-muted-foreground',
}

interface AgentDetailPanelProps {
  agent: AgentResultCache | null
  events: AgentEvent[]
  phaseLabel?: string
  open: boolean
  onOpenChange: (open: boolean) => void
}

export function DetailDrawer({ agent, events, phaseLabel, open, onOpenChange }: AgentDetailPanelProps) {
  const agentEvents = useMemo(
    () => agent
      ? events.filter((event) => {
          if (!('agent_id' in event) || typeof event.agent_id !== 'string' || typeof agent.agent_id !== 'string') return false
          return event.agent_id === agent.agent_id
            || event.agent_id.startsWith(agent.agent_id)
            || agent.agent_id.startsWith(event.agent_id)
        })
      : [],
    [agent, events],
  )
  const panel = (
    <section className="fixed inset-0 z-40 flex h-screen min-h-0 min-w-0 flex-col border-l border-border bg-bg-surface lg:static lg:h-auto">
      {!agent || !open ? (
        <div className="flex flex-1 flex-col items-center justify-center px-8 text-center">
          <div className="mb-3 rounded-full border border-border bg-card p-3 text-muted-foreground">
            <Wrench className="h-5 w-5" />
          </div>
          <div className="text-sm font-medium text-foreground">Select an agent</div>
          <p className="mt-1 max-w-xs text-xs text-muted-foreground">
            Choose an agent from the middle panel to inspect its messages, tool calls, and output.
          </p>
        </div>
      ) : (
        <>
          <div className="shrink-0 border-b border-border px-5 py-4">
            <div className="flex items-start justify-between gap-3">
              <div className="min-w-0">
                <div className="truncate font-display text-lg font-semibold">{agent.display_name || agent.name || agent.short_id || agent.agent_id}</div>
                <div className="mt-1 flex flex-wrap items-center gap-2">
                  <StatusBadge status={agent.status} />
                  <span className={cn('rounded px-1.5 py-0.5 text-[10px] font-medium uppercase', roleStyles[agent.role] ?? roleStyles.default)}>
                    {agent.role}
                  </span>
                </div>
              </div>
              <Button variant="ghost" size="sm" className="h-7 w-7 shrink-0 p-0" onClick={() => onOpenChange(false)} title="Close agent detail">
                <X className="h-4 w-4" />
              </Button>
            </div>
            <div className="mt-3 text-xs text-muted-foreground">
              {phaseLabel ?? 'Current phase'} · {agent.tool_calls} tool calls · {formatTokens(agent.tokens.input + agent.tokens.output)} tokens
            </div>
          </div>

          <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
            <div className="space-y-4">
              <div className="grid grid-cols-2 gap-2">
                {[
                  ['Tokens', formatTokens(agent.tokens.input + agent.tokens.output)],
                  ['Elapsed', agent.elapsed_ms > 0 ? formatElapsed(agent.elapsed_ms) : '—'],
                  ['Tool Calls', String(agent.tool_calls)],
                  ['Status', agent.status],
                ].map(([label, value]) => (
                  <div key={label} className="rounded-lg border border-border bg-card p-3">
                    <div className="text-[11px] text-muted-foreground">{label}</div>
                    <div className="mt-1 font-mono text-sm capitalize">{value}</div>
                  </div>
                ))}
              </div>
              {agent.description && <DetailBlock label="Description" value={agent.description} />}
              {agent.error && <DetailBlock label="Error" value={agent.error} danger />}
              <AgentMessages events={agentEvents} />
              {agent.output_preview ? <DetailBlock label="Output" value={agent.output_preview} /> : <Empty text="No output data" />}
            </div>
          </div>
        </>
      )}
    </section>
  )

  return panel
}

function DetailBlock({ label, value, danger = false }: { label: string; value: string; danger?: boolean }) {
  return (
    <div className="mt-4">
      <div className={cn('mb-2 text-[11px] font-semibold uppercase tracking-wide', danger ? 'text-destructive' : 'text-muted-foreground')}>{label}</div>
      <div className={cn('whitespace-pre-wrap break-words rounded-lg border p-3 text-xs', danger ? 'border-destructive/30 bg-destructive/5 text-destructive' : 'border-border bg-card text-muted-foreground')}>{value}</div>
    </div>
  )
}

function Empty({ text }: { text: string }) {
  return <div className="py-10 text-center text-xs text-muted-foreground">{text}</div>
}
