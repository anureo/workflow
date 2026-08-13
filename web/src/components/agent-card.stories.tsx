import type { Meta, StoryObj } from '@storybook/react-vite'
import { AgentCard } from './agent-card'
import type { AgentResultCache } from '@/api/types'

const baseAgent: AgentResultCache = {
  agent_id: 'reviewer-03',
  role: 'adversary',
  status: 'done',
  tokens: { input: 8100, output: 4300 },
  elapsed_ms: 134_000,
  prompt_preview: 'Review the generated implementation for edge cases.',
  output_preview: 'The implementation misses token expiration handling.',
  description: 'Review generated outputs for edge cases',
  tool_calls: 8,
}

const meta = {
  title: 'Run Detail/Agent Card',
  component: AgentCard,
  parameters: { layout: 'centered' },
  args: { onClick: () => undefined },
} satisfies Meta<typeof AgentCard>

export default meta
type Story = StoryObj<typeof meta>

export const Done: Story = { args: { agent: baseAgent } }

export const Running: Story = {
  args: { agent: { ...baseAgent, status: 'running', output_preview: 'Inspecting authentication flow...' } },
}

export const Failed: Story = {
  args: {
    agent: {
      ...baseAgent,
      status: 'failed',
      output_preview: '',
      error: 'Connection timeout while calling backend',
    },
  },
}

export const PendingCompact: Story = {
  args: { agent: { ...baseAgent, status: 'pending' }, compact: true },
}
