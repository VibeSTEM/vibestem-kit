# 共享库接入与版本策略

在消费工作区的 `workspace.dependencies` 中通过 HTTPS Git 地址和完整 `rev` 引用所需的 `vibestem-grid-layout`、`vibestem-dsl-core` 和 `vibestem-dslc`。成员使用 `workspace = true`。常规构建无需相邻的工作树。

共享库维护通用算法、接口契约与回归测试。宿主管理领域数据、应用编排与 UI 集成，验证实际调用链。

## 升级验证

1. 更新完整 revision 和锁文件，核对解析来源与版本。
2. 共享 GitHub Actions 由上游 `yuki-kit` 统一维护，见[CI 与质量入口](../standards/ci.md#共享-github-actions)。
3. 验证干净构建、增量构建和受影响调用链。
4. 回退时同步恢复清单、锁文件及对应调用代码，再核对解析结果和测试入口。
