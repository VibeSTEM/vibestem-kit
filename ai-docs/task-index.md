# 任务索引

实施前按[模板](task/_template.md)创建任务文件并登记状态。

| 编号 | 状态 | 任务 | 说明 |
| --- | --- | --- | --- |
| 001 | done | [初始化 vibestem-kit 工作区与通用库](task/001-initialize-vibestem-kit.md) | 建立工作区、平台/Agent/工具库，并迁入网格几何与 `.pa` DSL crate |
| 002 | done | [将 DSL 扩展名约定统一切换为 `.vs`](task/002-dsl-vs-extension.md) | 统一切换 `vibestem-dsl-core` / `vibestem-dslc` 扩展名、基线、benchmark 与文档 |
| 003 | done | [幂等目录/编译数据库发布与受控并行度原语](task/003-idempotent-publish-and-parallel-jobs.md) | `directory` / `compile_database` 幂等发布防抖与 `command::parallel_jobs` |
| 004 | done | [清理已迁入 yuki-kit 的 crate 并优化剩余 crate 性能](task/004-migrate-yuki-kit-and-perf.md) | 移除已迁入 `yuki-kit` 的四个 crate，`xtask` 复用 `yuki-xtask`，优化剩余三个 crate 性能 |
| 005 | done | [同步 yuki-kit 共享 CI Action 并恢复 main 缓存刷新](task/005-ci-cache-and-yuki-kit-sync.md) | 升级 `yuki-xtask` 与共享 Actions 至 `68cf986`，启用轻量 `push: main` 缓存刷新与 `scope`/`miri` 共享缓存 |
