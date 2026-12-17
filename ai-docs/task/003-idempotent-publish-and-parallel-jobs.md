# 003：幂等目录/编译数据库发布与受控并行度原语

状态：done

## 目标

将构建缓存防抖与受控并发原语沉淀到 `vibestem-xtask`：

1. `directory::replace_directory_with_files` 在持锁并恢复未完成事务后，若目标目录的文件集合与字节内容完全一致则短路返回，避免刷新 mtime 触发下游 Ninja/构建工具级联重编。
2. `compile_database::write` 在序列化结果与目标文件字节一致时跳过写盘与重命名，保留原时间戳。
3. 新增 `command::parallel_jobs(env_var, cap)`，为 CTest 等外部并行调度提供统一的受控并发数解析。

## 验收与验证

- [x] `cargo quality` 全部通过。
