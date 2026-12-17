# CI 与质量入口

[CI](../../.github/workflows/ci.yml) 在 PR 时使用 Ubuntu 24.04，纯 Markdown 或根目录 LICENSE 变更跳过；`main` 强制通过 PR 合并，不再重复触发 `push` CI。PR 的 scope 在合并提交上运行 `cargo test-plan --ci --base <base-sha>`，基线无效时失败。[每周诊断](../../.github/workflows/weekly.yml)通过 `workflow_call` 启用 `full-quality` 并使用 `--ci --force-full`。

- 仅在 `full-quality`（每周诊断）且选中 `vibestem-platform` 时，`credentials` 在 Ubuntu、Windows 和 macOS 运行凭据单测及临时条目读写清理（日常 PR CI 不触发）。Linux 使用独立 D-Bus 会话与 GNOME Keyring。
- check 执行格式、分层、hooks 和 Linux 依赖审计。Clippy 对计划并集逐包运行。测试先并行验证 L1，再并行验证 L2。同层失败不取消兄弟作业。仅当 L1 成功或确实为空时才运行非空 L2。Linux Miri 仅在 `full-quality`（每周诊断）执行，不在日常 PR CI 中触发。
- 每周一 UTC 02:33（北京时间 10:33）和默认手动运行时，三平台分别执行上述格式、分层、hooks 和全量包矩阵，覆盖 Ubuntu 24.04、Windows 2025 和 macOS 26。手动选择 `native-assets` 时仅验证 LLVM 和 Qt 制品。
- 本地先运行 `cargo test-plan` 与 `cargo verify-changed`。完整验证运行 `cargo quality`、`cargo ub-check` 和 `cargo dependency-audit`。交叉编译只作为编译证据。

## 跨仓复用

消费者先检出自己的工作区，用 `VibeSTEM/vibestem-kit/.github/actions/<name>@<完整提交 SHA>` 固定版本。缓存属于调用仓库。只允许 main 的 push、schedule、workflow_dispatch 成功作业保存，精确命中时跳过上传。

| Action | 契约 |
| --- | --- |
| [project-toolchain](../../.github/actions/project-toolchain/action.yml) | 恢复 Cargo 下载并安装调用仓锁定的最小工具链。components 可传逗号列表或 all。compiler-cache 默认关闭。独立管理下载时传 restore-downloads=false。 |
| [rust-deps-cache](../../.github/actions/rust-deps-cache/action.yml) | 按 profile 恢复第三方编译结果。保存用 mode=save 并回传 cache-hit，先清理工作区包。每个宿主只由 check 保存下载，传 save-downloads=true 和工具链步骤的 download-cache-hit 作为 downloads-hit。ci-lint 和 ci-test 仅由全量矩阵的 vibestem-xtask 实例保存。 |
| [cargo-tool-cache](../../.github/actions/cargo-tool-cache/action.yml) | 按 tool 独立缓存安装成品。使用 kit 托管版本，或由消费者同时指定 lock-file 和 version-constant。保存时传 mode=save 和恢复步骤的 cache-hit。 |
