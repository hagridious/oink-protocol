//! Link 卡 / 网页元数据的 wire（`POST /api/link/inspect`、`POST /api/fetch-meta`）。
//!
//! 服务端 `fetch_meta` 与 canvas 的 Link 卡共用同一组字段；抓取与分类策略留 core。

use serde::{Deserialize, Serialize};

/// 网页元数据（`/api/fetch-meta` 响应，也是 [`LinkInspect`] 的 `meta`）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageMeta {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// 站点 favicon 的绝对 URL（`<link rel="icon">`，回退 `{origin}/favicon.ico`）。
    #[serde(default)]
    pub favicon_url: Option<String>,
    /// 封面图绝对 URL（`og:image` → `og:image:url` → `twitter:image`；B 站为 view API 的 `data.pic`）。
    #[serde(default)]
    pub cover_url: Option<String>,
}

/// URL 卡变体专属的嵌入信息（写进卡片 `data.media`）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkMedia {
    pub provider: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embed_url: Option<String>,
}

/// `POST /api/link/inspect` 的响应：分类 + 元数据。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkInspect {
    /// `link`（URL 卡）或 `image`（图片 URL，前端改走 assets/from-url）。
    pub kind_hint: String,
    /// URL 卡的 view；`image` 时不出现。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<LinkMedia>,
    pub meta: PageMeta,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_inspect_round_trips_and_omits_absent_optionals() {
        let inspect = LinkInspect {
            kind_hint: "link".into(),
            view: Some("video".into()),
            media: Some(LinkMedia {
                provider: "bilibili".into(),
                embed_url: Some("https://player.example/1".into()),
            }),
            meta: PageMeta {
                title: Some("T".into()),
                cover_url: Some("https://example/cover.png".into()),
                ..Default::default()
            },
        };
        let wire = serde_json::to_value(&inspect).unwrap();
        assert_eq!(wire["kindHint"], "link");
        assert_eq!(wire["media"]["embedUrl"], "https://player.example/1");
        assert_eq!(serde_json::from_value::<LinkInspect>(wire).unwrap(), inspect);

        let image = LinkInspect {
            kind_hint: "image".into(),
            ..Default::default()
        };
        let wire = serde_json::to_value(&image).unwrap();
        assert!(wire.get("view").is_none());
        assert!(wire.get("media").is_none());
    }
}
