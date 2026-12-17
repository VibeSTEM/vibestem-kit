# 分层与依赖

- 基础 crate 承接平台或其他可独立维护的原语，优先使用标准库。产品仓可以依赖 kit，kit 禁止依赖任何具体产品（包括 `caret-*`）。这一约束覆盖普通、构建、开发、可选、目标特定依赖，并按 Cargo 真实包名（含 `package =` 重命名）在过滤外部包之前核对。仓库测试核对路径依赖是否指向工作区成员，审计配置检查外部 Git 和注册表来源。
- `vibestem-agent-core`、`vibestem-platform`、`vibestem-grid-layout` 与 `vibestem-dsl-core` 同属第一层，互不依赖。`vibestem-agent-core`、`vibestem-grid-layout` 仅依赖标准库；`vibestem-platform` 默认零非可选依赖，系统绑定按 feature 与目标平台启用。
- 第二层 `vibestem-agent-providers` 只依赖 `vibestem-agent-core`；`vibestem-dslc` 只依赖 `vibestem-dsl-core`；工程工具 `vibestem-xtask` 只依赖 `vibestem-platform`。工具只进入开发、检查与构建入口，运行时库的依赖图保持在库层。
- 第三层 `xtask` 只依赖 `vibestem-xtask`，负责本仓库的格式化、分层检查、Clippy、测试编排与 Git hooks。
- 独立可用且不依赖具体产品模型的通用能力可以归入 `vibestem-*`，不必等待第二个消费者。应用标识、日志前缀、默认上下文/catalog 与产品路径策略由调用方传入，不写入 kit。
- 公共接口使用标准库和 kit 自有类型。产品路径、资产格式、错误码、UI 对象以及 C/C++ 绑定类型等由对应边界持有。系统调用放在窄作用域适配内，通过安全 Rust 接口提供。
- feature 默认最小，按能力与目标系统声明可选依赖。凡涉及平台特有行为，记录支持的平台、失败语义和测试入口。使用 `cargo metadata` 检查包名和边，使用 `cargo tree -e features` 核对实际启用的能力。
