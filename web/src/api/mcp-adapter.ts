// ============================================================================
// MCP Adapter — Anureo WorkflowAPI implementation backed by the MCP WebSocket + HTTP REST.
//
// Uses the @anureo-workflow/dashboard-api package (Anureo WorkflowClient, McpClient, RunClient) for
// MCP operations and the existing httpClient for HTTP GET endpoints.
// Connects lazily (on first use) and auto-reconnects via Anureo WorkflowClient.
// ============================================================================

import { httpClient } from './http-client'
import { endpoints } from './endpoints'
import type {
  RunStatusResponse,
} from '@anureo-workflow/dashboard-api'
import type { AnureoWorkflowAPI } from './types-api'
import type {
  RunsResponse,
  RunCheckpoint,
  AgentEvent,
  DashboardStats,
  WorkflowSummary,
  WorkflowDetail,
  BackendConfig,
  RunFilters,
  StartRunRequest,
  StartRunResponse,
  CancelRunResponse,
  BackendTestResponse,
  RunLogsRequest,
  RunLogsResponse,
  RunArtifactsResponse,
  CreateBackendRequest,
  CreateBackendResponse,
  DeleteBackendResponse,
  WorkflowSaveRequest,
  WorkflowRunRequest,
  RunStatus,
  PhaseDetail,
  AgentResultCache,
} from './types'
import type { ApiHealth, ApiVersionInfo } from './common'

// ═══════════════════════════════════════════════════════════════════════════
// Helpers
// ═══════════════════════════════════════════════════════════════════════════

/**
 * Build the WebSocket base URL from the page's current location (same host:port).
 */
// ── Status mapping ────────────────────────────────────────────────────────

/**
 * Map MCP-style status strings to the frontend RunStatus union.
 * MCP uses 'partial' for in-progress runs; frontend expects 'running'.
 */
function mapRunStatus(status: string): RunStatus {
  if (status === 'partial') return 'running'
  if (status === 'completed' || status === 'failed' || status === 'cancelled') {
    return status as RunStatus
  }
  // Treat any unknown status as 'running' (e.g. 'created', 'queued')
  return 'running'
}

/**
 * Map MCP agent status strings to the frontend AgentStatus.
 */
function mapAgentStatus(status: string): AgentResultCache['status'] {
  if (status === 'done' || status === 'running' || status === 'pending' || status === 'failed') {
    return status
  }
  if (status === 'completed') return 'done'
  return 'pending'
}

// ── Type converters ───────────────────────────────────────────────────────

function convertPhaseAgentView(pav: RunStatusResponse['phases'][number]['agents'][number]): AgentResultCache {
  return {
    agent_id: pav.agent_id ?? pav.short_id,
    short_id: pav.short_id,
    name: pav.name ?? undefined,
    role: 'default',
    status: mapAgentStatus(pav.status),
    tokens: { input: 0, output: pav.tokens ?? 0 },
    elapsed_ms: 0,
    prompt_preview: pav.last_message ?? '',
    output_preview: '',
    description: pav.description ?? undefined,
    tool_calls: 0,
    error: pav.status === 'failed' ? pav.last_message ?? undefined : undefined,
  }
}

function convertPhaseView(pv: RunStatusResponse['phases'][number]): PhaseDetail {
  let status: PhaseDetail['status'] = 'pending'
  if (pv.status === 'completed') status = 'completed'
  else if (pv.status === 'running') status = 'running'

  return {
    phase_id: pv.phase_id,
    label: pv.label,
    role: 'default',
    status,
    agents: pv.agents.map(convertPhaseAgentView),
  }
}

function convertRunStatusResponse(resp: RunStatusResponse): RunCheckpoint {
  const elapsed_ms = resp.created_at
    ? Date.now() - new Date(resp.created_at).getTime()
    : 0

  return {
    run_id: resp.run_id,
    task: resp.task,
    status: mapRunStatus(resp.status),
    current_phase: resp.current_phase,
    phases: (resp.phases ?? []).map(convertPhaseView),
    findings: [],
    total_tokens: resp.total_tokens,
    total_tokens_detail: { input: 0, output: resp.total_tokens },
    started_at: resp.created_at,
    elapsed_ms,
  }
}

function convertWorkflowFile(wf: { name: string; description: string }): WorkflowSummary {
  return {
    name: wf.name,
    description: wf.description,
    phases: 0,
    agents: 0,
  }
}

/**
 * Convert MCP AgentEvent (snake_case) to frontend AgentEvent (PascalCase types).
 */
function convertMcpEvent(mcpEvent: unknown): AgentEvent {
  const ev = mcpEvent as Record<string, unknown>
  const type = ev.type as string

  // Map snake_case MCP event type to PascalCase frontend type
  const typeMap: Record<string, string> = {
    run_started: 'RunStarted',
    phase_started: 'PhaseStarted',
    agent_started: 'AgentStarted',
    agent_progress: 'AgentProgress',
    acp_request: 'AcpRequest',
    agent_done: 'AgentDone',
    phase_done: 'PhaseDone',
    run_done: 'RunDone',
  }

  const mappedType = typeMap[type] ?? type

  // Build a normalized event — the frontend type guard is lenient and only
  // checks for type, run_id, and ts fields.
  const base = {
    type: mappedType,
    run_id: (ev.run_id ?? '') as string,
    ts: (ev.ts ?? new Date().toISOString()) as string,
  }

  // Copy all remaining fields through
  const result: Record<string, unknown> = { ...base }
  for (const [key, value] of Object.entries(ev)) {
    if (key === 'type' || key === 'run_id' || key === 'ts') continue
    result[key] = value
  }

  return result as AgentEvent
}

// ═══════════════════════════════════════════════════════════════════════════
// MCP connection singleton
// ═══════════════════════════════════════════════════════════════════════════

/**
 * Reset the MCP client singleton (e.g. on auth change or forced disconnect).
 */
export function resetMcpClient(): void {
  // Live dashboard requests use the daemon's HTTP API and have no MCP state.
}

// ═══════════════════════════════════════════════════════════════════════════
// Adapter implementation
// ═══════════════════════════════════════════════════════════════════════════

function buildRunFilters(filters?: RunFilters): Record<string, string | undefined> {
  const params: Record<string, string | undefined> = {}
  if (filters?.status && filters.status !== 'all') params.status = filters.status
  if (filters?.time && filters.time !== 'all') params.time = filters.time
  if (filters?.q) params.q = filters.q
  return params
}

export const mcpAdapter: AnureoWorkflowAPI = {
  // ── Runs ────────────────────────────────────────────────────────────────

  runs: {
    /**
     * List runs via HTTP GET /api/runs.
     * The backend serves this endpoint via the REST API.
     */
    async list(filters?: RunFilters): Promise<RunsResponse> {
      return httpClient.get<RunsResponse>(endpoints.runs.list, {
        params: buildRunFilters(filters),
      })
    },

    /**
     * Get run checkpoint via MCP workflow_status.
     */
    async get(runId: string): Promise<RunCheckpoint> {
      const status = await httpClient.get<RunStatusResponse>(endpoints.runs.get(runId))
      return convertRunStatusResponse(status)
    },

    /**
     * Get run events via MCP workflow_events.
     */
    async getEvents(runId: string): Promise<AgentEvent[]> {
      const events = await httpClient.get<unknown[]>(endpoints.runs.events(runId))
      return events.map(convertMcpEvent)
    },

    /**
     * Start a run via MCP workflow_execute.
     */
    async start(req: StartRunRequest): Promise<StartRunResponse> {
      const result = await httpClient.post<{ run_id: string; status: string; ws_url: string }>(
        endpoints.runs.start,
        { path: req.workflow, args: { task: req.task }, backend: req.backend },
      )
      return {
        run_id: result.run_id,
        status: 'running',
        ws_url: result.ws_url,
      }
    },

    /**
     * Cancel a run via MCP workflow_cancel.
     */
    async cancel(runId: string): Promise<CancelRunResponse> {
      await httpClient.post<unknown>(endpoints.runs.cancel(runId))
      return {
        run_id: runId,
        status: 'cancelled',
        cancelled_at: new Date().toISOString(),
      }
    },

    /** Get run logs from the daemon REST API. */
    async getLogs(req: RunLogsRequest): Promise<RunLogsResponse> {
      return httpClient.get<RunLogsResponse>(endpoints.runs.logs(req.run_id), {
        params: {
          tail: req.tail,
          level: req.level,
        },
      })
    },

    /** Get artifacts generated under the run directory. */
    async getArtifacts(runId: string): Promise<RunArtifactsResponse> {
      return httpClient.get<RunArtifactsResponse>(endpoints.runs.artifacts(runId))
    },
  },

  // ── Stats ───────────────────────────────────────────────────────────────

  stats: {
    /**
     * Read dashboard stats from the daemon REST API.
     */
    async get(): Promise<DashboardStats> {
      return httpClient.get<DashboardStats>(endpoints.stats)
    },
  },

  // ── System ──────────────────────────────────────────────────────────────

  system: {
    /**
     * Health check via HTTP GET /api/health.
     */
    async health(): Promise<ApiHealth> {
      return httpClient.get<ApiHealth>(endpoints.health)
    },

    /** Version info from the daemon REST API. */
    async version(): Promise<ApiVersionInfo> {
      return httpClient.get<ApiVersionInfo>(endpoints.version)
    },
  },

  // ── Workflows ───────────────────────────────────────────────────────────

  workflows: {
    /** List workflow files via the daemon REST API. */
    async list(): Promise<WorkflowSummary[]> {
      const files = await httpClient.get<Array<{ name: string; description: string }>>(endpoints.workflows.list)
      return files.map(convertWorkflowFile)
    },

    /** Get workflow source via the daemon REST API. */
    async get(name: string): Promise<WorkflowDetail> {
      return httpClient.get<WorkflowDetail>(endpoints.workflows.get(name))
    },

    /** Save a workflow through the daemon REST API. */
    async save(req: WorkflowSaveRequest): Promise<WorkflowDetail> {
      return httpClient.put<WorkflowDetail>(endpoints.workflows.save(req.name), req)
    },

    /** Delete a workflow through the daemon REST API. */
    async delete(name: string): Promise<void> {
      await httpClient.delete<void>(endpoints.workflows.delete(name))
    },

    /** Start a workflow through the daemon REST API. */
    async run(req: WorkflowRunRequest): Promise<StartRunResponse> {
      const result = await httpClient.post<{ run_id: string; status: string; ws_url: string }>(
        endpoints.workflows.run(req.name),
        { args: req.task ? { topic: req.task } : undefined, backend: req.backend },
      )
      return {
        run_id: result.run_id,
        status: 'running',
        ws_url: result.ws_url,
      }
    },
  },

  // ── Backends ────────────────────────────────────────────────────────────

  backends: {
    /**
     * List registered daemon backends via the REST API.
     */
    async list(): Promise<BackendConfig[]> {
      return httpClient.get<BackendConfig[]>(endpoints.backends.list)
    },

    /** Test a registered backend through the daemon REST API. */
    async test(id: string): Promise<BackendTestResponse> {
      return httpClient.post<BackendTestResponse>(endpoints.backends.test(id))
    },

    /** Create/register a supported ACP backend in the daemon. */
    async create(req: CreateBackendRequest): Promise<CreateBackendResponse> {
      return httpClient.post<CreateBackendResponse>(endpoints.backends.create, req)
    },

    /** Remove a backend for subsequently started runs. */
    async delete(id: string): Promise<DeleteBackendResponse> {
      return httpClient.delete<DeleteBackendResponse>(endpoints.backends.delete(id))
    },
  },
}

export default mcpAdapter
