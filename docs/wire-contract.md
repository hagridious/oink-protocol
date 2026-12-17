# wire 契约规则

- JSON 字段名统一 camelCase；Rust 侧 `serde(rename_all = "camelCase")`。
- 冻结的 wire 键/枚举值保留既有拼写（字段 `StoreEvent.type`、`Op`/`BatchOp` 的 snake_case tag、枚举值的 lowercase / kebab-case 等不统一改写）；新增按本表约定。
- 只加不减：新增字段必须有默认值；旧字段、旧枚举值不删不改名。
- 局部写里 `Option<Option<T>>` 字段：缺字段 = 不改；显式 `null` = 清空（`serde(deserialize_with = "double_option")`）。`data` 里的 `null` 与"键缺失"等价；`data` 写请求的 `null` 是 JSON Merge Patch 的删键语义。
- 严格反序列化（`deny_unknown_fields`）只用于本地配置 / 外部规格文件；REST 请求默认忽略未知字段，方便新旧客户端并存。
- 时间戳是 unix 毫秒；ID 是不透明字符串，调用方不得解析。
- 错误码与事件名定义在本 crate：通用 REST 码住 `types::api_error`，领域码住 `share_error` / `tool_error` / `ops_error` / `chat_error` / `ext_error`；统一信封是 `ApiErrorEnvelope`（`{"error":{"code","message"}}`）。
- 跨版本兼容由客户端用 `/api/version` 与 `oinkd` 比对；本 crate 只保证形状。
