# vibestem-kit

面向 VibeSTEM 产品的 Rust 通用领域库工作区，采用 Apache-2.0。跨平台原语、Agent 运行时与通用工程工具已迁入 [`yuki-kit`](https://github.com/Yuki-Nagori/yuki-kit)。

| Crate | 职责 |
| --- | --- |
| [`vibestem-grid-layout`](crates/vibestem-grid-layout/Cargo.toml) | 通用网格几何、行距与对齐计算 |
| [`vibestem-dsl-core`](crates/vibestem-dsl-core/Cargo.toml) | `.vs` DSL 解析、校验、格式化、求值及 Qt TS / FSM 生成 |
| [`vibestem-dslc`](crates/vibestem-dslc/Cargo.toml) | `.vs` DSL 命令行校验、格式化与 TS 导出工具 |
| [`xtask`](ai-docs/architecture/xtask.md) | 本仓库质量检查和 Git hooks 入口（复用 `yuki-xtask`） |

```sh
cargo hooks install
cargo test-plan
cargo verify-changed
cargo quality
```

`cargo verify-changed` 检查本地变更涉及的 Rust 包和消费者。`cargo quality` 执行工作区格式、分层、Clippy、测试及 hooks 编译检查。默认工作区验证用锁定的 Rust 工具链和 Cargo 依赖。

[协作指南](AGENTS.md) · [架构](ai-docs/architecture/README.md) · [任务进度](ai-docs/task-index.md) · [第三方声明](NOTICE)

## 致谢

- `vibestem-grid-layout` 的共享网格几何算法移植并改写自 [Typst](https://github.com/typst/typst)（Apache-2.0），详见 [NOTICE](NOTICE)。
