import { useState } from 'react'
import type { Meta, StoryObj } from '@storybook/react-vite'
import { AgentCard } from './agent-card'
import { DetailDrawer } from './detail-drawer'
import { Timeline } from './timeline'
import { fixtureAgent, fixtureAgentEvents, fixturePhases } from '@/stories/fixtures'

function Workspace() {
  const [phaseId, setPhaseId] = useState(2)
  const [agent, setAgent] = useState(fixtureAgent)
  const activePhase = fixturePhases.find((phase) => phase.phase_id === phaseId) ?? fixturePhases[0]

  return (
    <div className="grid h-[720px] grid-cols-[220px_minmax(260px,1fr)_minmax(380px,0.95fr)] overflow-hidden rounded-lg border border-border bg-bg-surface">
      <aside className="min-h-0 overflow-y-auto border-r border-border p-4">
        <div className="mb-3 text-xs font-semibold uppercase tracking-wide text-muted-foreground">Timeline</div>
        <Timeline phases={fixturePhases} selectedPhaseId={phaseId} onSelectPhase={setPhaseId} />
      </aside>
      <main className="min-h-0 overflow-y-auto p-4">
        <div className="mb-4 text-lg font-semibold">Phase {activePhase.phase_id} — {activePhase.label}</div>
        <div className="space-y-2">
          {activePhase.agents.length > 0 ? activePhase.agents.map((item) => <AgentCard key={item.agent_id} agent={item} onClick={() => setAgent(item)} />) : <div className="py-12 text-center text-sm text-muted-foreground">No agents assigned</div>}
        </div>
      </main>
      <DetailDrawer agent={agent} events={fixtureAgentEvents} phaseLabel={activePhase.label} open onOpenChange={() => undefined} />
    </div>
  )
}

const meta = { title: 'Pages/Run Detail Workspace', component: Workspace, parameters: { layout: 'fullscreen' } } satisfies Meta<typeof Workspace>
export default meta
type Story = StoryObj<typeof meta>

export const SelectedAgent: Story = {}
