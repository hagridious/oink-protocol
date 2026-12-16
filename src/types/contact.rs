//! 联系人与头像预览的 wire DTO（`Contact` / `ContactInput` / `AvatarPreview`）。

use serde::{Deserialize, Serialize};

pub const CONTACT_KIND_PERSON: &str = "person";
pub const CONTACT_KIND_AGENT: &str = "agent";
pub const CONTACT_NAME_MAX: usize = 80;

fn default_contact_kind() -> String {
    CONTACT_KIND_PERSON.to_string()
}

impl Contact {
    pub fn is_agent(&self) -> bool {
        self.kind == CONTACT_KIND_AGENT
    }
}

/// 本机联系人（features/41）。不是账号、不是卡片；全局共享，不随画板导出。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub id: String,
    pub name: String,
    /// person / agent；未知读值原样保留。
    #[serde(default = "default_contact_kind")]
    pub kind: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub note: String,
    pub avatar_provider: String,
    pub avatar_style: String,
    pub avatar_seed: String,
    /// 生成后冻结的 SVG；列表与详情只渲染它，不再跑生成器。
    pub avatar_svg: String,
    /// 上传头像的 asset id（`avatar_provider="upload"` 时用；空串 = 没有）。
    #[serde(default)]
    pub avatar_asset: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub archived_at: Option<i64>,
    /// 内部 AI 身份键（`builtin` / `mcp:<client>` / `mcp`）；不进 API 输入与响应。
    #[serde(default, skip_serializing)]
    pub agent_key: Option<String>,
}

/// 联系人写请求：`None` = 不改（PATCH）/ 用默认值（POST），空串 = 清空。
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ContactInput {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    /// 只提交 seed；SVG 永远由服务端生成。
    #[serde(default)]
    pub avatar_seed: Option<String>,
}

/// 未保存时的头像预览响应。
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AvatarPreview {
    pub provider: String,
    pub style: String,
    pub seed: String,
    pub svg: String,
}
