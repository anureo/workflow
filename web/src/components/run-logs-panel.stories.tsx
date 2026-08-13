import type { Meta, StoryObj } from '@storybook/react-vite'
import { RunLogsPanel } from './run-logs-panel'
import { fixtureLogs } from '@/stories/fixtures'

const meta = { title: 'Run Detail/Logs Panel', component: RunLogsPanel, parameters: { layout: 'centered' } } satisfies Meta<typeof RunLogsPanel>
export default meta
type Story = StoryObj<typeof meta>

export const MixedLevels: Story = { args: { logs: fixtureLogs, hasMore: true } }
export const Empty: Story = { args: { logs: [] } }
