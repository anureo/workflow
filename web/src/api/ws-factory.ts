import { apiConfig } from './config'
import { type WSClientOptions, type IWSClient } from './ws-client'
import { MockWSClient } from './ws-mock'

// ═══════════════════════════════════════════════════════════════════════
// URL Helpers
// ═══════════════════════════════════════════════════════════════════════

export function httpToWs(url: string): string {
  return url.replace(/^http/, 'ws')
}

export function buildWSUrl(path: string): string {
  const proto = globalThis.location?.protocol === 'https:' ? 'wss:' : 'ws:'
  const host = globalThis.location?.host ?? 'localhost'
  const base = apiConfig.baseURL.replace(/\/$/, '')

  if (/^wss?:\/\//.test(path)) return path
  if (path.startsWith('/')) return `${proto}//${host}${path}`

  return `${proto}//${host}${base}/${path}`
}

export function buildRunWSUrl(runId: string): string {
  // The daemon exposes one WebSocket endpoint, /mcp. It speaks MCP JSON-RPC;
  // run events are requested through REST because there is no run subscription
  // protocol on the daemon WebSocket.
  void runId
  return buildWSUrl('/mcp')
}

// ═══════════════════════════════════════════════════════════════════════
// Factory
// ═══════════════════════════════════════════════════════════════════════

export function createWSClient(opts: WSClientOptions): IWSClient {
  if (apiConfig.mode === 'mock') {
    return new MockWSClient(opts)
  }
  // The daemon's /mcp socket is MCP JSON-RPC, not the dashboard's old
  // subscribe/ping event protocol. Live event consumers use REST polling.
  opts.onStatus?.('error')
  opts.onEvent?.({
    type: 'error',
    error: new Error('Live WebSocket event subscriptions are unavailable; use REST polling'),
  })
  return new UnavailableWSClient()
}

class UnavailableWSClient implements IWSClient {
  readonly status = 'error' as const
  connect(): void {}
  send(_data: unknown): boolean { return false }
  close(): void {}
  subscribe(_topic: string): boolean { return false }
  unsubscribe(_topic: string): boolean { return false }
  getMetrics(): Readonly<import('./ws-client').WSMetrics> {
    return {
      connected_at: null,
      messages_sent: 0,
      messages_received: 0,
      reconnect_count: 0,
      bytes_received: 0,
      last_message_at: null,
    }
  }
  getActiveSubscriptions(): string[] { return [] }
}

export function createRunWSClient(
  runId: string,
  handlers: Pick<WSClientOptions, 'onMessage' | 'onStatus' | 'onEvent'>,
  extra?: Partial<Omit<WSClientOptions, 'url' | 'onMessage'>>,
): IWSClient {
  return createWSClient({
    url: buildRunWSUrl(runId),
    ...handlers,
    ...extra,
  })
}

export function isMockMode(): boolean {
  return apiConfig.mode === 'mock'
}

export type { IWSClient, WSClientOptions }
