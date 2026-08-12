-- rename_to_loom_workflow.lua
-- 用 Loom Workflow 自身的工作流系统，把整个 loom-workflow 项目改名为 loom-workflow。
--
-- 替换规则（大小写敏感，按特异性从高到低）：
--   loom_workflow_core     → loom_workflow_core        (Rust crate name in use statements)
--   loom_workflow_storage  → loom_workflow_storage
--   loom_workflow_runtime  → loom_workflow_runtime
--   loom_workflow_adapters → loom_workflow_adapters
--   loom_workflow_planner  → loom_workflow_planner
--   loom_workflow_service  → loom_workflow_service
--   loom_workflow_mcp      → loom_workflow_mcp
--   loom-workflow-core     → loom-workflow-core        (Cargo.toml package names & paths)
--   loom-workflow-cli      → loom-workflow-cli
--   LoomWorkflowBuilder   → LoomWorkflowBuilder      (struct / type names)
--   LoomWorkflowError     → LoomWorkflowError
--   Loom Workflow          → Loom Workflow             (main facade struct)
--   .loom/        → .loom/           (runtime dirs)
--   hi-youichi/loom-workflow → hi-youichi/loom-workflow (repo URL)
--   name = "loom-workflow" → name = "loom-workflow"    (binary name)
--   "loom-workflow"        → "loom-workflow"           (remaining string literals)

meta = {
    phases = {
        {
            label = "dirs",
            detail = "Rename 9 crate directories from loom-workflow-* to loom-workflow-*",
            agents = 1,
            depends_on = {}
        },
        {
            label = "content",
            detail = "Batch find-replace loom-workflow→loom-workflow in all source/config/doc files, grouped by crate",
            agents = 8,
            depends_on = { 0 }
        },
        {
            label = "verify",
            detail = "Run cargo check and report any remaining 'loom-workflow' references",
            agents = 1,
            depends_on = { 1 }
        }
    },
    reasoning = "Three-phase rename: first move directories (so paths are stable for subsequent edits), then fan-out parallel agents to mechanically replace all 'loom-workflow' tokens in source/config/docs, finally verify the build compiles and no stray references remain."
}

function main()
    budget(300000, 12)

    -- ── Phase 1: Rename directories ──────────────────────────────
    phase("dirs", 1)

    local dirs_result = agent({
        prompt = "You are performing a project rename from 'loom-workflow' to 'loom-workflow' in the Rust workspace at C:\\Users\\heycj\\dev\\loom-workflow.\n\n"
            .. "TASK: Rename the following 9 crate directories under crates/ using your file-move/rename capability:\n\n"
            .. "  crates/loom-workflow-core     → crates/loom-workflow-core\n"
            .. "  crates/loom-workflow-storage  → crates/loom-workflow-storage\n"
            .. "  crates/loom-workflow-runtime  → crates/loom-workflow-runtime\n"
            .. "  crates/loom-workflow-adapters → crates/loom-workflow-adapters\n"
            .. "  crates/loom-workflow-planner  → crates/loom-workflow-planner\n"
            .. "  crates/loom-workflow-service  → crates/loom-workflow-service\n"
            .. "  crates/loom-workflow          → crates/loom-workflow\n"
            .. "  crates/loom-workflow-mcp      → crates/loom-workflow-mcp\n"
            .. "  crates/loom-workflow-cli      → crates/loom-workflow-cli\n\n"
            .. "IMPORTANT:\n"
            .. "- Rename ALL 9 directories. Do not skip any.\n"
            .. "- Use PowerShell or your move/rename tool. On Windows use 'Move-Item' or 'Rename-Item'.\n"
            .. "- Do NOT touch the target/ directory.\n"
            .. "- Do NOT touch the .loom/ directory (runtime state).\n\n"
            .. "Return a JSON object: { 'renamed': ['loom-workflow-core', 'loom-workflow-storage', ...], 'errors': [] }"
    })

    local renamed = dirs_result.output.renamed or {}
    log("Phase 1 complete: renamed " .. #renamed .. " directories")

    -- ── Phase 2: Parallel content replacement ────────────────────
    phase("content", 8)

    -- Define the replacement rules as a single block that every agent receives
    local rules = [[
REPLACEMENT RULES (apply EXACTLY, case-sensitive, in this order):
  1. loom_workflow_core     → loom_workflow_core
  2. loom_workflow_storage  → loom_workflow_storage
  3. loom_workflow_runtime  → loom_workflow_runtime
  4. loom_workflow_adapters → loom_workflow_adapters
  5. loom_workflow_planner  → loom_workflow_planner
  6. loom_workflow_service  → loom_workflow_service
  7. loom_workflow_mcp      → loom_workflow_mcp
  8. loom-workflow-core     → loom-workflow-core
  9. loom-workflow-cli      → loom-workflow-cli
  10. LoomWorkflowBuilder  → LoomWorkflowBuilder
  11. LoomWorkflowError    → LoomWorkflowError
  12. Loom Workflow         → Loom Workflow
  13. .loom/       → .loom/
  14. hi-youichi/loom-workflow → hi-youichi/loom-workflow
  15. "loom-workflow"       → "loom-workflow"
  16. 'loom-workflow'       → 'loom-workflow'
  17. name = "loom-workflow" → name = "loom-workflow"

IMPORTANT NOTES:
- Apply rules in order (most specific first) to avoid partial replacements.
- Rule 12 (Loom Workflow→Loom Workflow) is a SUPERSET — only apply AFTER rules 10-11 to avoid LoomWorkflowBuilder getting double-replaced.
- Actually, since we go specific→general: first replace LoomWorkflowBuilder→LoomWorkflowBuilder and LoomWorkflowError→LoomWorkflowError, THEN replace remaining Loom Workflow→Loom Workflow. This is correct.
- For rules 13-16, these are for string literals, paths, and doc comments.
- Do NOT modify any file under target/ or .loom/.
- Use your Read tool to read each file, then use Edit/Write to apply ALL applicable replacements.
- Be thorough: a file may need multiple different rules applied.
]]

    -- Group tasks for parallel execution
    local tasks = {
        {
            name = "root-cargo",
            detail = "Root Cargo.toml (workspace members, repository URL) and Cargo.lock",
            files = "Cargo.toml, Cargo.lock"
        },
        {
            name = "loom-workflow-core",
            detail = "crates/loom-workflow-core/ — Cargo.toml + all .rs files",
            files = "crates/loom-workflow-core/Cargo.toml and all crates/loom-workflow-core/src/**/*.rs"
        },
        {
            name = "loom-workflow-runtime",
            detail = "crates/loom-workflow-runtime/ — Cargo.toml + all .rs files",
            files = "crates/loom-workflow-runtime/Cargo.toml and all crates/loom-workflow-runtime/src/**/*.rs"
        },
        {
            name = "loom-workflow-storage",
            detail = "crates/loom-workflow-storage/ — Cargo.toml + all .rs files",
            files = "crates/loom-workflow-storage/Cargo.toml and all crates/loom-workflow-storage/src/**/*.rs"
        },
        {
            name = "loom-workflow-adapters",
            detail = "crates/loom-workflow-adapters/ — Cargo.toml + all .rs files",
            files = "crates/loom-workflow-adapters/Cargo.toml and all crates/loom-workflow-adapters/src/**/*.rs"
        },
        {
            name = "loom-workflow-planner+service",
            detail = "crates/loom-workflow-planner/ and crates/loom-workflow-service/ — Cargo.toml + all .rs files",
            files = "crates/loom-workflow-planner/Cargo.toml, crates/loom-workflow-planner/src/**/*.rs, crates/loom-workflow-service/Cargo.toml, crates/loom-workflow-service/src/**/*.rs"
        },
        {
            name = "loom-workflow+mcp+cli",
            detail = "crates/loom-workflow/ and crates/loom-workflow-mcp/ and crates/loom-workflow-cli/ — Cargo.toml + all .rs files",
            files = "All .toml and .rs files under crates/loom-workflow/, crates/loom-workflow-mcp/, crates/loom-workflow-cli/"
        },
        {
            name = "docs-configs",
            detail = "README.md, CHANGELOG.md, CONTRIBUTING.md, .gitignore, workflows/*.lua, examples/*.lua",
            files = "README.md, CHANGELOG.md, CONTRIBUTING.md, .gitignore, all *.lua under workflows/ and examples/"
        },
    }

    local results = parallel(tasks, function(task)
        return {
            prompt = "You are performing a mechanical project rename from 'loom-workflow' to 'loom-workflow' "
                .. "in the Rust workspace at C:\\Users\\heycj\\dev\\loom-workflow (now being renamed to loom-workflow).\n\n"
                .. "YOUR TASK GROUP: " .. task.name .. "\n"
                .. "Files to process: " .. task.files .. "\n\n"
                .. rules .. "\n\n"
                .. "INSTRUCTIONS:\n"
                .. "1. Read each file in your task group using your Read tool.\n"
                .. "2. Apply ALL applicable replacement rules to each file using Edit (or Write for full rewrites).\n"
                .. "3. After editing, verify no 'loom-workflow' (case-insensitive) remains in the files you edited.\n"
                .. "4. Be meticulous — missing even one reference will break the build.\n\n"
                .. "Return JSON: { 'task': '" .. task.name .. "', 'files_modified': <count>, 'total_replacements': <count>, 'errors': [] }"
        }
    end)

    -- Collect stats
    local total_files = 0
    local total_replacements = 0
    local all_errors = {}
    for _, r in ipairs(results) do
        if r.ok and r.output then
            total_files = total_files + (r.output.files_modified or 0)
            total_replacements = total_replacements + (r.output.total_replacements or 0)
            if r.output.errors then
                for _, e in ipairs(r.output.errors) do
                    table.insert(all_errors, e)
                end
            end
        end
    end
    log("Phase 2 complete: " .. total_files .. " files modified, " .. total_replacements .. " replacements, " .. #all_errors .. " errors")

    -- ── Phase 3: Verify ──────────────────────────────────────────
    phase("verify", 1)

    local verify_result = agent({
        prompt = "You are the verification agent for a project rename from 'loom-workflow' to 'loom-workflow' "
            .. "in the Rust workspace at C:\\Users\\heycj\\dev\\loom-workflow.\n\n"
            .. "TASK:\n"
            .. "1. Search for any remaining 'loom-workflow' references (case-insensitive) in all files under crates/, workflows/, examples/, "
            .. "and root-level files (Cargo.toml, README.md, etc). EXCLUDE: target/, .loom/, .git/, Cargo.lock (lockfile may still reference old published versions).\n"
            .. "2. Fix any remaining references you find using the replacement rules.\n"
            .. "3. Run 'cargo check' in the workspace root to verify the project compiles.\n"
            .. "4. If cargo check fails, read the errors and fix the root cause (likely missed replacements).\n\n"
            .. "Return JSON: {\n"
            .. "  'remaining_references': [{file, line, text}],\n"
            .. "  'fixed_during_verify': <count>,\n"
            .. "  'cargo_check_passed': true/false,\n"
            .. "  'cargo_errors': [string],\n"
            .. "  'summary': 'one-line summary'\n"
            .. "}"
    })

    -- ── Final report ─────────────────────────────────────────────
    report({
        workflow = "rename_to_loom_workflow",
        project = "loom-workflow → loom-workflow rename",
        directories_renamed = #renamed,
        files_modified = total_files,
        total_replacements = total_replacements,
        phase2_errors = all_errors,
        verification = verify_result.output,
    })
end
