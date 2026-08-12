-- Persist the canonical directory used as the agent process working directory.
ALTER TABLE runs ADD COLUMN working_dir TEXT;
CREATE INDEX IF NOT EXISTS idx_runs_working_dir ON runs(working_dir);
