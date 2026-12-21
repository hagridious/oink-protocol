//! 用户 profile 与 `POST /api/profile/last-board` 的 wire 形状。

use serde::{Deserialize, Serialize};

/// 用户 profile（单用户本地信息工作台，settings 表主存 + 本人 contact；头像字节在 assets/profiles/，库只存引用；前端内存信号 `store.profile`，**无 localStorage**）。
/// name / email / avatar 来自本人联系人（`contact_id`），其余是 settings 列。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub avatar: String,
    /// 本人在 `contacts` 的 id（空串 = 未设置；设置页身份字段写的就是这一行）。
    #[serde(default)]
    pub contact_id: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub font_en: String,
    #[serde(default)]
    pub font_cn: String,
    /// 当前外观主题 id（内置 `oink-light` / `oink-dark` / `one-light` / `one-dark`、用户主题或 `custom`；默认 `oink-light`）。
    /// 空串 = 调用方没带，读回时归一为 `oink-light`。
    #[serde(default)]
    pub theme: String,
    /// 最后成功打开的画板 id（下次打开回到上次的画板）：空串 = 未记录（启动回落根画板）。写路径只有 `POST /api/profile/last-board`（整行 PUT 不会覆盖它）。
    /// 规格见 features/02「启动恢复」，机制见 docs/notes/mechanisms/groups-brush-and-docs.md §23。
    #[serde(default)]
    pub last_board_id: String,
    #[serde(default = "default_agent_inspector_width")]
    pub agent_inspector_width: f64,
}

fn default_agent_inspector_width() -> f64 {
    400.0
}

/// `POST /api/profile/last-board` 请求体（记「最后打开的画板」；空串 = 清除记录）。
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct LastBoardBody {
    #[serde(default)]
    pub board_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn profile_defaults_and_wire_shape() {
        let profile: Profile = serde_json::from_value(json!({})).expect("缺键取默认");
        assert_eq!(profile.agent_inspector_width, 400.0);
        assert!(profile.last_board_id.is_empty());
        assert!(profile.theme.is_empty());

        let wire = serde_json::to_value(&profile).unwrap();
        assert_eq!(wire["agentInspectorWidth"], 400.0);
        assert_eq!(wire["lastBoardId"], "");
        assert_eq!(wire["fontEn"], "");
        assert_eq!(wire["fontCn"], "");
        assert_eq!(serde_json::from_value::<Profile>(wire).unwrap(), profile);
    }

    #[test]
    fn last_board_body_defaults_to_empty_board_id() {
        let body: LastBoardBody = serde_json::from_value(json!({})).unwrap();
        assert!(body.board_id.is_empty());
        let wire = serde_json::to_value(&body).unwrap();
        assert_eq!(wire, json!({ "boardId": "" }));
    }
}
