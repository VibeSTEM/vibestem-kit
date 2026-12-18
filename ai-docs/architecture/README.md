# 架构总览

工作区提供三个可独立使用的 Rust 通用包和一个仓库 CLI。跨平台原语、Agent 运行时与通用工程工具由上游 [`yuki-kit`](https://github.com/Yuki-Nagori/yuki-kit) 提供。下图只表示工作区内的依赖，箭头指向被依赖方。

```mermaid
flowchart LR
    G["vibestem-grid-layout"]
    C["vibestem-dslc"] --> D["vibestem-dsl-core"]
    T["xtask"]
```

| Crate | 主要职责 | 工作区依赖 |
| --- | --- | --- |
| `vibestem-grid-layout` | 共享网格几何、行距与对齐计算（保留 Typst 署名与 `NOTICE`） | 无 |
| `vibestem-dsl-core` | `.vs` DSL 解析、校验、格式化、求值与 Qt TS / FSM 代码生成 | 无 |
| `vibestem-dslc` | `.vs` DSL 命令行编译与格式化入口 | `vibestem-dsl-core` |
| [`xtask`](xtask.md) | 本仓库检查策略、命令行与 Git hooks（外部依赖 `yuki-xtask`） | 无 |

## 消费者与依赖方向

产品仓（如 `caret`）依赖共享库，并维护应用编排、领域数据、原生绑定和 UI。`vibestem-*` 禁止反向依赖任何产品 crate（如 `caret-*`）。新增 crate 或依赖边先核对[分层与依赖](../standards/layering.md)。[共享库接入与版本策略](consumer-integration.md)说明依赖锁定、调用点和升级验证。实施与验证见[任务索引](../task-index.md)。
