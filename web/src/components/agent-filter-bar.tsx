import { useRef, useEffect } from 'react'
import { Search, X } from 'lucide-react'
import { cn } from '@/lib/utils'
import { Input } from '@/components/ui/input'
import { Button } from '@/components/ui/button'
import type { AgentRole, AgentStatus } from '@/api/types'

export type AgentFilterRole = AgentRole | 'all'
export type AgentFilterStatus = AgentStatus | 'all'

export interface AgentFilterState {
  query: string
  role: AgentFilterRole
  status: AgentFilterStatus
}

interface AgentFilterBarProps {
  filter: AgentFilterState
  onFilterChange: (filter: AgentFilterState) => void
  resultCount: number
  totalCount: number
  autoFocusKey?: string
}

const roleOptions: { value: AgentFilterRole; label: string; className: string }[] = [
  { value: 'all', label: 'All', className: 'text-muted-foreground' },
  { value: 'producer', label: 'Producer', className: 'text-muted-foreground' },
  { value: 'adversary', label: 'Adversary', className: 'text-muted-foreground' },
  { value: 'voter', label: 'Voter', className: 'text-muted-foreground' },
]

const statusOptions: { value: AgentFilterStatus; label: string; className: string }[] = [
  { value: 'all', label: 'All', className: 'text-muted-foreground' },
  { value: 'running', label: 'Running', className: 'text-muted-foreground' },
  { value: 'done', label: 'Done', className: 'text-primary' },
  { value: 'failed', label: 'Failed', className: 'text-destructive' },
  { value: 'pending', label: 'Pending', className: 'text-muted-foreground' },
]

export function AgentFilterBar({
  filter,
  onFilterChange,
  resultCount,
  totalCount,
  autoFocusKey,
}: AgentFilterBarProps) {
  const inputRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    if (autoFocusKey) {
      inputRef.current?.focus()
    }
  }, [autoFocusKey])

  const isFiltered = filter.query !== '' || filter.role !== 'all' || filter.status !== 'all'

  return (
    <div className="flex flex-wrap items-center gap-2 rounded-lg border border-border bg-card px-3 py-2">
      <div className="relative flex-1 min-w-[180px]">
        <Search className="absolute left-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground pointer-events-none" />
        <Input
          ref={inputRef}
          type="text"
          value={filter.query}
          onChange={(e) => onFilterChange({ ...filter, query: e.target.value })}
          placeholder="Search agents..."
          className="h-8 border-0 bg-transparent py-1.5 pl-8 pr-7 shadow-none focus-visible:ring-0"
        />
        {filter.query && (
          <Button
            type="button"
            variant="ghost"
            size="icon"
            onClick={() => onFilterChange({ ...filter, query: '' })}
            className="absolute right-1 top-1/2 h-6 w-6 -translate-y-1/2 text-muted-foreground"
          >
            <X className="h-3.5 w-3.5" />
          </Button>
        )}
      </div>

      <div className="flex items-center gap-1">
        {roleOptions.map((opt) => (
          <Button
            type="button"
            variant={filter.role === opt.value ? 'secondary' : 'ghost'}
            size="sm"
            key={opt.value}
            onClick={() => onFilterChange({ ...filter, role: opt.value })}
            className={cn('h-7 px-2 text-xs', filter.role === opt.value ? 'text-foreground' : opt.className)}
          >
            {opt.label}
          </Button>
        ))}
      </div>

      <div className="h-4 w-px bg-border" />

      <div className="flex items-center gap-1">
        {statusOptions.map((opt) => (
          <Button
            type="button"
            variant={filter.status === opt.value ? 'secondary' : 'ghost'}
            size="sm"
            key={opt.value}
            onClick={() => onFilterChange({ ...filter, status: opt.value })}
            className={cn('h-7 px-2 text-xs', filter.status === opt.value ? 'text-foreground' : opt.className)}
          >
            {opt.label}
          </Button>
        ))}
      </div>

      {isFiltered && (
        <div className="flex items-center gap-2 ml-auto">
          <span className="text-xs text-muted-foreground font-mono">
            {resultCount}/{totalCount}
          </span>
          <Button
            type="button"
            variant="link"
            size="sm"
            onClick={() => onFilterChange({ query: '', role: 'all', status: 'all' })}
            className="h-auto p-0 text-xs text-foreground"
          >
            Clear
          </Button>
        </div>
      )}
    </div>
  )
}
