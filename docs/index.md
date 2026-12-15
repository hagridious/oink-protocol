# oink-protocol 文档

## 是什么

Oink 的 wire 契约与纯函数层。`oinkd`、`oink` CLI、`oink-canvas` 都依赖它，保证同一个字段只有一种拼写。

## 模块

| 模块 | 内容 |
|---|---|
| `types` | 通用 wire：`Collection` / `Item` / `Placement` / `StoreEvent`、`CardKind` / `GroupMemberKind`（冻结格式字段）、`Asset` / `Contact` / `Annotation` / `Search` / `Settings` / 事件等 DTO，以及 `tidy` 的共享参数与列数算术 |
| `types::view` | `oink.view/1` 只读快照的 `View*` / `MemberRecord` wire 记录 |
| `ops` | `Op` / `CardPatch` / `GroupPatch` / `GroupMember` 的 wire DTO，以及 `GRID`、`MAX_OPS`、`COPY_OFFSET`、FNV-1a 指纹 |
| `card_exchange` | `.oink` 内容层白名单：按 `CardKind` 决定搬运哪些 `data` 键（URL 直出判据在画布仓） |
| `theme` / `theme_color` | 主题文件形状、内置种子、颜色数学 |
| `ext` | `oink.ext/1` 的共享模型：abi、action、limits、model、poster（`poster::svg` / 主题 / 字节判别；`poster::model(&Card)` 在画布仓） |
| `mcp` | MCP 协议版本与 `_meta` 键、`Mcp-Name` 源字段规则（`name_source`）、头值 `=?base64?…?=` 编解码 |
| `token` / `state` | 本地访问令牌形状、数据目录契约文件名（`token` / `agent.json` / `server.json`）、平台默认数据目录（`default_data_dir`）与端点端口解析 |
| `mime` / `base64` / `url_encoding` / `text_span` | 跨端唯一实现的小工具 |
| `rich` | Markdown ↔ canonical content 的纯编解码（note 的 `text`/`content` 互转） |
| `bilibili` / `map_embed` / `draw` / `palette` / `color` | 纯识别、几何、色板与 HSV↔RGB 换算 |

**不在本仓**：画布视图模型（`Board` / `Card` / `Group`）与依赖它们的 UI helper
（`diff_ops` 差异、`types::tidy` 的完整放置算法、`card_exchange::plain_url_of`、`ext::poster::model`）住
`oink-canvas`；见 `oink-core/docs/design/view-boundary.md`。

## 消费者

- `oink-core`：服务端 JSON 形状、事件、op 校验、`types::tidy` 的服务端参数（`TidyOptions::server`）。
- `oink-cli`：请求/响应类型、MCP/令牌/数据目录契约。
- `oink-canvas`：wire 类型 + 画布视图模型（本仓只出前者）。

## 版本

当前 `0.1.0`。开发阶段所有实现仓保持 `0.1.0`，不加版本、不推 tag；core / canvas 用本地 path 依赖。
新增字段按 semver minor，破坏性变更走 major，等发布窗口再统一抬版本。
