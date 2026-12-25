//! 服务端端点与版本形状：监听端口默认值、`/api/version` 响应、MCP 端点路径常量。

use serde::{Deserialize, Serialize};

/// 服务端默认监听端口（只绑 `127.0.0.1`）：服务端 `--port` 默认值，前端拿不到 `location.origin()` 时也用它兜底
/// （`oink-canvas/ui/src/client.rs` 的 `origin`）。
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

/// MCP 端点的公开路径（挂在 `/api` 下），唯一来源：HTTP 配置片段
/// （`oink-core/src/server/transport/routes/mcp.rs`）、stdio 桥地址、凭据判定
/// （`oink-core/src/server/transport/auth.rs` 的 `requires_token`）。
/// 路由表那行仍写 `/mcp` 字面量（`oink-core/src/server/daemon/router.rs`）：`check-docs` 从 `.route("…")` 字面量解析端点表。
pub const MCP_PATH: &str = "/api/mcp";
/// `MCP_PATH` 去掉 `nest("/api")` 前缀后的形态（`requires_token` 拿到的路径）。
pub const MCP_SUB_PATH: &str = "/mcp";
