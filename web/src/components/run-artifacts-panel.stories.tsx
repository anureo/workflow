import type { Meta, StoryObj } from '@storybook/react-vite'
import { RunArtifactsPanel } from './run-artifacts-panel'
import { fixtureArtifacts } from '@/stories/fixtures'

const meta = { title: 'Run Detail/Artifacts Panel', component: RunArtifactsPanel, parameters: { layout: 'centered' } } satisfies Meta<typeof RunArtifactsPanel>
export default meta
type Story = StoryObj<typeof meta>

export const WithArtifacts: Story = { args: { artifacts: fixtureArtifacts } }
export const Empty: Story = { args: { artifacts: [] } }
