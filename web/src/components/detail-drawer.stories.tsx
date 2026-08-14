import type { Meta, StoryObj } from '@storybook/react-vite'
import type { ReactElement } from 'react'
import { DetailDrawer } from './detail-drawer'
import type { AgentEvent, AgentResultCache } from '@/api/types'

const agent: AgentResultCache = {
  agent_id: 'reviewer-03',
  role: 'adversary',
  status: 'done',
  tokens: { input: 8100, output: 4300 },
  elapsed_ms: 134_000,
  prompt_preview: 'Review the generated implementation for edge cases.',
  output_preview: 'The implementation misses token expiration handling.',
  description: 'Review generated outputs for edge cases',
  tool_calls: 2,
}

const events: AgentEvent[] = [
  { type: 'AgentStarted', run_id: 'story-run', phase_id: 2, agent_id: agent.agent_id, role: agent.role, prompt_preview: agent.prompt_preview, ts: '2026-08-13T10:42:01.000Z' },
  { type: 'AgentProgress', run_id: 'story-run', agent_id: agent.agent_id, delta: { content: 'I will inspect the authentication flow first.' }, ts: '2026-08-13T10:42:08.000Z' },
  { type: 'AcpRequest', run_id: 'story-run', agent_id: agent.agent_id, method: 'read_file', raw: { path: 'src/auth.ts' }, ts: '2026-08-13T10:42:10.000Z' },
  { type: 'AgentDone', run_id: 'story-run', agent_id: agent.agent_id, status: 'done', tokens: agent.tokens, elapsed_ms: agent.elapsed_ms, ts: '2026-08-13T10:44:15.000Z' },
]

const meta = {
  title: 'Run Detail/Agent Detail Panel',
  component: DetailDrawer,
  parameters: { layout: 'fullscreen' },
  decorators: [(Story: () => ReactElement) => <div className="h-[720px] w-[460px] ml-auto"><Story /></div>],
  args: { agent, events, phaseLabel: 'Adversarial review', open: true, onOpenChange: () => undefined },
} satisfies Meta<typeof DetailDrawer>

export default meta
type Story = StoryObj<typeof meta>

export const Completed: Story = {}
export const Running: Story = { args: { agent: { ...agent, status: 'running' } } }
export const Empty: Story = { args: { agent: null, open: false } }
