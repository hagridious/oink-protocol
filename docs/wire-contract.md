# wire 契约规则

- JSON 字段名统一 camelCase；Rust 侧 `serde(rename_all = "camelCase")`。
- 冻结的 wire 键/枚举值保留既有拼写（字段 `StoreEvent.type`、`Op`/`BatchOp` 的 snake_case tag、枚举值的 lowercase / kebab-case 等不统一改写）；新增按本表约定。
- 只加不减：新增字段必须有默认值；旧字段、旧枚举值不删不改名。已退役的类型/枚举值经数据迁移后移除（如 retired todo/document/line），不算破坏性 wire 变更。
- 兼容验证：`src/wire_compat.rs` 保存旧载荷样本与核心 DTO 的当前形状快照；改字段时同步补样本/快照。发布前在本仓跑
  `cargo test` 与 wasm check，下游同 tag 编译与跨仓验收由 umbrella `verify --tier release` 负责。
- 局部写里 `Option<Option<T>>` 字段：缺字段 = 不改；显式 `null` = 清空（`serde_util::double_option`）。`data` 里的 `null` 与"键缺失"等价。
- `data` 的写语义按端点：`collections.data` 的局部写与 `/api/store/batch` 的 patch 是 JSON Merge Patch（`null` = 删键）；单条 `PATCH /api/items/{id}` / `PATCH /api/placements/{id}` 是整体替换。
- 严格反序列化（`deny_unknown_fields` / 手写键检查）用于本地配置 / 外部规格文件，以及明确拒绝未知键的写请求（plugins / skills / agent settings、model、model test / board agent / session access、approval）；其余 REST 请求默认忽略未知字段，方便新旧客户端并存。
- 时间戳默认是 unix 毫秒；`startedAt`（`/api/version`、`server.json`）是 epoch 秒，`expiresAt` 是 RFC 3339 字符串；业务实体 ID 是不透明字符串，调用方不得解析（`share-board-*` 等预览合成 ID 与 `asset:` / `ext:` 前缀值按各自类型契约）。
- 错误码与事件名定义在本 crate：通用 REST 码住 `types::api_error`，领域码住 `share_error` / `tool_error` / `ops_error` / `chat_error` / `contact_error` / `brand_error` / `discover_error` / `link_error` / `ext_error`；普通 API 信封是 `ApiErrorEnvelope`（`{"error":{"code","message"}}`），扩展端点用 `ExtErrorEnvelope`（多可选 `permissions`），MCP/动作结果另按各自协议。完整错误码目录（含各码说明）= `oink-umbrella/docs/generated/error-codes.md`，由 `types/errors.rs` 生成。
- 跨版本兼容由客户端用 `/api/version` 与 `oinkd` 比对；本 crate 只保证形状。
