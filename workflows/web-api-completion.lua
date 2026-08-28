--------------------------------------------
-- Goal: Complete the Anureo Workflow web API integration end to end
-- Arch:
--   audit ==> backend-contracts ==> frontend-live-client ==> verify
-- Flow: repository evidence -> implementation findings -> code changes -> build/tests
--------------------------------------------
meta = {
  reasoning = "Use sequential agents so the API contract is established before backend and frontend changes, then verify the integrated result.",
  phases = {
    { label = "audit", description = "审计当前 Web API、daemon 路由和前端适配层", agents = 1, dynamic = false },
    { label = "backend", description = "实现 daemon 侧缺失的真实 Web API", agents = 1, dynamic = false },
    { label = "frontend", description = "接通前端 live API 并修复构建问题", agents = 1, dynamic = false },
    { label = "verify", description = "运行构建与测试并修复集成问题", agents = 1, dynamic = false },
  },
}

local function run_agent(opts)
  local ok, result = pcall(agent, opts)
  if not ok or type(result) ~= "table" then
    log("agent 调用失败: " .. tostring(result), "error")
    return { ok = false, output = "agent failure: " .. tostring(result) }
  end
  return result
end

local function output_of(result)
  if result and result.ok then
    return tostring(result.output or "")
  end
  return "[agent failed: " .. tostring(result and result.status or "unknown") .. "]"
end

function main()
  budget(900000, 80)

  phase("audit", 1)
  local audit = run_agent({
    name = "web-api-audit",
    description = "Audit current backend/frontend API integration",
    timeout_ms = 240000,
    prompt = [[
你是 Anureo Workflow 项目的架构审计 agent。请在当前工作区 C:\Users\heycj\dev\anureo-workflow 中读取真实源码，不要假设文档是最新的。

审计范围：
1. crates/anureo-workflow-daemon/src/dashboard.rs、server.rs、run_session.rs，以及 anureo-workflow service/query/MCP 暴露的实际能力；
2. web/src/api 下的 endpoints.ts、api-client.ts、mcp-adapter.ts、types.ts、config.ts；
3. web/src/pages 和 hooks 对接口的调用；
4. web/package.json、web/dashboard 包和 vite 配置；
5. 当前未提交改动必须保留，不要编辑文件。

目标是让 Web dashboard 的声明接口和真实 daemon 能力一致。列出：后端真实缺失的端点、前端真实缺失或错误的适配、编译/类型风险，以及推荐的实现顺序。返回清晰的普通文本审计报告，包含路径、符号和证据；不要调用 workflow_validate_schema。
]],
  })
  if not audit.ok then
    report({ error = "审计失败", detail = audit.status })
    return
  end
  log("审计完成")

  phase("backend", 1)
  local backend = run_agent({
    name = "web-api-backend",
    description = "Implement the backend API required by the current dashboard",
    timeout_ms = 420000,
    prompt = [[
你是 Anureo Workflow Rust 后端实现 agent。请基于当前源码完成 Web dashboard 所需的后端 API，直接编辑文件。

必须先阅读 crates/anureo-workflow-daemon/src/dashboard.rs、server.rs、run_session.rs、anureo-workflow-service 的公开服务方法、anureo-workflow query 模块和相关测试。不要凭空设计与现有领域模型冲突的 JSON。

实现原则：
- 保留用户现有改动；只修改完成此任务所需文件；
- 将实际可安全支持的接口加入 daemon HTTP 路由，并使用现有 service/query 能力；
- 对暂时无法安全实现的接口，不要伪造成功响应，明确保持 404/405 或给出一致错误；
- 至少补齐前端 live 模式当前真正需要的 health、runs 列表/详情/events、stats/version 的后端契约，若启动/取消可由现有服务安全复用则一并实现；
- 处理 URL query、路径编码、HTTP 方法和错误状态；
- 添加针对新增路由的 Rust 单元/集成测试，避免只改实现不验证；
- 遵守项目日志和错误处理规范，不使用 println!/eprintln!。

参考审计结果：
]] .. output_of(audit) .. [[

完成后运行针对性 cargo fmt/test（至少 cargo test -p anureo-workflow-daemon），用普通文本说明修改文件、关键改动、验证结果和 blockers；不要调用 workflow_validate_schema。
]],
  })
  if not backend.ok then
    report({ error = "后端实现失败", detail = backend.status })
    return
  end
  log("后端阶段完成")

  phase("frontend", 1)
  local frontend = run_agent({
    name = "web-api-frontend",
    description = "Make the React dashboard use the implemented live API",
    timeout_ms = 420000,
    prompt = [[
你是 Anureo Workflow Web 前端实现 agent。请直接编辑当前工作区中的 web 项目，把 live API 集成完成到可构建、可运行的程度。

先读取 web/src/api 全部相关文件、pages/hooks、web/dashboard 包和当前 Rust daemon 路由。不要把 mock 当作真实实现，也不要删除 mock fallback。保留现有用户改动。

要求：
- 修复 npm run build 当前报告的全部 TypeScript 错误；
- 使 live 模式的 API 类型、路径、响应形状与 daemon 实际契约一致；
- 默认 mock 模式可以保留，但代码必须明确 live/mock 分流；
- 对后端暂未支持的功能，前端应显示可理解的 unavailable/error 状态，不要假装成功；
- 修复 WebSocket 端点/协议与当前 daemon 的实际行为不一致之处；
- 不要引入不在 package.json 的依赖，除非确有必要且同步更新 lockfile；
- 运行 npm run build，并在返回前说明未解决的问题。

后端 agent 的结果：
]] .. output_of(backend) .. [[
]],
  })
  if not frontend.ok then
    report({ error = "前端实现失败", detail = frontend.status })
    return
  end
  log("前端阶段完成")

  phase("verify", 1)
  local verify = run_agent({
    name = "web-api-verify",
    description = "Verify and fix the integrated web API implementation",
    timeout_ms = 420000,
    prompt = [[
你是最终验证和修复 agent。请检查当前工作区的完整改动，不要重置或覆盖用户已有改动。

执行并分析：
1. cargo fmt -- --check；
2. cargo test -p anureo-workflow-daemon；
3. 若依赖可用，cargo clippy -p anureo-workflow-daemon --all-targets -- -D warnings；
4. 在 web 目录运行 npm run build；
5. 用源码对照检查 web/src/api/endpoints.ts 的声明是否仍然超出后端实际支持，live adapter 是否有明显运行时错误。

对能在当前范围内修复的问题直接编辑文件并重新运行对应验证。不要通过关闭 TypeScript 检查、删除测试、伪造后端响应或扩大 mock 范围来“修复”。用普通文本明确每个验证命令结果和未解决问题；不要调用 workflow_validate_schema。
]],
  })
  if not verify.ok then
    report({ error = "验证阶段失败", detail = verify.status })
    return
  end

  report({ audit = output_of(audit), backend = output_of(backend), frontend = output_of(frontend), verify = output_of(verify) })
end
