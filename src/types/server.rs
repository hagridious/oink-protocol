//! 服务端端点与版本形状：监听端口默认值、`/api/version` 响应、MCP 端点路径常量。

use serde::{Deserialize, Serialize};

/// 服务端默认监听端口（本机服务，只绑 127.0.0.1；见 `docs/product/boundaries.md`「平台范围」）。
///
/// **前后端共用**：服务端 `--port` 的默认值，前端在拿不到 `location.origin()` 时用它兜底（`oink-canvas/ui/src/client.rs` 的 `origin`）。两处各写一次字面量时，改一处会出现"页面去打没人监听的端口"。
pub const DEFAULT_PORT: u16 = 8077;

/// `GET /api/version` 的响应（运行中的 `oinkd` 自报版本 / schema / 启动时刻 / 数据目录）。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct VersionInfo {
    pub version: String,
    pub schema_version: i64,
    pub started_at: u64,
    pub data_dir: String,
}

/// **MCP 端点的公开路径**（挂在 `/api` 下），**唯一来源**：HTTP 配置片段（`oink-core/src/server/transport/routes/mcp.rs`）、stdio 桥拼的地址、凭据判定（`oink-core/src/server/transport/auth.rs` 的 `requires_token` 用 [`MCP_SUB_PATH`]）都从它来（各写一遍字面量时，路由一改就会有两条路悄悄指向 404）。
///
/// **路由表那行仍写 `/mcp` 字面量**（`oink-core/src/server/daemon/router.rs`）：`docs/contract/api/` 的端点表由 `check-docs` 从 `.route("…")` 的**字面量**里解析；换成常量闸门就看不到这条路由，改路径时两处要一起改。
pub const MCP_PATH: &str = "/api/mcp";
/// `MCP_PATH` 去掉 `nest("/api")` 前缀之后的形态，`oink-core/src/server/transport/auth.rs` 的 `requires_token` 拿到的路径长这样。
pub const MCP_SUB_PATH: &str = "/mcp";
