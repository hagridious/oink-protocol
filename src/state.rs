//! 数据目录里跨进程共享的文件名与纯解析（`oinkd` / CLI / canvas host / 桌面壳必须逐字一致）。
//! 默认目录解析只读进程环境变量，不访问文件系统。

use serde::{Deserialize, Serialize};

/// 访问令牌文件（数据目录内）。
pub const TOKEN_FILE: &str = "token";
/// agent 设置文件（总开关 `enabled` 等；默认关，fail-closed）。
pub const AGENT_SETTINGS_FILE: &str = "agent.json";
/// 运行中的 daemon 端点文件。
pub const ENDPOINT_FILE: &str = "server.json";

/// `<数据目录>/server.json` 的形状（`oinkd` 启动后写，供 CLI / host / 桌面壳发现端点）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerEndpoint {
    pub port: u16,
    pub pid: u32,
    pub started_at: u64,
    pub version: String,
    pub data_dir: String,
    pub token_path: String,
}

/// 平台默认数据目录（正常环境下为绝对路径、不随进程 cwd 变化；环境变量缺失时回退相对 `oink-data`）：
/// macOS `~/Library/Application Support/Oink`、Windows `%LOCALAPPDATA%\Oink`、其它 `~/oink-data`。
pub fn default_data_dir() -> std::path::PathBuf {
    if cfg!(target_os = "macos") {
        if let Ok(home) = std::env::var("HOME") {
            return std::path::PathBuf::from(home).join("Library/Application Support/Oink");
        }
        return std::path::PathBuf::from("oink-data");
    }
    if cfg!(target_os = "windows") {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return std::path::PathBuf::from(local).join("Oink");
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            return std::path::PathBuf::from(profile).join("AppData/Local/Oink");
        }
        return std::path::PathBuf::from("oink-data");
    }
    if let Ok(home) = std::env::var("HOME") {
        return std::path::PathBuf::from(home).join("oink-data");
    }
    std::path::PathBuf::from("oink-data")
}

/// 从端点文件 JSON 里取可用端口；坏 JSON / 缺字段 / 0 / 越界一律 `None`
/// （消费方把它当"没有端点文件"，避免去连一个陌生端口）。
pub fn endpoint_port(json: &str) -> Option<u16> {
    let port = serde_json::from_str::<serde_json::Value>(json)
        .ok()?
        .get("port")?
        .as_u64()?;
    u16::try_from(port).ok().filter(|port| *port != 0)
}

/// 从端点文件 JSON 里取 `dataDir`（坏 JSON / 缺字段 → `None`；消费方据此核对是不是同一个数据目录）。
pub fn endpoint_data_dir(json: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(json)
        .ok()?
        .get("dataDir")?
        .as_str()
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_port_ignores_malformed_values() {
        assert_eq!(endpoint_port(r#"{"port": 8077}"#), Some(8077));
        assert_eq!(endpoint_port(r#"{"port": 0}"#), None);
        assert_eq!(endpoint_port(r#"{"port": 70000}"#), None);
        assert_eq!(endpoint_port("not json"), None);
        assert_eq!(endpoint_port("{}"), None);
    }

    #[test]
    fn endpoint_data_dir_ignores_missing_or_malformed_values() {
        assert_eq!(
            endpoint_data_dir(r#"{"port": 8077, "dataDir": "/tmp/oink"}"#).as_deref(),
            Some("/tmp/oink")
        );
        assert_eq!(endpoint_data_dir("{}"), None);
        assert_eq!(endpoint_data_dir("not json"), None);
    }
}
