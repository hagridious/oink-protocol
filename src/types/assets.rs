//! 附件、品牌图标与最近使用图标的 wire 形状。

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub id: String,
    pub filename: String,
    pub mime: String,
    pub size: i64,
    pub created_at: i64,
    /// **附件版本戳**（schema v4）：每次覆盖字节 +1，对外表现为 `ETag`
    /// （`GET /api/assets/{id}` 回、`PUT` 用 `If-Match` 带回来），与 `boards.rev` 同一口径，
    /// 让"两个写者同时改一份文档"从"谁后写谁赢"变成"后写的那个拿 412"。
    pub rev: i64,
}

/// 品牌图标的一条搜索结果（`GET /api/brand/search`，`features/37`）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BrandItem {
    pub source: String,
    pub slug: String,
    pub title: String,
    /// 预览地址**由服务端给**（带版本号），客户端不许拼。
    pub preview_url: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct BrandItems {
    pub items: Vec<BrandItem>,
}

/// `POST /api/brand/{source}/{slug}/asset` 的响应。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BrandAsset {
    pub asset_id: String,
    pub mime: String,
    pub size: i64,
}

/// 最近使用的**图标**（`GET /api/recents?scope=board.icon`）：直接给可渲染的条目 + 使用时间。
/// v1 只支持 `board.icon` 这个 scope；其它 scope 回 422 `INVALID_RECENT_SCOPE`。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecentBrand {
    #[serde(flatten)]
    pub item: BrandItem,
    pub used_at: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentBrands {
    pub items: Vec<RecentBrand>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn asset_and_brand_shapes_round_trip_camel_case() {
        let asset = Asset {
            id: "a1".into(),
            filename: "x.png".into(),
            mime: "image/png".into(),
            size: 4,
            created_at: 10,
            rev: 2,
        };
        let wire = serde_json::to_value(&asset).unwrap();
        assert_eq!(wire["createdAt"], 10);
        assert_eq!(serde_json::from_value::<Asset>(wire).unwrap(), asset);

        let brand = BrandItem {
            source: "simple".into(),
            slug: "nike".into(),
            title: "Nike".into(),
            preview_url: "/preview".into(),
        };
        let wire = serde_json::to_value(&brand).unwrap();
        assert_eq!(wire["previewUrl"], "/preview");
        assert_eq!(serde_json::from_value::<BrandItem>(wire).unwrap(), brand);

        let recent = RecentBrand {
            item: brand,
            used_at: 5,
        };
        let wire = serde_json::to_value(&recent).unwrap();
        assert_eq!(wire["usedAt"], 5);
        assert_eq!(wire["slug"], "nike", "flatten 后条目字段仍在顶层");
        assert_eq!(serde_json::from_value::<RecentBrand>(wire).unwrap(), recent);

        let items = BrandItems { items: vec![] };
        assert_eq!(serde_json::to_value(&items).unwrap(), json!({ "items": [] }));
        let recent = RecentBrands { items: vec![] };
        assert_eq!(serde_json::to_value(&recent).unwrap(), json!({ "items": [] }));
    }

    #[test]
    fn brand_asset_wire_is_camel_case() {
        let asset = BrandAsset {
            asset_id: "a1".into(),
            mime: "image/svg+xml".into(),
            size: 8,
        };
        let wire = serde_json::to_value(&asset).unwrap();
        assert_eq!(wire["assetId"], "a1");
        assert_eq!(serde_json::from_value::<BrandAsset>(wire).unwrap(), asset);
    }
}
