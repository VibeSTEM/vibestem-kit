# 005 · 同步 yuki-kit 共享 CI Action 并恢复 main 缓存刷新

- 状态：done
- 依赖：[004](004-migrate-yuki-kit-and-perf.md)
- 创建 / 更新：2026-12-23 / 2026-12-23

## 目标与范围

同步上游 `Yuki-Nagori/yuki-kit` 合并提交 `68cf9869e3d59fe74c8d3a3da5dca7ac5ece9ed1`（任务 015：新增 `path-cache`/`compiler-cache`/`linux-apt-install`、升级 `rust-deps-cache` 至 `rust-deps-v2` 与 `yuki-xtask` 增量能力），并优化本仓 [CI](../../.github/workflows/ci.yml)：

1. `crates/xtask/Cargo.toml` 与 `Cargo.lock`：将 `yuki-xtask` 锁定提交更新至 `68cf9869e3d59fe74c8d3a3da5dca7ac5ece9ed1`。
2. `.github/workflows/ci.yml`：
   - 全部 `Yuki-Nagori/yuki-kit/.github/actions/*` 固定提交同步为 `68cf9869e3d59fe74c8d3a3da5dca7ac5ece9ed1`；
   - 恢复 `push: branches: [main]`（沿用 `paths-ignore: ["**/*.md", "LICENSE"]`），在 Ubuntu 24.04 运行完整门禁并在未命中时刷新主干缓存（精确命中自动跳过上传）；
   - `scope` 作业按只读模式恢复 `ci-check` 编译缓存，避免每次重复编译 `xtask` 依赖；
   - `miri` 作业将内联 `actions/cache/restore` / `save` 替换为共享 `path-cache` Action。
3. 同步更新 [CI 与质量入口](../standards/ci.md) 与[任务索引](../task-index.md)。

非目标：不改动 `vibestem-grid-layout`、`vibestem-dsl-core`、`vibestem-dslc` 业务源码或公共 API。

## 实施与验收

- [x] `crates/xtask/Cargo.toml` 与 `ci.yml` 所有 `yuki-kit` 引用一致指向 `68cf9869e3d59fe74c8d3a3da5dca7ac5ece9ed1`。
- [x] `push: main` 仅运行 Ubuntu 24.04 完整门禁并在未命中时刷新主干缓存（`cancel-in-progress: false`），`pull_request` 仍按需取消旧运行。
- [x] `scope` 只读复用 `ci-check`，`miri` 改用共享 `path-cache` Action。
- [x] `cargo fmt --check`、`cargo quality`、`cargo ub-check --quick`、`cargo dependency-audit` 与 YAML/`/bin/bash -n` 校验全部通过。
- [x] 完成独立只读评审并记录结果，同步索引。

## 验证与评审

| 日期 | 环境与命令 | 结果 |
| --- | --- | --- |
| 2026-12-23 | macOS arm64（Rust 1.100.1）：`cargo fmt --check && cargo quality && cargo ub-check --quick` | 通过（`vibestem-dsl-core` 31 + 集成、`vibestem-dslc` 14 + 4、`vibestem-grid-layout` 15、`xtask` 6 + cli、Miri `vibestem-grid-layout` 15/15） |
| 2026-12-23 | macOS arm64：`cargo dependency-audit` | 通过（advisories/bans/licenses/sources 全部 ok；仅既有未匹配许可证白名单提示） |
| 2026-12-23 | macOS arm64：YAML 与 `/bin/bash -n` 校验（全部 3 个 `.github/**/*.yml`） | 通过（无残留旧 SHA） |

- **独立只读评审**：子代理角色 `Vibestem-Kit Independent Reviewer`（模型与推理强度沿用宿主配置 / 未知），检查 `.github/workflows/ci.yml`、`crates/xtask/Cargo.toml`、`Cargo.lock` 与 `ai-docs/`。结果：**0 阻塞 / 0 中风险**，指出 3 项文档措辞建议（`ci.md` 漏提 `main` push 运行全量 `--isolated` Miri、`push: main` 范围措辞易误读为仅上传缓存、`ci.md` 将 `crates/xtask/Cargo.toml` 写作 `Cargo.toml`）。**裁定**：已全部采纳修正（仅改动注释/文档，未变更执行逻辑；YAML 语法校验与 `git diff --check` 确认通过）。
- **未覆盖限制**：远端 Ubuntu/Windows/macOS 实际 runner 执行与 `push: main` 缓存发布由 PR CI 及合并后主干运行覆盖。
