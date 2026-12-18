# 仓库 CLI · xtask

[`xtask`](../../crates/xtask/src/main.rs) 将本仓库的检查策略交给上游 `yuki-xtask` 执行。[Cargo 别名](../../.cargo/config.toml) 通过锁定的工作区依赖启动 CLI。产品仓可独立选择检查范围、工具和命令名。

## 调度与失败处理

| 入口 | 本仓库的选择 |
| --- | --- |
| `cargo test-plan` | 显示工作树或 `--base <ref>` 对应的包、消费者和 hooks 范围。 |
| `cargo test-plan --ci` | 从标准输入读取逐行路径，或用 `--base <ref>` 读取 Git 差异。可用 `--force-full` 强制全量。标准输出可直接追加到 GITHUB_OUTPUT。 |
| `cargo lint clippy --package <pkg> --check`、`cargo test-rust <包名...>` | 按包执行锁定检查。测试前检查 benches，`test-rust --workspace` 选择全部。 |
| `cargo verify-changed` | 文档变更跳过 Rust 检查。代码变更按计划检查格式、分层、Clippy、测试和相关 hooks。 |
| [`cargo ci-test`](../../crates/xtask/src/ci_test.rs) | 默认全量测试。指定 `--base <ref>` 按包及其消费者选测，空计划或无法分类时全量执行。[CI 策略](../standards/ci.md) |
| `cargo quality` | 检查完整工作区的格式、分层、Clippy、测试并构建 hooks。 |
| `cargo provision [--cache-info] [--quality] [--coverage] [--miri]` | 按需准备审计、覆盖率或隔离 Miri 工具；`--cache-info` 输出独立缓存键与路径供 CI 复原/保存。 |
| `cargo ub-check [--quick] [--isolated]` | 使用固定 nightly 运行 Miri，覆盖 `vibestem-grid-layout`。[测试范围](../standards/testing.md#ci-与动态检查) |
| `cargo coverage`、`cargo dependency-audit` | 分别选择覆盖率报告基线和本仓库的 [deny.toml](../../deny.toml)。 |

CLI 的 `LAYERING_POLICY` 登记[工作区成员](README.md)及允许的依赖边。新增成员时同步[分层规范](../standards/layering.md)与 CLI。命令参数错误和检查失败都以非零状态退出，顺序执行的检查在失败处停止。

## Git hooks

[kit-git-hook](../../.githooks/hooks.rs) 是同包的独立二进制，按安装后的文件名选择行为。`pre-commit` 阻止直接在 main 提交，`pre-push` 检查格式。`cargo hooks check` 验证构建，`cargo hooks install` 安装到 Git 公共目录。
