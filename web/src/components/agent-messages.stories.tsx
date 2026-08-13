import type { Meta, StoryObj } from '@storybook/react-vite'
import { AgentMessages } from './agent-messages'
import type { AgentEvent } from '@/api/types'

const runId = 'story-run'
const agentId = 'reviewer-03'

const events: AgentEvent[] = [
  { type: 'AgentStarted', run_id: runId, phase_id: 2, agent_id: agentId, role: 'adversary', prompt_preview: 'Review the authentication flow for security gaps.', ts: '2026-08-13T10:42:01.000Z' },
  { type: 'AgentProgress', run_id: runId, agent_id: agentId, delta: { content: 'I will inspect token expiration and refresh handling.' }, ts: '2026-08-13T10:42:08.000Z' },
  { type: 'AcpRequest', run_id: runId, agent_id: agentId, method: 'read_file', raw: { path: 'src/auth.ts' }, ts: '2026-08-13T10:42:10.000Z' },
  { type: 'AgentDone', run_id: runId, agent_id: agentId, status: 'done', tokens: { input: 8100, output: 4300 }, elapsed_ms: 134_000, ts: '2026-08-13T10:44:15.000Z' },
]

const meta = {
  title: 'Run Detail/Agent Messages',
  component: AgentMessages,
  parameters: { layout: 'centered' },
} satisfies Meta<typeof AgentMessages>

export default meta
type Story = StoryObj<typeof meta>

export const Default: Story = { args: { events } }
export const Empty: Story = { args: { events: [] } }
