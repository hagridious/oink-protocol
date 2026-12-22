# oink-protocol 文档

## 是什么

Oink 的 wire 契约与纯函数层。`oinkd`、`oink` CLI、`oink-canvas` 都依赖它，保证同一个字段只有一种拼写。
跨端 wire 形状以本仓为唯一来源；只单端使用的内部 DTO 留 owner 仓并在契约里写明。
**扩展归属**：`oink.ext/1` 规范/权限/runtime owner 是 `oink-extensions`；本仓只放共享纯模型（`ext::*`）、扩展卡 `data` 信封的纯形状校验（`types::kinds`）与 `/api/extensions` API 投影（`types::extensions`），不承载 manifest/schema 策略校验、签名、安装或 UI 运行时。
**不抄其他仓的资产快照**：CSS、布局/主题配置、整份 fixtures 不复制进本仓；跨仓一致性由 owner 仓的测试/闸门读本仓纯函数校验，本仓 `tests/fixtures/` 只放自有最小测试输入。

## 内容分层

| 层 | 内容 | 权威/边界 |
|---|---|---|
| Wire | DTO、常量、错误码、事件名、HTTP 头名、端点/版本形状 | 本仓定义，消费方 import；规则见 [`wire-contract.md`](wire-contract.md) |
| 共享纯逻辑 | `ops`/tidy 参数、`rich`、`theme`/`color`/`draw`/`palette`、`table`、`card_data`、`ext` 纯模型、`mime` 等 | 本仓实现；只做纯计算，不碰 I/O/策略/组件渲染 |
| 外部规范镜像 | `ext::model`（`oink-extensions`）、`types::view`（`oink-share`）、`theme` 种子/`palette`/`draw::color_hex`（canvas `tailwind.css`） | 规范 owner 在对应仓；本仓只镜像，改字段/取值须回 owner 仓确认并同步其测试/闸门 |

跨仓对账：`../oink-umbrella/scripts/check-protocol-mirrors.mjs`（ext 模型字段/required、ext 限制默认值、ext_error 码、扩展卡信封常量、table 限制、view 信封与记录字段、theme Light 默认）与 `../oink-canvas/ui/src/style_tests.rs`（color/palette）；改 owner 或镜像后跑对应闸门。

共享纯逻辑的准入：跨端 wire 形状、跨端不变量/常量，或编码跨端数据语义/已被多个仓库消费的纯算法；单端 UI 组件/交互/布局 helper 留 owner 仓。`state::default_data_dir` 读进程环境变量属于数据目录契约的例外，不碰文件系统。

## 模块

| 模块 | 内容 |
|---|---|
| `types` | 门面：再导出下列子模块，旧路径 `types::X` 保持可用 |
| `types::kinds` / `types::canvas` | `CardKind` / 扩展 kind 形状与扩展卡 `data` 信封；`CanvasGrid` / 子画板图标与宽度常量 |
| `types::errors` / `types::refs` | `ApiErrorEnvelope` 与通用 / 分享 / 工具 / ops / chat 及联系人 / 品牌 / 发现 / 链接域错误码（扩展码见 `types::ext_error`）；跨端 id / 封面前缀与构造器 |
| `types::server` / `types::upload` | `DEFAULT_PORT` / `VersionInfo` / `MCP_PATH` / `MCP_SUB_PATH`；文件类型白名单、`upload_kind`、`UploadKind`、`upload_accept_attr` |
| `types::assets` / `types::search` | `Asset` / `Brand*` / `RecentBrands`；`Search*` 命中形状与 `SEARCH_QUERY_MAX` / `truncate_query` |
| `types::profile` / `types::events` | `Profile` / `LastBoardBody`；事件名 `EVENT_*` / `ORIGIN_*` 与事件 DTO |
| `types::agent` / `types::llm` | `AgentSettings` / `McpClientConfig` / `TokenInfo` 与单次调用上限；`LlmProtocol` / `LlmConfig` / `LlmSearchMode` / `TestConfigBody` / `LlmConfigView` / `LlmConfigUpdate` / `LlmProbeOutcome` |
| `types::store` | 通用 store：`Collection` / `Item` / `Placement` / `StoreEvent` / `Tag` / `Relation`、Create/Update DTO 与 `StoreSummary` / `StoreSnapshot` / `StoreTrash` / `ItemRestoreResponse` / `CollectionPatchResponse` |
| `types::batch` | `StoreBatch` / `BatchOp` / `ItemPatch` / `PlacementPatch` / `CollectionPatch` |
| `types::view` | `oink.view/1` 只读快照的 `View*` / `MemberRecord` wire 记录（格式规范 owner 是 `oink-share`） |
| `types::card_data` / `types::rich` | 各 kind 的 `data` 键白名单与 `ensure_object`；note canonical 内容信封（与顶层 `rich` 编解码区分） |
| `types::tidy` | 自动整理的共享参数与列数算术（完整算法在画布仓） |
| `types::due` / `types::table` | 日期 / 日历纯逻辑；Table 卡数据层（版本、归一化、行列、显示/编辑/几何规则、TSV） |
| `types::chat` | Agent 会话、`ChatEvent`、`Session*`、`BoardAgent*` |
| `types::plugins` / `types::skills` | 插件能力视图与开关写入（v1 只写 `enabled`）/ Skills 视图与更新体 |
| `types::extensions` | `/api/extensions` 的 catalog / installed / install / rollback / uninstall / fetch / settings / error wire 投影 |
| `types::ext_error` | `/api/extensions/*` 错误码常量（`oink-extensions/docs/runtime.md §8.1` 的 Rust 镜像；客户端 `kit.errorText` 标准码不在其中） |
| `types::share` | 分享/导入标量信封：`SharePreview` / `ImportPreview` / `ImportReport` / `ImportSkipped` 等（`cards`/`boards`/`groups` 泛型视图记录）；分享链接请求/响应 |
| `types::groups` / `types::annotation` / `types::contact` | 组内成员类型、批注、联系人 DTO |
| `types::link` | `POST /api/link/inspect` 与 `/api/fetch-meta` 的 `LinkInspect` / `LinkMedia` / `PageMeta` |
| `ops` | `Op` / `CardPatch` / `GroupPatch` / `GroupMember` 的 wire DTO，以及 `GRID`、`MAX_OPS`、`COPY_OFFSET`、FNV-1a 指纹 |
| `card_exchange` | `.oink` 内容层白名单：按 `CardKind` 决定搬运哪些 `data` 键（扩展卡搬 `format`/`payload`/`meta`/`search`；URL 直出判据在画布仓） |
| `theme` / `theme_color` | 主题文件形状、`ThemeMeta`、内置种子、颜色数学 |
| `ext` | `oink.ext/1` 的共享模型：action、limits、model、poster（`poster::svg` / 主题 / 字节判别；`poster::model(&Card)`、ABI 辅助、动作队列 `CardQueue`、poster 缓存 LRU 在画布仓） |
| `mcp` | MCP 协议版本与 `_meta` 键、`Mcp-Name` 源字段规则（`name_source`）、头值 `=?base64?…?=` 编解码 |
| `headers` | 跨端 HTTP 头名：MCP 三个头、`Idempotency-Key`、`x-oink-client`（常量为规范小写） |
| `token` / `state` | 本地访问令牌形状、数据目录契约文件名（`token` / `agent.json` / `server.json`）、`ServerEndpoint`、平台默认数据目录（`default_data_dir`）与端点解析 |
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

当前 `0.1.0`（开发期占位）；版本、tag 与发布流程以 `oink-umbrella/docs/guides/release.md` 为准：实现仓之间走
path 依赖、发布时 checkout 同 tag sibling 构建，**不发布 crates.io**。
新增字段按 semver minor，破坏性变更走 major；兼容验证见 [`wire-contract.md`](wire-contract.md)。
