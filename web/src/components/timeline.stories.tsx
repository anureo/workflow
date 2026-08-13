import type { Meta, StoryObj } from '@storybook/react-vite'
import { Timeline } from './timeline'
import type { PhaseDetail } from '@/api/types'

const phases: PhaseDetail[] = [
  { phase_id: 1, label: 'Generate analysis', role: 'producer', status: 'completed', agents: [] },
  { phase_id: 2, label: 'Adversarial review', role: 'adversary', status: 'running', agents: [
    { agent_id: 'reviewer-01', role: 'adversary', status: 'running', tokens: { input: 100, output: 40 }, elapsed_ms: 30_000, prompt_preview: '', output_preview: '', tool_calls: 2 },
  ] },
  { phase_id: 3, label: 'Vote and converge', role: 'voter', status: 'pending', agents: [] },
]

const meta = {
  title: 'Run Detail/Phase Timeline',
  component: Timeline,
  parameters: { layout: 'centered' },
  args: { phases, onSelectPhase: () => undefined },
} satisfies Meta<typeof Timeline>

export default meta
type Story = StoryObj<typeof meta>

export const Running: Story = { args: { selectedPhaseId: 2 } }
export const FirstPhaseSelected: Story = { args: { selectedPhaseId: 1 } }
