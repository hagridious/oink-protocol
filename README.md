# oink-protocol

Oink 的 wire 契约与纯函数层。

- **不依赖 I/O**：没有数据库、HTTP 框架、Leptos/Tauri；wasm 与 native 都必须能编译。
- 放的是客户端与服务端必须逐字一致或共同依赖的纯逻辑：DTO、常量、错误码、事件名，以及几何/文本/颜色/表格/主题/富文本/扩展模型等；`rich` 是 Markdown ↔ canonical content 的纯编解码。
- MCP 协议版本/`_meta` 键与 `Mcp-Name` 源字段规则、令牌形状、数据目录契约（`token` / `state`）也以这里为准；模块表见 [`docs/index.md`](docs/index.md)。
- **不是服务端**；服务端（`oinkd`）与产品后端在 `oink-core`（[ADR-0018](https://github.com/hagridious/oink-umbrella/blob/main/docs/decisions/0018-core-as-product-backend.md)），CLI 在 `oink-cli`，UI 在 `oink-canvas`。

## 命令

```bash
cargo test
cargo check --target wasm32-unknown-unknown
bash ../oink-umbrella/scripts/check-clippy.sh --native
```

## 版本

Semver；客户端用 `/api/version` 与 `oinkd` 比对版本。开发阶段固定 `0.1.0`，不推 tag。
