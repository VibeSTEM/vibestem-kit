# 架构总览

工作区提供七个可独立使用的 Rust 通用包和一个仓库 CLI。下图只表示工作区内的依赖，箭头指向被依赖方。

```mermaid
flowchart LR
    R["vibestem-agent-providers"] --> A["vibestem-agent-core"]
    G["vibestem-grid-layout"]
    C["vibestem-dslc"] --> D["vibestem-dsl-core"]
    T["xtask"] --> X["vibestem-xtask"] --> P["vibestem-platform"]
```

| Crate | 主要职责 | 工作区依赖 |
| --- | --- | --- |
| [`vibestem-agent-core`](vibestem-agent-core.md) | 离线对话、工具串行调度与预算 | 无 |
| [`vibestem-agent-providers`](agent-providers.md) | OpenAI 与 DeepSeek 协议编解码 | `vibestem-agent-core` |
| [`vibestem-platform`](vibestem-platform.md) | 宿主、文件、进程、执行器、计算配额、崩溃记录与 SDK 发现 | 无 |
| `vibestem-grid-layout` | 共享网格几何、行距与对齐计算（保留 Typst 署名与 `NOTICE`） | 无 |
| `vibestem-dsl-core` | `.vs` DSL 解析、校验、格式化、求值与 Qt TS / FSM 代码生成 | 无 |
| `vibestem-dslc` | `.vs` DSL 命令行编译与格式化入口 | `vibestem-dsl-core` |
| [`vibestem-xtask`](vibestem-xtask.md) | Cargo 元数据、依赖分层、选测、诊断和工具供给 | `vibestem-platform` |
| [`xtask`](xtask.md) | 本仓库检查策略、命令行与 Git hooks | `vibestem-xtask` |

## 消费者与依赖方向

产品仓（如 `caret`）依赖共享库，并维护应用编排、领域数据、原生绑定和 UI。`vibestem-*` 禁止反向依赖任何产品 crate（如 `caret-*`）。新增 crate 或依赖边先核对[分层与依赖](../standards/layering.md)。[共享库接入与版本策略](consumer-integration.md)说明依赖锁定、调用点和升级验证。实施与验证见[任务索引](../task-index.md)。
