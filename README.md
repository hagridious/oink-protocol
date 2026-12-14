# oink-protocol

Oink 的 wire 契约与纯函数层。

- **不依赖 I/O**：没有数据库、HTTP 框架、Leptos/Tauri；wasm 与 native 都必须能编译。
- 放的是客户端与服务端必须逐字一致的东西：DTO、常量、错误码、事件名，以及两侧都要用的纯几何/文本/颜色函数；`rich` 是 Markdown ↔ canonical content 的纯编解码。
- **不是服务端**；服务端（`oinkd`）与产品后端在 `oink-core`（ADR-0018），CLI 在 `oink-cli`，UI 在 `oink-canvas`。

## 命令

```bash
cargo test
cargo check --target wasm32-unknown-unknown
```

## 版本

Semver；wire 兼容性由 `oinkd` 与客户端各自协商。开发阶段固定 `0.1.0`，不推 tag。
