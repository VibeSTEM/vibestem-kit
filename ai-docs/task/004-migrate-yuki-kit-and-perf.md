# 004 · 清理已迁入 yuki-kit 的 crate 并优化剩余 crate 性能

- 状态：done
- 依赖：`yuki-kit` 提交 `e286e61151b27d71b84fc888aee8e7a72a40de90`
- 创建 / 更新：2026-12-18 / 2026-12-18

## 目标与范围

`vibestem-agent-core`、`vibestem-agent-providers`、`vibestem-platform` 与 `vibestem-xtask` 已迁移至独立仓库 [`yuki-kit`](https://github.com/Yuki-Nagori/yuki-kit)（对应 `yuki-agent-core`、`yuki-agent-providers`、`yuki-platform`、`yuki-xtask`）。本任务完成 `vibestem-kit` 的同步收口与剩余 crate 性能优化：

1. 移除已迁移的四个 crate 目录与对应架构文档，更新工作区 `Cargo.toml`、`deny.toml`、`AGENTS.md`、`README.md`、`ai-docs/architecture/`、`ai-docs/standards/` 与 `.github/workflows/` / `.github/actions/cargo-tool-cache/action.yml`。
2. 将 `crates/xtask` 切换为直接复用 `yuki-xtask`（锁定 `https://github.com/Yuki-Nagori/yuki-kit` 提交 `e286e61151b27d71b84fc888aee8e7a72a40de90`），同步分层策略、Miri 范围、CI 选测策略与 CLI 回归测试。
3. 在保持所有公共 API 契约、诊断格式和确定性输出完全不变的前提下，对剩余三个 crate（`vibestem-grid-layout`、`vibestem-dsl-core`、`vibestem-dslc`）进行性能优化，并补齐基准前后对比记录。

## 实施与验收

- [x] 移除 `crates/vibestem-agent-core`、`crates/vibestem-agent-providers`、`crates/vibestem-platform`、`crates/vibestem-xtask` 及对应架构文档。
- [x] `crates/xtask` 接入 `yuki-xtask`，补齐 `cargo provision [--cache-info] [--quality] [--coverage] [--miri]`，更新 `LAYERING_POLICY`、`CI_POLICY`、`MIRI_SPEC`、`.github/workflows/ci.yml`（接入 `scope.rust` 跳过、`cargo fetch --locked --target` 提前发布下载缓存、`cargo provision --quality`/`--miri` 独立工具与隔离 Miri 缓存、按需 PR `--isolated --quick` Miri）、`.github/workflows/weekly.yml`、`deny.toml` 与 `crates/xtask/tests/cli.rs`。
- [x] 移除本仓重复的 `.github/actions/` 目录，`.github/workflows/ci.yml` 统一切换为引用 `Yuki-Nagori/yuki-kit/.github/actions/{project-toolchain,rust-deps-cache,cargo-tool-cache}@e286e61151b27d71b84fc888aee8e7a72a40de90`，并同步 `ai-docs/standards/ci.md` 与 `ai-docs/architecture/consumer-integration.md`。
- [x] 优化 `vibestem-grid-layout`：引入 `RuleSet`（小网格栈上位掩码零分配，大网格位数组）消除 O(N*M) 线性扫描、移除无行距策略时的 `row_frames` 分配、按需跳过无精确列宽时的单元格溢出扫描、预分配容器并内联有限性检查；保持零依赖并提供零依赖基准示例 `examples/grid_layout_bench.rs`。
- [x] 优化 `vibestem-dsl-core`：`SourcePositions` 惰性构建（无诊断路径零扫描零分配）、`find_text` 零拷贝借用、消除 Pest `Pair` 二次遍历与克隆、`decode_scalar`/`decode_literal` 无转义快路径、单缓冲区流式格式化 `format_document`/`fsm::format_document`、`validation`/`ts` 零分配占位符对比与去重、`evaluation` 借用 `Token<'a>`/`Expr<'a>` 与单次依赖收集、`fsm` 反向邻接表与零克隆可达性检查、`fsm/generate` 哈希去重与预分配。
- [x] 优化 `vibestem-dslc`：`read_source` 按文件元信息预分配读取缓冲区（受 `MAX_SOURCE_BYTES + 1` 上限保护）。
- [x] 完成 Criterion 前后基准对照与全量质量检查、Miri、依赖审计及独立评审。

## 性能基准对照（macOS aarch64, Rust 1.100.1, Criterion 0.8.2）

| 基准项 | 优化前中位数 | 优化后中位数 | 变化 |
| --- | --- | --- | --- |
| `dsl/parse_artifacts_fixture` | 16.438 µs | 14.884 µs | -9.8% (p < 0.05) |
| `dsl/format_source_artifacts_fixture` | 18.429 µs | 14.818 µs | -19.6% (p < 0.05) |
| `dsl/format_parsed_artifacts_document` | 1.3975 µs | 272.42 ns | -80.3% (5.1x, p < 0.05) |
| `grid/layout_4x4_rules` | 280.60 ns | 186.70 ns | -33.3% (p < 0.05) |
| `grid/layout_30x8_expand_to_fit` | 2.6454 µs | 1.3594 µs | -48.3% (1.9x, p < 0.05) |
| `grid/layout_200x12_rules` | 25.107 µs | 8.2017 µs | -67.5% (3.1x, p < 0.05) |

零依赖示例复核（`cargo run --locked --release -p vibestem-grid-layout --example grid_layout_bench`）：
- `grid/layout_4x4_rules`: 222.9 ns/iter (500,000 iterations)
- `grid/layout_30x8_expand_to_fit`: 1293.5 ns/iter (100,000 iterations)
- `grid/layout_200x12_rules`: 7908.6 ns/iter (20,000 iterations)

## 验证与评审

| 日期 | 环境与命令 | 结果 |
| --- | --- | --- |
| 2026-12-18 | macOS aarch64, Rust 1.100.1, `cargo quality` | 通过（format、layering、clippy、全量单元/集成/CLI 测试与 hooks 构建） |
| 2026-12-18 | macOS aarch64, nightly-2026-11-19, `cargo ub-check --quick` | 通过（`vibestem-grid-layout` 15/15 Miri 测试通过） |
| 2026-12-18 | macOS aarch64, cargo-deny 0.22.3, `cargo dependency-audit` | 通过（advisories ok, bans ok, licenses ok, sources ok） |

### 独立评审记录

- **分领域只读检查**（`Domain Code Reviewer`，模型：宿主同款 / 推理强度：未知）：覆盖全部行为/状态优化与分层/依赖/CI/文档清理。
  - 发现 1（Blocker）：`.github/actions/cargo-tool-cache/action.yml` 缺省分支仍读取已删除的 `crates/vibestem-xtask/src/tools.rs`，会导致 Linux CI `check` 失败。**裁定与修复**：已将 `.github/workflows/ci.yml` 的 `cargo-tool-cache` 切换至 `Yuki-Nagori/yuki-kit/.github/actions/cargo-tool-cache@e286e61151b27d71b84fc888aee8e7a72a40de90`，移除本仓 `action.yml` 中的旧路径回退并同步 `ai-docs/standards/ci.md`。
  - 发现 2（Info）：`fsm::validate_event_and_guard_names` 改为保留首个冲突源名而非覆盖，不重复对首个名称二次报冲突；保留新语义。
  - 发现 3（Info）：`ts::emit_ts` 复用 `qualified_id(message)` 并消除无冲突路径上的多余 `id.clone()`；已修复。
- **最终独立评审**（`Final Independent Reviewer`，模型：宿主同款 / 推理强度：未知）：复核修复后的完整 diff。
  - 新增发现 1（Medium，同范围漏检）：`crates/vibestem-grid-layout/src/lib.rs` 中私有 `enum RuleSet` 插入到了 `pub fn layout_grid` 的 rustdoc 与函数定义之间；已将 `RuleSet` 移到 `layout_grid` 文档注释之前，恢复公开文档归属。
  - 新增发现 2（Low，修复后引入）：`.github/actions/cargo-tool-cache/action.yml` 移除默认回退后 `layout == host` 分支不可达；已清理。
  - 复验：已重跑 `cargo quality` 通过（仅文档归属与死代码清理，未改变任何运行时行为与契约）。
