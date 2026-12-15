# wire 契约规则

- JSON 字段名统一 camelCase；Rust 侧 `serde(rename_all = "camelCase")`。
- 只加不减：新增字段必须有默认值；旧字段、旧枚举值不删不改名。
- `data` 里的 `null` 与"键缺失"等价；写请求里的 `null` 是 JSON Merge Patch 的删键语义。
- 时间戳是 unix 毫秒；ID 是不透明字符串，调用方不得解析。
- 跨端共享的错误码与事件名是契约，定义在本 crate；不要在各客户端复制字面量。
- 跨版本兼容由 `oinkd` 与客户端协商；本 crate 只保证形状。
