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
