//! 分享 / 导入的标量 wire 信封与请求体。
//!
//! 预览里的 `cards` / `boards` / `groups` 由两端各自的**视图记录**填充（core 用 `View*Record`，
//! canvas 用 `Card` / `Board` / `Group`），所以这三个字段做成泛型；标量字段、限额、跳过计数与
//! 告警码在两端只有这一份定义。导出/导入策略与容器格式留 core / `oink-share`。

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use super::{CanvasGrid, ViewBoardRecord, ViewCardRecord, ViewGroupRecord};

fn is_true() -> bool {
    true
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// 导出预览里的一张卡（含本机 card id；`.oink` 文件里不写 id）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShareItem {
    pub id: String,
    pub reference: String,
    pub kind: String,
    pub bytes: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub exif_location: bool,
}

/// 导出预览的告警（`code` 见 `types::share_warning`）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShareWarning {
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// `GET /api/collections/{id}/share/preview` 的响应（**不产生文件**）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(
    rename_all = "camelCase",
    bound(
        serialize = "C: Serialize, B: Serialize, G: Serialize",
        deserialize = "C: Deserialize<'de>, B: Deserialize<'de>, G: Deserialize<'de>"
    )
)]
pub struct SharePreview<C = ViewCardRecord, B = ViewBoardRecord, G = ViewGroupRecord> {
    pub items: Vec<ShareItem>,
    /// kind → 张数（整棵子树口径）。
    pub counts: BTreeMap<String, usize>,
    pub image_count: usize,
    pub image_bytes: u64,
    pub total_bytes: u64,
    /// 后代画板块数（不含被分享的那块）。
    #[serde(default)]
    pub board_count: usize,
    pub limit_bytes: u64,
    pub near_limit_bytes: u64,
    pub warnings: Vec<ShareWarning>,
    /// 合计是否已超过上限（预览照常展示，导出/导入才拒绝）。
    pub over_limit: bool,
    /// 根板的卡片（只读预览；`image`/`file` 仍带本机 `assetId`）。
    pub cards: Vec<C>,
    /// 根板的直接子画板（合成行）。
    #[serde(default)]
    pub boards: Vec<B>,
    /// 根板上的分组。
    #[serde(default)]
    pub groups: Vec<G>,
}

/// 导入预览里的板元数据。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportBoardMeta {
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub canvas_bg: Option<String>,
    #[serde(default = "is_true")]
    pub show_dot_grid: bool,
    /// `None`/`""` = 关、`"dots"`、`"graph"`；老容器缺键时按 `showDotGrid` 回退。
    #[serde(default)]
    pub grid_style: Option<String>,
}

impl ImportBoardMeta {
    /// 与 `Board::grid()` / `CanvasGrid::resolve` 同一条规则：权威 `gridStyle`，缺省回退老布尔键。
    pub fn grid(&self) -> CanvasGrid {
        CanvasGrid::resolve(self.grid_style.as_deref(), self.show_dot_grid)
    }
}

/// 导入时被跳过的条目计数。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ImportSkipped {
    pub unknown_entries: usize,
    pub cards: usize,
    /// 扩展名不在白名单内、被跳过的 `file` 卡张数。
    pub file_cards: usize,
    pub url_fields: usize,
    pub broken_refs: usize,
}

/// 导入预览里的一张图片。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportImage {
    pub name: String,
    pub bytes: u64,
    pub exif_location: bool,
}

/// `POST /api/collections/import/preview` 的响应。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(
    rename_all = "camelCase",
    bound(
        serialize = "C: Serialize, B: Serialize, G: Serialize",
        deserialize = "C: Deserialize<'de>, B: Deserialize<'de>, G: Deserialize<'de>"
    )
)]
pub struct ImportPreview<C = ViewCardRecord, B = ViewBoardRecord, G = ViewGroupRecord> {
    pub token: String,
    pub format: String,
    pub id: String,
    #[serde(default)]
    pub app: String,
    pub published_at: i64,
    pub board: ImportBoardMeta,
    /// 后代画板块数（不含根板）。
    #[serde(default)]
    pub board_count: usize,
    pub counts: BTreeMap<String, usize>,
    pub cards: Vec<C>,
    #[serde(default)]
    pub boards: Vec<B>,
    #[serde(default)]
    pub groups: Vec<G>,
    pub images: Vec<ImportImage>,
    pub total_bytes: u64,
    pub limit_bytes: u64,
    pub over_limit: bool,
    pub skipped: ImportSkipped,
}

/// `POST /api/collections/import` 的请求体。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ImportCommit {
    pub token: String,
    pub parent_id: Option<String>,
}

/// 确认导入的响应（报告；`boards` / `groups` 为新增计数，旧客户端忽略即可）。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ImportReport {
    pub board: ReportBoard,
    pub boards: usize,
    pub cards: usize,
    pub groups: usize,
    pub assets: ReportAssets,
    pub skipped: ImportSkipped,
}

/// 导入后新画板的标识。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReportBoard {
    pub id: String,
    pub name: String,
}

/// 附件落盘统计。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReportAssets {
    pub added: usize,
    pub reused: usize,
}

/// `POST /api/collections/{id}/share/link` 的响应：一条 7 天有效的只读链接。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkCreated {
    pub url: String,
    /// RFC 3339（UTC）。
    pub expires_at: String,
}

/// `POST /api/collections/{id}/share/link` 的请求体。
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ShareLinkBody {
    /// 导出端预渲染的图示：cardId → SVG；没有图示时为空。
    pub renders: HashMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_preview_is_generic_over_view_records() {
        let preview = SharePreview::<serde_json::Value, serde_json::Value, serde_json::Value> {
            items: vec![ShareItem {
                id: "c1".into(),
                reference: "c1".into(),
                kind: "note".into(),
                bytes: 4,
                exif_location: false,
            }],
            counts: BTreeMap::from([("note".to_string(), 1)]),
            image_count: 0,
            image_bytes: 0,
            total_bytes: 4,
            board_count: 0,
            limit_bytes: 100,
            near_limit_bytes: 80,
            warnings: vec![ShareWarning {
                code: crate::types::share_warning::ASSET_MISSING.into(),
                card_id: Some("c1".into()),
                detail: None,
            }],
            over_limit: false,
            cards: vec![serde_json::json!({ "id": "c1" })],
            boards: vec![],
            groups: vec![],
        };
        let wire = serde_json::to_value(&preview).unwrap();
        assert_eq!(wire["imageCount"], 0);
        assert_eq!(wire["warnings"][0]["code"], "ASSET_MISSING");
        assert_eq!(wire["cards"][0]["id"], "c1");
        assert_eq!(
            serde_json::from_value::<SharePreview<serde_json::Value, serde_json::Value, serde_json::Value>>(wire)
                .unwrap(),
            preview
        );
    }

    #[test]
    fn import_preview_and_report_round_trip() {
        let preview = ImportPreview::<serde_json::Value, serde_json::Value, serde_json::Value> {
            token: "t".into(),
            format: "oink.board/1".into(),
            id: "b".into(),
            app: "oink 0.1.0".into(),
            published_at: 1,
            board: ImportBoardMeta {
                name: "B".into(),
                color: None,
                icon: None,
                canvas_bg: None,
                show_dot_grid: true,
                grid_style: None,
            },
            board_count: 0,
            counts: BTreeMap::new(),
            cards: vec![],
            boards: vec![],
            groups: vec![],
            images: vec![],
            total_bytes: 0,
            limit_bytes: 10,
            over_limit: false,
            skipped: ImportSkipped::default(),
        };
        let wire = serde_json::to_value(&preview).unwrap();
        assert_eq!(wire["board"]["showDotGrid"], true);
        assert_eq!(preview.board.grid(), CanvasGrid::Dots);
        assert_eq!(
            serde_json::from_value::<ImportPreview<serde_json::Value, serde_json::Value, serde_json::Value>>(wire)
                .unwrap(),
            preview
        );

        let report = ImportReport {
            board: ReportBoard {
                id: "b1".into(),
                name: "B".into(),
            },
            boards: 2,
            cards: 3,
            groups: 1,
            assets: ReportAssets { added: 1, reused: 2 },
            skipped: ImportSkipped::default(),
        };
        let wire = serde_json::to_value(&report).unwrap();
        assert_eq!(wire["boards"], 2);
        assert_eq!(wire["groups"], 1);
        assert_eq!(wire["assets"]["reused"], 2);
        assert_eq!(serde_json::from_value::<ImportReport>(wire).unwrap(), report);
    }

    #[test]
    fn warning_codes_and_share_requests_are_stable() {
        assert_eq!(crate::types::share_warning::NEAR_LIMIT, "NEAR_LIMIT");
        assert_eq!(crate::types::share_warning::URL_STRIPPED, "URL_STRIPPED");
        assert_eq!(crate::types::share_warning::ASSET_MISSING, "ASSET_MISSING");
        assert_eq!(crate::types::share_warning::TEXT_TOO_LARGE, "TEXT_TOO_LARGE");
        let commit: ImportCommit = serde_json::from_str(r#"{"token":"t"}"#).unwrap();
        assert_eq!(commit.parent_id, None);
        let body: ShareLinkBody = serde_json::from_str("{}").unwrap();
        assert!(body.renders.is_empty());
        let link = LinkCreated {
            url: "https://oink.so/s/x".into(),
            expires_at: "2026-01-01T00:00:00Z".into(),
        };
        assert_eq!(
            serde_json::to_value(&link).unwrap()["expiresAt"],
            "2026-01-01T00:00:00Z"
        );
    }
}
