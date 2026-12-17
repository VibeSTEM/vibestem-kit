# 002：将 DSL 扩展名约定统一切换为 `.vs`

状态：done

## 目标

将 `vibestem-dsl-core` 与 `vibestem-dslc` 的 DSL 文件扩展名约定、CLI 用法、测试基线（`artifacts.vs`、`artifacts.formatted.vs`、`caret-cn.vs`）、快照逻辑 `source_id`、Criterion benchmark 与文档统一切换为 `.vs`；不改变 DSL 语法、格式版本或诊断码。

## 验收与验证

- [x] `cargo quality` 全部通过。
- [x] `cargo bench --no-run --locked -p vibestem-dsl-core` 通过。
- [x] 仓库活动代码与文档（历史任务记录除外）中无残留 `.pa` 扩展名引用。
