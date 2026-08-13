import type { AgentEvent, AgentResultCache, LogLine, PhaseDetail, RunArtifact } from '@/api/types'

export const fixtureAgent: AgentResultCache = {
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

export const fixturePhases: PhaseDetail[] = [
  { phase_id: 1, label: 'Generate analysis', role: 'producer', status: 'completed', agents: [fixtureAgent] },
  { phase_id: 2, label: 'Adversarial review', role: 'adversary', status: 'running', agents: [{ ...fixtureAgent, agent_id: 'reviewer-04', status: 'running' }] },
  { phase_id: 3, label: 'Vote and converge', role: 'voter', status: 'pending', agents: [] },
]

export const fixtureAgentEvents: AgentEvent[] = [
  { type: 'AgentStarted', run_id: 'story-run', phase_id: 2, agent_id: fixtureAgent.agent_id, role: fixtureAgent.role, prompt_preview: fixtureAgent.prompt_preview, ts: '2026-08-13T10:42:01.000Z' },
  { type: 'AgentProgress', run_id: 'story-run', agent_id: fixtureAgent.agent_id, delta: { content: 'I will inspect the authentication flow first.' }, ts: '2026-08-13T10:42:08.000Z' },
  { type: 'AcpRequest', run_id: 'story-run', agent_id: fixtureAgent.agent_id, method: 'read_file', raw: { path: 'src/auth.ts' }, ts: '2026-08-13T10:42:10.000Z' },
  { type: 'AgentDone', run_id: 'story-run', agent_id: fixtureAgent.agent_id, status: 'done', tokens: fixtureAgent.tokens, elapsed_ms: fixtureAgent.elapsed_ms, ts: '2026-08-13T10:44:15.000Z' },
]

export const fixtureLogs: LogLine[] = [
  { ts: '2026-08-13T10:42:01.000Z', level: 'info', message: 'Agent session started', agent_id: fixtureAgent.agent_id },
  { ts: '2026-08-13T10:42:10.000Z', level: 'warn', message: 'Retrying backend request', agent_id: fixtureAgent.agent_id },
  { ts: '2026-08-13T10:42:12.000Z', level: 'error', message: 'Tool request failed: connection timeout', agent_id: fixtureAgent.agent_id },
]

export const fixtureArtifacts: RunArtifact[] = [
  { run_id: 'story-run', name: 'findings.json', path: 'artifacts/findings.json', size: 14_220, mime_type: 'application/json', created_at: '2026-08-13T10:44:15.000Z' },
  { run_id: 'story-run', name: 'review.md', path: 'artifacts/review.md', size: 8_192, mime_type: 'text/markdown', created_at: '2026-08-13T10:44:15.000Z' },
]
