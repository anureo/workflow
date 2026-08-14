import { useState } from 'react'
import type { Meta, StoryObj } from '@storybook/react-vite'
import { AgentFilterBar, type AgentFilterState } from './agent-filter-bar'

const meta = { title: 'Run Detail/Agent Filter Bar', component: AgentFilterBar, parameters: { layout: 'centered' } } satisfies Meta<typeof AgentFilterBar>
export default meta
type Story = StoryObj<typeof meta>

function InteractiveFilter() {
  const [filter, setFilter] = useState<AgentFilterState>({ query: '', role: 'all', status: 'all' })
  return <AgentFilterBar filter={filter} onFilterChange={setFilter} resultCount={filter.status === 'failed' ? 1 : 5} totalCount={5} />
}

export const Interactive: Story = {
  args: {
    filter: { query: '', role: 'all', status: 'all' },
    onFilterChange: () => undefined,
    resultCount: 5,
    totalCount: 5,
  },
  render: () => <InteractiveFilter />,
}
export const Filtered: Story = { args: { filter: { query: 'reviewer', role: 'adversary', status: 'running' }, onFilterChange: () => undefined, resultCount: 1, totalCount: 5 } }
