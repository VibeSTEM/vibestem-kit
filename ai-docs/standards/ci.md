# CI 与质量入口

[CI](../../.github/workflows/ci.yml) 在 PR 与 `main` push 时使用 Ubuntu 24.04，纯 Markdown 或根目录 LICENSE 变更跳过。`pull_request` 并发取消旧运行；`main` push 不取消并发运行，执行 Ubuntu 24.04 全量门禁并在缓存未命中时刷新主干缓存（精确命中自动跳过上传）。PR 的 `scope` 在合并提交上运行 `cargo test-plan --ci --base <base-sha>`，基线无效时失败，并按只读模式复用 `ci-check` 缓存。[每周诊断](../../.github/workflows/weekly.yml)通过 `workflow_call` 启用 `full-quality` 并使用 `--ci --force-full`。

- `scope` 产出 `rust`、`packages`、`packages_l1`、`packages_l2` 与 `miri`。`check` 在 `rust=true` 时执行，先按宿主拉取并提前发布 Cargo 下载缓存，再用 `cargo provision --quality` 准备并缓存 `cargo-deny`，随后执行格式、分层、hooks 和 Linux 依赖审计。Clippy 对计划并集逐包运行。测试先并行验证 L1，再并行验证 L2；同层失败不取消兄弟作业，仅当 L1 成功或确实为空时才运行非空 L2。Linux Miri 按 `miri=true`（涉及 `vibestem-grid-layout` 或共享构建输入）触发，通过 `cargo provision --miri --cache-info` 与共享 `path-cache` Action 缓存隔离 nightly，PR 使用 `--isolated --quick`，`main` push 与每周诊断使用 `--isolated` 全量执行。
- 每周一 UTC 02:33（北京时间 10:33）和默认手动运行时，三平台分别执行上述格式、分层、hooks 和全量包矩阵，覆盖 Ubuntu 24.04、Windows 2025 和 macOS 26。
- 本地先运行 `cargo test-plan` 与 `cargo verify-changed`。完整验证运行 `cargo quality`、`cargo ub-check` 和 `cargo dependency-audit`。

## 共享 GitHub Actions

工具链、依赖缓存、通用路径缓存、编译缓存、宿主包安装和工具缓存的复合 Action（`project-toolchain`、`rust-deps-cache`、`path-cache`、`compiler-cache`、`linux-apt-install`、`cargo-tool-cache`）统一由上游 [`yuki-kit`](https://github.com/Yuki-Nagori/yuki-kit) 维护。本仓库及下游消费者均通过 `Yuki-Nagori/yuki-kit/.github/actions/<name>@<完整提交 SHA>` 固定版本，并与 `crates/xtask/Cargo.toml` 锁定的 `yuki-xtask` 提交保持一致。
