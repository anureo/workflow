import type { Meta, StoryObj } from '@storybook/react-vite'
import { EventStream } from './event-stream'
import { fixtureAgentEvents } from '@/stories/fixtures'

const meta = { title: 'Run Detail/Event Stream', component: EventStream, parameters: { layout: 'centered' } } satisfies Meta<typeof EventStream>
export default meta
type Story = StoryObj<typeof meta>

export const WithEvents: Story = { args: { events: fixtureAgentEvents } }
export const Empty: Story = { args: { events: [] } }
