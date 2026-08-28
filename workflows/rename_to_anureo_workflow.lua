-- rename_to_anureo_workflow.lua
-- 用 Anureo Workflow 自身的工作流系统，把整个 anureo-workflow 项目改名为 anureo-workflow。
--
-- 替换规则（大小写敏感，按特异性从高到低）：
--   anureo_workflow_core     → anureo_workflow_core        (Rust crate name in use statements)
--   anureo_workflow_storage  → anureo_workflow_storage
--   anureo_workflow_runtime  → anureo_workflow_runtime
--   anureo_workflow_adapters → anureo_workflow_adapters
--   anureo_workflow_planner  → anureo_workflow_planner
--   anureo_workflow_service  → anureo_workflow_service
--   anureo_workflow_mcp      → anureo_workflow_mcp
--   anureo-workflow-core     → anureo-workflow-core        (Cargo.toml package names & paths)
--   anureo-workflow-cli      → anureo-workflow-cli
--   AnureoWorkflowBuilder   → AnureoWorkflowBuilder      (struct / type names)
--   AnureoWorkflowError     → AnureoWorkflowError
--   Anureo Workflow          → Anureo Workflow             (main facade struct)
--   .anureo/        → .anureo/           (runtime dirs)
--   anureo/workflow → anureo/workflow (repo URL)
--   name = "anureo-workflow" → name = "anureo-workflow"    (binary name)
--   "anureo-workflow"        → "anureo-workflow"           (remaining string literals)

meta = {
    phases = {
        {
            label = "dirs",
            detail = "Rename 9 crate directories from anureo-workflow-* to anureo-workflow-*",
            agents = 1,
            depends_on = {}
        },
        {
            label = "content",
            detail = "Batch find-replace anureo-workflow→anureo-workflow in all source/config/doc files, grouped by crate",
            agents = 8,
            depends_on = { 0 }
        },
        {
            label = "verify",
            detail = "Run cargo check and report any remaining 'anureo-workflow' references",
            agents = 1,
            depends_on = { 1 }
        }
    },
    reasoning = "Three-phase rename: first move directories (so paths are stable for subsequent edits), then fan-out parallel agents to mechanically replace all 'anureo-workflow' tokens in source/config/docs, finally verify the build compiles and no stray references remain."
}

function main()
    budget(300000, 12)

    -- ── Phase 1: Rename directories ──────────────────────────────
    phase("dirs", 1)

    local dirs_result = agent({
        prompt = "You are performing a project rename from 'anureo-workflow' to 'anureo-workflow' in the Rust workspace at C:\\Users\\heycj\\dev\\anureo-workflow.\n\n"
            .. "TASK: Rename the following 9 crate directories under crates/ using your file-move/rename capability:\n\n"
            .. "  crates/anureo-workflow-core     → crates/anureo-workflow-core\n"
            .. "  crates/anureo-workflow-storage  → crates/anureo-workflow-storage\n"
            .. "  crates/anureo-workflow-runtime  → crates/anureo-workflow-runtime\n"
            .. "  crates/anureo-workflow-adapters → crates/anureo-workflow-adapters\n"
            .. "  crates/anureo-workflow-planner  → crates/anureo-workflow-planner\n"
            .. "  crates/anureo-workflow-service  → crates/anureo-workflow-service\n"
            .. "  crates/anureo-workflow          → crates/anureo-workflow\n"
            .. "  crates/anureo-workflow-mcp      → crates/anureo-workflow-mcp\n"
            .. "  crates/anureo-workflow-cli      → crates/anureo-workflow-cli\n\n"
            .. "IMPORTANT:\n"
            .. "- Rename ALL 9 directories. Do not skip any.\n"
            .. "- Use PowerShell or your move/rename tool. On Windows use 'Move-Item' or 'Rename-Item'.\n"
            .. "- Do NOT touch the target/ directory.\n"
            .. "- Do NOT touch the .anureo/ directory (runtime state).\n\n"
            .. "Return a JSON object: { 'renamed': ['anureo-workflow-core', 'anureo-workflow-storage', ...], 'errors': [] }"
    })

    local renamed = dirs_result.output.renamed or {}
    log("Phase 1 complete: renamed " .. #renamed .. " directories")

    -- ── Phase 2: Parallel content replacement ────────────────────
    phase("content", 8)

    -- Define the replacement rules as a single block that every agent receives
    local rules = [[
REPLACEMENT RULES (apply EXACTLY, case-sensitive, in this order):
  1. anureo_workflow_core     → anureo_workflow_core
  2. anureo_workflow_storage  → anureo_workflow_storage
  3. anureo_workflow_runtime  → anureo_workflow_runtime
  4. anureo_workflow_adapters → anureo_workflow_adapters
  5. anureo_workflow_planner  → anureo_workflow_planner
  6. anureo_workflow_service  → anureo_workflow_service
  7. anureo_workflow_mcp      → anureo_workflow_mcp
  8. anureo-workflow-core     → anureo-workflow-core
  9. anureo-workflow-cli      → anureo-workflow-cli
  10. AnureoWorkflowBuilder  → AnureoWorkflowBuilder
  11. AnureoWorkflowError    → AnureoWorkflowError
  12. Anureo Workflow         → Anureo Workflow
  13. .anureo/       → .anureo/
  14. anureo/workflow → anureo/workflow
  15. "anureo-workflow"       → "anureo-workflow"
  16. 'anureo-workflow'       → 'anureo-workflow'
  17. name = "anureo-workflow" → name = "anureo-workflow"

IMPORTANT NOTES:
- Apply rules in order (most specific first) to avoid partial replacements.
- Rule 12 (Anureo Workflow→Anureo Workflow) is a SUPERSET — only apply AFTER rules 10-11 to avoid AnureoWorkflowBuilder getting double-replaced.
- Actually, since we go specific→general: first replace AnureoWorkflowBuilder→AnureoWorkflowBuilder and AnureoWorkflowError→AnureoWorkflowError, THEN replace remaining Anureo Workflow→Anureo Workflow. This is correct.
- For rules 13-16, these are for string literals, paths, and doc comments.
- Do NOT modify any file under target/ or .anureo/.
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
            name = "anureo-workflow-core",
            detail = "crates/anureo-workflow-core/ — Cargo.toml + all .rs files",
            files = "crates/anureo-workflow-core/Cargo.toml and all crates/anureo-workflow-core/src/**/*.rs"
        },
        {
            name = "anureo-workflow-runtime",
            detail = "crates/anureo-workflow-runtime/ — Cargo.toml + all .rs files",
            files = "crates/anureo-workflow-runtime/Cargo.toml and all crates/anureo-workflow-runtime/src/**/*.rs"
        },
        {
            name = "anureo-workflow-storage",
            detail = "crates/anureo-workflow-storage/ — Cargo.toml + all .rs files",
            files = "crates/anureo-workflow-storage/Cargo.toml and all crates/anureo-workflow-storage/src/**/*.rs"
        },
        {
            name = "anureo-workflow-adapters",
            detail = "crates/anureo-workflow-adapters/ — Cargo.toml + all .rs files",
            files = "crates/anureo-workflow-adapters/Cargo.toml and all crates/anureo-workflow-adapters/src/**/*.rs"
        },
        {
            name = "anureo-workflow-planner+service",
            detail = "crates/anureo-workflow-planner/ and crates/anureo-workflow-service/ — Cargo.toml + all .rs files",
            files = "crates/anureo-workflow-planner/Cargo.toml, crates/anureo-workflow-planner/src/**/*.rs, crates/anureo-workflow-service/Cargo.toml, crates/anureo-workflow-service/src/**/*.rs"
        },
        {
            name = "anureo-workflow+mcp+cli",
            detail = "crates/anureo-workflow/ and crates/anureo-workflow-mcp/ and crates/anureo-workflow-cli/ — Cargo.toml + all .rs files",
            files = "All .toml and .rs files under crates/anureo-workflow/, crates/anureo-workflow-mcp/, crates/anureo-workflow-cli/"
        },
        {
            name = "docs-configs",
            detail = "README.md, CHANGELOG.md, CONTRIBUTING.md, .gitignore, workflows/*.lua, examples/*.lua",
            files = "README.md, CHANGELOG.md, CONTRIBUTING.md, .gitignore, all *.lua under workflows/ and examples/"
        },
    }

    local results = parallel(tasks, function(task)
        return {
            prompt = "You are performing a mechanical project rename from 'anureo-workflow' to 'anureo-workflow' "
                .. "in the Rust workspace at C:\\Users\\heycj\\dev\\anureo-workflow (now being renamed to anureo-workflow).\n\n"
                .. "YOUR TASK GROUP: " .. task.name .. "\n"
                .. "Files to process: " .. task.files .. "\n\n"
                .. rules .. "\n\n"
                .. "INSTRUCTIONS:\n"
                .. "1. Read each file in your task group using your Read tool.\n"
                .. "2. Apply ALL applicable replacement rules to each file using Edit (or Write for full rewrites).\n"
                .. "3. After editing, verify no 'anureo-workflow' (case-insensitive) remains in the files you edited.\n"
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
        prompt = "You are the verification agent for a project rename from 'anureo-workflow' to 'anureo-workflow' "
            .. "in the Rust workspace at C:\\Users\\heycj\\dev\\anureo-workflow.\n\n"
            .. "TASK:\n"
            .. "1. Search for any remaining 'anureo-workflow' references (case-insensitive) in all files under crates/, workflows/, examples/, "
            .. "and root-level files (Cargo.toml, README.md, etc). EXCLUDE: target/, .anureo/, .git/, Cargo.lock (lockfile may still reference old published versions).\n"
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
        workflow = "rename_to_anureo_workflow",
        project = "anureo-workflow → anureo-workflow rename",
        directories_renamed = #renamed,
        files_modified = total_files,
        total_replacements = total_replacements,
        phase2_errors = all_errors,
        verification = verify_result.output,
    })
end
