--------------------------------------------
-- Goal: Add deterministic end-to-end coverage for Web-required APIs
-- Arch:
--   inventory ==> design ==> implement ==> verify
-- Flow: source evidence -> test strategy -> implementation -> real test run
--------------------------------------------
meta = {
  reasoning = "First map the real daemon contract and current Playwright setup, then implement deterministic API E2E coverage and verify it against a real listener.",
  phases = {
    { label = "inventory", description = "盘点 Web 所需接口、Daemon 启动和现有测试缺口", agents = 1, dynamic = false },
    { label = "design", description = "设计不静默跳过的 E2E 测试矩阵与 fixture", agents = 1, dynamic = false },
    { label = "implement", description = "实现 Web API E2E 测试及必要测试基础设施", agents = 1, dynamic = false },
    { label = "verify", description = "运行 E2E、构建和相关 Rust 测试并修复问题", agents = 1, dynamic = false },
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
  budget(900000, 90)

  phase("inventory", 1)
  local inventory = run_agent({
    name = "web-e2e-inventory",
    description = "Inventory the real Web API contract and test infrastructure",
    timeout_ms = 240000,
    prompt = [[
你是 Anureo Workflow Web E2E 审计 agent。只读检查当前工作区，不编辑文件。

请读取：
- crates/anureo-workflow-daemon/src/dashboard.rs、server.rs、run_session.rs；
- web/playwright.config.ts、web/package.json、web/e2e/*.spec.ts、web/e2e/helpers.ts；
- Web API 客户端、hooks、pages 以及 daemon CLI 的启动参数；
- 现有 Rust integration/E2E tests。

输出普通文本报告，逐项列出 Web 实际依赖的接口（方法、路径、成功/错误响应），现有测试覆盖，哪些用例会静默 skip，以及在 Windows 上启动真实 mock daemon 的可靠方案。必须引用路径和符号作为证据，不要调用 workflow_validate_schema。
]],
  })
  if not inventory.ok then
    report({ error = "盘点失败", detail = inventory.status })
    return
  end

  phase("design", 1)
  local design = run_agent({
    name = "web-e2e-design",
    description = "Design a deterministic, non-skipping Web API E2E matrix",
    timeout_ms = 300000,
    prompt = [[
基于下面的代码盘点，设计可执行的 Web API E2E 方案。不要编辑文件，不要调用 workflow_validate_schema。

要求：
1. 测试必须请求真实 HTTP 监听端口，而不是只测 handler 函数；
2. 采用项目现有技术栈，优先复用 Playwright 或现有 Rust E2E fixture，避免引入不必要依赖；
3. mock backend、临时 ANUREO_WORKFLOW_HOME/base_dir、随机可用端口必须隔离且可清理；
4. Daemon 启动失败必须让测试失败，不能把连接失败转成 skip；
5. 覆盖 Web 页面真实使用的 health、version、stats、runs 列表/详情、events/logs（若接口确实存在）、workflows、backends，以及不支持方法的状态码；
6. 对空数据和错误输入也要有断言，避免只断言 200；
7. 如果现有 daemon 启动方式不适合 Playwright，请给出最小的 Rust integration E2E 或可复用 test helper 方案。

盘点报告：
]] .. output_of(inventory) .. [[
]],
  })
  if not design.ok then
    report({ error = "设计失败", detail = design.status })
    return
  end

  phase("implement", 1)
  local implement = run_agent({
    name = "web-e2e-implement",
    description = "Implement deterministic Web API end-to-end tests",
    timeout_ms = 600000,
    prompt = [[
你是 Anureo Workflow 测试实现 agent。请根据盘点和设计直接编辑当前工作区，完成 Web 所需接口的真实 E2E 测试。

实现要求：
- 保留已有用户改动和已有测试；只修改完成 E2E 所需文件；
- 测试真实 daemon HTTP server，不要用 mock response 替代被测 API；
- 必须有稳定的 mock backend 与临时数据目录/端口隔离；
- daemon 不可启动、页面服务不可用、接口契约不符时必须 fail，禁止 test.skip 掩盖环境/实现错误；
- 测试成功响应 JSON 的关键字段、空集合、非法 run id/query、错误方法状态码；
- 若使用 Playwright，改进 web/playwright.config.ts 的 webServer 生命周期或增加明确的 daemon fixture；若使用 Rust，测试文件放在合理的 crate tests 目录并使用真实 TCP；
- 不要为了测试修改生产代码返回伪造数据；如确实缺少可测试的启动能力，做最小、通用的测试辅助改动并补测试；
- 遵守 Rust/TypeScript 现有风格，不关闭类型检查，不使用 workflow_validate_schema。

设计报告：
]] .. output_of(design) .. [[
]],
  })
  if not implement.ok then
    report({ error = "实现失败", detail = implement.status })
    return
  end

  phase("verify", 1)
  local verify = run_agent({
    name = "web-e2e-verify",
    description = "Run and repair the new Web API E2E suite",
    timeout_ms = 600000,
    prompt = [[
你是最终验证 agent。检查当前全部改动，保留用户改动，不要 reset/checkout。

运行适用的验证：
- Web: npm install 若依赖已存在则不要重复安装；npm run build；npm run test:e2e；
- Rust: cargo fmt -- --check；与新增 E2E 相关的 cargo test；必要时 cargo clippy -p 相关crate --all-targets -- -D warnings。

重点确认：
1. E2E 实际启动真实 daemon 并访问真实 HTTP 端口；
2. 没有把 daemon/接口不可用转成 skip；
3. 测试结束后进程、临时目录、SQLite sidecar 不污染仓库；
4. 测试覆盖矩阵与当前 dashboard API 声明一致；
5. Windows/PowerShell 环境下命令可执行。

发现问题直接修复并重新运行相关命令。返回普通文本，列出文件、测试命令、结果和剩余 blocker；不要调用 workflow_validate_schema。

实现结果：
]] .. output_of(implement) .. [[
]],
  })
  if not verify.ok then
    report({ error = "验证失败", detail = verify.status })
    return
  end

  report({ inventory = output_of(inventory), design = output_of(design), implement = output_of(implement), verify = output_of(verify) })
end
