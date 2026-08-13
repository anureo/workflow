import { useState } from 'react'
import { Check, Copy, Wrench } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { formatTime } from '@/lib/format'
import type { AgentEvent } from '@/api/types'

interface AgentMessagesProps {
  events: AgentEvent[]
}

function rawText(value: unknown): string {
  if (typeof value === 'string') return value
  try {
    return JSON.stringify(value, null, 2)
  } catch {
    return String(value)
  }
}

function CopyButton({ text }: { text: string }) {
  const [copied, setCopied] = useState(false)
  return (
    <Button variant="ghost" size="sm" className="h-7 w-7 p-0" onClick={() => {
      navigator.clipboard.writeText(text)
      setCopied(true)
      setTimeout(() => setCopied(false), 2000)
    }} aria-label="Copy tool request">
      {copied ? <Check className="h-3 w-3 text-primary" /> : <Copy className="h-3 w-3 text-muted-foreground" />}
    </Button>
  )
}

export function AgentMessages({ events }: AgentMessagesProps) {
  return (
    <section>
      <div className="mb-2 text-[11px] font-semibold uppercase tracking-wide text-muted-foreground">Messages</div>
      {events.length === 0 ? <div className="py-10 text-center text-xs text-muted-foreground">No messages available</div> : (
        <div className="space-y-2">
          {events.map((event, index) => (
            <div key={`${event.type}-${index}`} className="rounded-lg border border-border bg-card p-3">
              <div className="mb-1 flex items-center justify-between gap-2 text-[10px] uppercase tracking-wide text-muted-foreground">
                <span className="flex min-w-0 items-center gap-1.5">
                  {event.type === 'AcpRequest' && <Wrench className="h-3 w-3 text-primary" />}
                  {event.type.replace(/([A-Z])/g, ' $1').trim()}
                </span>
                <span className="shrink-0 font-mono">{event.ts ? formatTime(event.ts) : '—'}</span>
              </div>
              <div className="whitespace-pre-wrap break-words text-xs text-foreground">
                {event.type === 'AgentStarted' && event.prompt_preview}
                {event.type === 'AgentProgress' && event.delta.content}
                {event.type === 'AgentDone' && `Agent ${event.status}`}
                {event.type === 'AcpRequest' && <div>
                  <div className="flex items-center justify-between gap-2"><span>{event.method} request</span><CopyButton text={rawText(event.raw)} /></div>
                  <pre className="mt-2 max-h-64 overflow-auto whitespace-pre-wrap break-words rounded bg-bg-base p-2 font-mono text-[11px] text-muted-foreground">{rawText(event.raw)}</pre>
                </div>}
              </div>
            </div>
          ))}
        </div>
      )}
    </section>
  )
}
