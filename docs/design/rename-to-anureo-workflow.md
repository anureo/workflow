# Anureo Workflow 全量命名方案

> **状态**: 📝 设计阶段
> **目标**: 统一项目的产品、CLI、Rust crate、运行时目录和集成配置命名为 Anureo Workflow，不保留历史兼容层
> **范围**: 本仓库及其对外 Rust API、CLI、MCP、daemon、安装脚本、文档和 Loom 集成

---

## 1. 背景与目标

当前项目已经具备完整的多 crate、CLI、MCP、daemon 和 Web 集成。为了与 Loom 的产品边界保持清晰，本项目统一使用 **Anureo Workflow** 作为产品名称，使用 `anureo-workflow` 作为机器可识别名称。

本次改名是一次全量 breaking change：新版本只读取新的 `.anureo` 数据目录和 `ANUREO_WORKFLOW_*` 环境变量，不提供历史 CLI、crate、环境变量或公共类型兼容入口。已有运行数据视为旧版本数据，由用户自行清理或保留备份。

改名完成后，项目对外的唯一品牌是 **Anureo Workflow**：

```text
Loom                         上层 Agent 平台
Anureo Workflow                Lua-based multi-agent workflow runtime
anureo-workflow                CLI / 主 Cargo package
anureo-workflow-*              workspace crates
```

## 2. 设计决策

| 维度 | 决定 | 说明 |
|---|---|---|
| 产品名称 | `Anureo Workflow` | 面向用户、文档、MCP 和 Web UI 的正式名称 |
| CLI binary | `anureo-workflow` | 只提供新 binary 名称 |
| 顶层 Cargo package | `anureo-workflow` | 对应 Rust crate `anureo_workflow` |
| 子 crate 前缀 | `anureo-workflow-*` | Cargo package 使用连字符，Rust import 使用下划线 |
| 公共 facade 类型 | `AnureoWorkflow` / `AnureoWorkflowBuilder` | 全量替换 `AnureoWorkflow` / `AnureoWorkflowBuilder` |
| 数据目录 | `~/.anureo/` | 只读取新目录 |
| 环境变量 | `ANUREO_WORKFLOW_*` | 只识别新变量 |
| MCP server name | `anureo-workflow` | MCP initialize 信息和客户端配置统一使用新名称 |
| GitHub repository | `anureo/workflow` | 远程仓库改名后同步所有链接 |
| 数据迁移 | 不提供 | checkpoint、events、SQLite 和 daemon 状态重新开始 |
| API 兼容 | 不提供 | 旧 crate、旧类型和旧 CLI 均视为废弃 |

## 3. 最终命名映射

### 3.1 Workspace crates

| package | Cargo package 名称 | Rust import |
|---|---|---|
| `anureo-workflow` | `anureo-workflow` | `anureo_workflow` |
| `anureo-workflow-core` | `anureo-workflow-core` | `anureo_workflow_core` |
| `anureo-workflow-skills` | `anureo-workflow-skills` | `anureo_workflow_skills` |
| `anureo-workflow-storage` | `anureo-workflow-storage` | `anureo_workflow_storage` |
| `anureo-workflow-runtime` | `anureo-workflow-runtime` | `anureo_workflow_runtime` |
| `anureo-workflow-adapters` | `anureo-workflow-adapters` | `anureo_workflow_adapters` |
| `anureo-workflow-planner` | `anureo-workflow-planner` | `anureo_workflow_planner` |
| `anureo-workflow-service` | `anureo-workflow-service` | `anureo_workflow_service` |
| `anureo-workflow-mcp` | `anureo-workflow-mcp` | `anureo_workflow_mcp` |
| `anureo-workflow-cli` | `anureo-workflow-cli` | `anureo_workflow_cli` |
| `anureo-workflow-daemon` | `anureo-workflow-daemon` | `anureo_workflow_daemon` |

对应目录统一采用 package 名称，例如：

```text
crates/anureo-workflow-core
    └── Cargo.toml: name = "anureo-workflow-core"
```

### 3.2 公共类型和符号

| 对外符号 | 最终符号 |
|---|---|
| facade | `AnureoWorkflow` |
| builder | `AnureoWorkflowBuilder` |
| error | `AnureoWorkflowError` |
| MCP server | `AnureoWorkflowMcpServer` |
| service crate | `anureo_workflow_service` |
| core crate | `anureo_workflow_core` |
| home variable | `ANUREO_WORKFLOW_HOME` |
| mock behavior variable | `ANUREO_WORKFLOW_MOCK_BEHAVIOR` |

类型名中的 `AnureoWorkflow` 可以在文档中简写为 “Anureo Workflow”，但 Rust 标识符保持无空格形式。

## 4. 运行时目录与配置

### 4.1 默认目录

新版本只使用以下目录：

```text
~/.anureo/
├── config.toml
├── logs/
│   ├── anureo-workflow.log
│   └── daemon.log
├── runs/
└── daemon.pid
```

运行时实现只保留以下新路径：

```text
~/.anureo/
.anureo/runs/
ANUREO_WORKFLOW_HOME
ANUREO_WORKFLOW_MOCK_BEHAVIOR
```

程序不得自动探测、读取或迁移旧路径。测试应使用临时目录设置 `ANUREO_WORKFLOW_HOME`，避免依赖开发者机器上的旧数据。

### 4.2 配置文件

配置文件中的 section、字段和日志默认值统一替换为 Anureo Workflow 语义。若字段本身是通用概念（例如 `backend`、`log`、`concurrency`），只修改品牌相关的描述和默认路径，不进行无必要的结构调整。

## 5. CLI 与 MCP

### 5.1 CLI

最终命令示例：

```bash
anureo-workflow --version
anureo-workflow run --workflow examples/hello.lua --backend mock
anureo-workflow list
anureo-workflow status <run-id>
anureo-workflow resume <run-id>
anureo-workflow mcp serve
anureo-workflow daemon
```

所有帮助文本、错误信息、shell completion、安装脚本和 release artifact 均使用 `anureo-workflow`。不提供历史软链接或隐藏 alias。

### 5.2 MCP

MCP server 的 server info 和配置示例改为：

```json
{
  "mcpServers": {
    "anureo-workflow": {
      "command": "anureo-workflow",
      "args": ["mcp", "serve"]
    }
  }
}
```

MCP 工具名（例如 `execute_workflow`、`get_run_status`）属于功能 API，不因品牌改名而改变；crate、类型名、server name、文档标题和启动命令需要改变。

## 6. 外部 Loom 集成

外部 Loom 项目中的依赖和 import 必须同步修改：

```toml
anureo-workflow = { version = "..." }
anureo-workflow-core = { version = "..." }
```

```rust
use anureo_workflow::AnureoWorkflow;
use anureo_workflow_core::contract::backend::AgentBackend;
```

`[patch.crates-io]`、workspace path dependency、tool-workflow 的构建脚本和测试配置必须指向新 package。由于本次不提供兼容层，Loom 和 Anureo Workflow 应在同一变更窗口内完成依赖切换。

## 7. 实施计划

### Phase 1：workspace 与符号重命名

1. 重命名 `crates/anureo-workflow-*` 目录。
2. 修改根 `Cargo.toml` 的 workspace members、repository 和 package metadata。
3. 修改所有子 crate 的 `[package] name`、description、keywords 和 dependency path。
4. 全量替换 Rust import、类型名、模块名、测试和 examples。
5. 重新生成 `Cargo.lock`。

### Phase 2：运行时和 CLI 重命名

1. 将 binary 改为 `anureo-workflow`。
2. 重命名 `ANUREO_WORKFLOW_*` 环境变量。
3. 重命名默认 home、日志、run、PID 文件路径。
4. 修改 daemon discovery、autostart 和 process 管理逻辑。
5. 修改安装脚本、release 文件名和版本检查命令。

### Phase 3：MCP、Web 与外部集成

1. 修改 MCP server name 和配置示例。
2. 修改 MCP 文档和客户端连接配置。
3. 修改 Web Dashboard 标题、品牌文案和静态资源引用。
4. 修改外部 Loom 项目的依赖、import 和 patch 配置。

### Phase 4：文档与残留清理

1. 更新 README、CONTRIBUTING、AGENTS、CHANGELOG 和 `docs/`。
2. 更新 workflow 文件中的品牌名、路径和命令。
3. 删除旧名称相关的兼容代码、旧测试和旧安装说明。
4. 对全仓库执行旧名称扫描，只允许在本设计文档的历史说明中保留必要引用。

## 8. 改动文件清单

| 范围 | 改动内容 |
|---|---|
| `Cargo.toml` | workspace members、repository、metadata |
| `Cargo.lock` | package name 和依赖名称重新生成 |
| `crates/anureo-workflow-*` | 目录、package、Rust imports、公共类型和测试 |
| `install.sh` / `install.ps1` | 下载地址、binary 名、安装路径和提示 |
| CLI source | binary、命令帮助、配置、日志、daemon、环境变量 |
| MCP source | server name、类型名、配置文案 |
| daemon source | home 目录、PID 文件、日志路径、进程命令 |
| `README.md` / `CONTRIBUTING.md` / `AGENTS.md` | 项目名称、命令、crate 表和开发说明 |
| `docs/` | 架构图、代码示例、链接、MCP 和 Loom 集成说明 |
| `examples/` / `workflows/` | 命令、路径和 prompt 中的品牌信息 |
| `web/` | Dashboard 品牌名和页面标题 |

## 9. 测试与验收

### 9.1 静态扫描

在目标源码和文档范围内执行：

```powershell
rg -n -i "anureo-workflow|ANUREO_WORKFLOW" . -g '!target/**' -g '!.git/**'
```

扫描结果中不应存在旧的当前实现引用。若保留历史说明，必须明确标记为历史名称，而不是可执行命令、crate、环境变量或路径。

### 9.2 构建与测试

```powershell
cargo fmt -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release
```

### 9.3 CLI 与数据目录

验证以下行为：

```powershell
anureo-workflow --version
anureo-workflow run --workflow examples/hello.lua --backend mock
anureo-workflow list
anureo-workflow status <run-id>
anureo-workflow mcp serve
```

并确认：

- 新数据写入 `~/.anureo/` 或 `ANUREO_WORKFLOW_HOME` 指定目录。
- 不会创建或读取其他历史运行目录。
- `ANUREO_WORKFLOW_HOME` 和 `ANUREO_WORKFLOW_MOCK_BEHAVIOR` 会影响对应的运行时行为。
- daemon PID、日志和 runs 均使用 `.anureo` 目录。
- MCP initialize 返回的 server name 为 `anureo-workflow`。

### 9.4 外部集成

在 Loom 项目中验证：

- `cargo check` 能解析所有 `anureo-workflow-*` package。
- workflow tool 能启动、查询、取消和 resume run。
- `[patch.crates-io]` 不再引用旧 package。
- 不存在 `use anureo_workflow_*` 或 `anureo-workflow = { ... }` 依赖。

## 10. 风险与处理

| 风险 | 处理 |
|---|---|
| Cargo package 全量改名导致下游构建失败 | 接受 breaking change，在发布说明中明确要求同步升级 |
| 旧 run 无法读取 | 接受数据重置，发布前提醒用户备份或清理旧目录 |
| Windows 安装器仍下载旧 binary | 将安装脚本、release artifact 和 smoke test 放入同一验收项 |
| 文档或 workflow 残留旧命令 | 以 `rg` 扫描作为合并门槛 |
| Loom 与本仓库版本错配 | 在同一分支或同一发布窗口更新两边依赖，并执行跨仓库集成测试 |
| GitHub repository 改名造成链接失效 | 先完成仓库重命名，再统一替换文档、安装脚本和 Cargo metadata 链接 |

## 11. 不在本次范围内的内容

- 不修改 Lua DSL 的语法和语义。
- 不修改 workflow 执行模型、scheduler、checkpoint 数据结构的业务含义。
- 不重设计 MCP 工具参数和返回结构。
- 不增加旧数据迁移器或兼容读取器。
- 不保留 `anureo-workflow` 作为隐藏 CLI alias、Rust type alias、crate re-export 或环境变量别名。

## 12. 完成定义

当以下条件全部满足时，本次改名完成：

1. Workspace 中所有 package、目录、Rust import 和公共类型均使用 `anureo-workflow` 命名。
2. CLI、MCP、daemon、安装脚本和 Web Dashboard 对外只显示 Anureo Workflow。
3. 新运行数据统一写入 `~/.anureo/`。
4. 外部 Loom 集成已切换到新的 package 和类型。
5. `cargo fmt`、`cargo clippy`、`cargo test` 和 release build 全部通过。
6. 旧名称扫描不再发现可执行、可导入或可配置的当前实现引用。

最终产品描述：

> Anureo Workflow 是一个基于 Lua 的 multi-agent workflow orchestration runtime，负责工作流编排、并发调度、checkpoint、resume、progress tracking、backend adapter 和 MCP 集成。
