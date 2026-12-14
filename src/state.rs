//! 数据目录里跨进程共享的文件名与纯解析（`oinkd` / CLI / canvas host 必须逐字一致）。

/// 访问令牌文件（数据目录内）。
pub const TOKEN_FILE: &str = "token";
/// agent 设置文件（总开关 `enabled` 等；默认关，fail-closed）。
pub const AGENT_SETTINGS_FILE: &str = "agent.json";
/// 运行中的 daemon 端点文件。
pub const ENDPOINT_FILE: &str = "server.json";

/// 从端点文件 JSON 里取可用端口；坏 JSON / 缺字段 / 0 / 越界一律 `None`
/// （消费方把它当"没有端点文件"，避免去连一个陌生端口）。
pub fn endpoint_port(json: &str) -> Option<u16> {
    let port = serde_json::from_str::<serde_json::Value>(json)
        .ok()?
        .get("port")?
        .as_u64()?;
    u16::try_from(port).ok().filter(|port| *port != 0)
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
}
