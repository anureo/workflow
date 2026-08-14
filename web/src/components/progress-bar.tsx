import { cn } from '@/lib/utils'

interface ProgressBarProps {
  current: number
  total: number
  percent?: number
  label?: string
  showShimmer?: boolean
  className?: string
}

export function ProgressBar({ current, total, percent, label, showShimmer = false, className }: ProgressBarProps) {
  const pct = percent ?? (total > 0 ? Math.round((current / total) * 100) : 0)
  return (
    <div className={cn('flex min-w-0 items-center gap-2', className)}>
      {label && <span className="shrink-0 text-xs text-muted-foreground">{label}</span>}
      <span className="shrink-0 font-mono text-xs text-muted-foreground">{current}/{total}</span>
      <div className="relative h-1.5 min-w-16 flex-1 overflow-hidden rounded-full bg-muted">
        <div className={cn('h-full rounded-full transition-all duration-300', showShimmer ? 'shimmer bg-primary' : 'bg-primary')} style={{ width: `${pct}%` }} />
      </div>
      <span className="w-8 shrink-0 text-right font-mono text-xs text-muted-foreground">{pct}%</span>
    </div>
  )
}
