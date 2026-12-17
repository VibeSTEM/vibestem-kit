# 001：初始化 vibestem-kit 工作区与通用库

状态：done

## 目标

建立独立的 `VibeSTEM/vibestem-kit` Rust 工作区（Rust 1.100 / Edition 2024），作为 Caret 等 VibeSTEM 产品的上游通用库仓库：

1. 提供 `vibestem-agent-core`、`vibestem-agent-providers`、`vibestem-platform`（含可选 `credentials`、`crash-reporting`、`sdk-discovery`、`file-publication` feature，默认零依赖）、`vibestem-xtask`、`xtask` 与配套工程规范、CI 与 Git hooks（不引入 CAE）。
2. 在分层检查中按真实 Cargo 包名（含别名、dev/build/optional/target-specific）禁止任何 `vibestem-*` 反向依赖 `caret-*`，并附负例单测。
3. 迁入 `vibestem-grid-layout`（保留 Typst 署名与 `NOTICE`）、`vibestem-dsl-core`（参数化默认上下文、catalog 与 FSM 生成器标识，迁入基线 fixture 与 benchmark）与 `vibestem-dslc`。

## 验收与验证结果

- [x] `cargo format --check`、`cargo lint --check`、`cargo test --workspace --locked`、`cargo test -p vibestem-platform --all-features --locked` 通过（`cargo quality` 全部通过）。
- [x] `cargo bench --no-run --locked -p vibestem-dsl-core` 通过。
- [x] `cargo quality` 全部通过（覆盖 8 个 workspace 成员及全部可选 feature 组合与 hooks 编译检查）。
- [x] 负例测试 `vibestem_libraries_reject_renamed_external_product_dev_and_target_dependencies` 验证 `vibestem-*` 声明改名后的外部 `caret-*` dev/target 依赖会被分层检查拒绝。
