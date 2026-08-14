import { cn } from '@/lib/utils'
import { formatTokens, formatElapsed } from '@/lib/format'
import type { AgentResultCache } from '@/api/types'
import { Check, X, Loader, Circle } from 'lucide-react'

const roleStyles: Record<string, string> = {
  producer: 'bg-muted text-muted-foreground',
  adversary: 'bg-muted text-muted-foreground',
  voter: 'bg-muted text-muted-foreground',
  default: 'bg-muted text-muted-foreground',
}

const statusIcon: Record<string, typeof Check> = {
  done: Check,
  failed: X,
  running: Loader,
  pending: Circle,
}

interface AgentCardProps {
  agent: AgentResultCache
  compact?: boolean
  onClick?: () => void
}

export function AgentCard({ agent, compact = false, onClick }: AgentCardProps) {
  const roleClass = roleStyles[agent.role] ?? roleStyles.default
  const StatusIcon = statusIcon[agent.status] ?? Circle

  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={`Open agent ${agent.display_name || agent.name || agent.short_id || agent.agent_id}`}
      className={cn(
        'group block w-full cursor-pointer rounded-lg border bg-card text-left transition-all hover:border-primary/40 hover:shadow-md',
        compact ? 'grid grid-cols-[9px_minmax(0,1fr)_auto_auto_auto] items-center gap-2.5 px-2.5 py-2' : 'p-3',
        agent.status === 'running' && 'border-foreground/40 border-l-2 border-l-foreground',
        agent.status === 'failed' && 'border-destructive/40',
        agent.status === 'pending' && 'opacity-50',
      )}
    >
      {compact ? (
        <>
          <StatusIcon className={cn(
            'h-3.5 w-3.5',
            agent.status === 'done' && 'text-primary',
            agent.status === 'failed' && 'text-destructive',
            agent.status === 'running' && 'text-foreground animate-spin',
            agent.status === 'pending' && 'text-muted-foreground',
          )} />
          <div className="min-w-0 truncate text-sm font-medium">{agent.display_name || agent.name || agent.short_id || agent.agent_id}</div>
          <span className="max-w-24 truncate text-[11px] text-muted-foreground">{agent.role}</span>
          <span className="whitespace-nowrap font-mono text-xs text-muted-foreground">{formatTokens(agent.tokens.input + agent.tokens.output)} tok</span>
          <span className="whitespace-nowrap font-mono text-xs text-muted-foreground">{agent.elapsed_ms > 0 ? formatElapsed(agent.elapsed_ms) : '—'}</span>
          {agent.error && <div className="col-span-full truncate text-xs text-destructive">{agent.error}</div>}
        </>
      ) : (
        <>
          <div className="mb-2 flex items-center justify-between">
            <span className={cn('rounded px-1.5 py-0.5 text-[10px] font-medium uppercase tracking-wide', roleClass)}>{agent.role}</span>
            <StatusIcon className={cn(
              'h-3.5 w-3.5',
              agent.status === 'done' && 'text-primary',
              agent.status === 'failed' && 'text-destructive',
              agent.status === 'running' && 'text-foreground animate-spin',
              agent.status === 'pending' && 'text-muted-foreground',
            )} />
          </div>
          <div className="truncate text-sm font-medium">{agent.display_name || agent.name || agent.short_id || agent.agent_id}</div>
          {agent.description && <div className="mt-0.5 truncate text-xs text-muted-foreground">{agent.description}</div>}
          {agent.output_preview && <div className="mt-1.5"><span className="text-[10px] font-semibold uppercase tracking-wide text-muted-foreground">Output</span><div className="mt-0.5 line-clamp-1 text-xs text-muted-foreground">{agent.output_preview}</div></div>}
          {agent.error && <div className="mt-1.5 line-clamp-1 text-xs text-destructive">{agent.error}</div>}
          <div className="mt-2 flex items-center justify-between font-mono text-xs text-muted-foreground"><span>{formatTokens(agent.tokens.input + agent.tokens.output)} tok</span><span>{agent.tool_calls} calls</span>{agent.elapsed_ms > 0 && <span>{formatElapsed(agent.elapsed_ms)}</span>}</div>
        </>
      )}
    </button>
  )
}
