-- Agent sessions: add cache-hash correlation for cross-restart resume.
-- The hash identifies the agent invocation (prompt+phase); re-dispatched
-- agents on resume get a fresh agent_id, so the hash is the only way to
-- find a mid-flight session recorded before a process restart.
ALTER TABLE agent_sessions ADD COLUMN cache_hash TEXT;

CREATE INDEX IF NOT EXISTS idx_agent_sessions_run_cache_hash
    ON agent_sessions(run_id, cache_hash);
