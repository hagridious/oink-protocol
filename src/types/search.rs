//! 全局搜索的 wire 形状与关键词截断（面板与服务端共用）。

use serde::{Deserialize, Serialize};

use super::CardKind;

/// 全局搜索**一条卡片命中**（`GET /api/search`，features/24-search.md）。
///
/// **只带面板要显示的东西**：`title` 取命中字段里最有标题感的（link/video 的 title、file 的 fileName、note 的 title），取不到才退化成 `snippet`；`snippet` 是围绕命中位置截出的一小段原文（按字符截，**主行已包含它时为 `None`**）。
///
/// `matchAt` / `matchLen` = 关键词在 **`title`** 里的字符区间（只给**首个**命中；主行不含关键词时 `matchAt = 0` 且该区间不等于关键词，面板据此不高亮）。`snippetAt` / `snippetLen` 同理，但区间在 **`snippet`** 里、与主行无关。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchCardHit {
    pub id: String,
    pub kind: CardKind,
    pub title: String,
    #[serde(default)]
    pub snippet: Option<String>,
    pub match_at: usize,
    pub match_len: usize,
    #[serde(default)]
    pub snippet_at: usize,
    #[serde(default)]
    pub snippet_len: usize,
}

/// 全局搜索**一块画板的命中分组**（面板下半部每个条目 = 一块板，板下面列它命中的卡；group 是独立实体，不混进 `SearchCardHit`）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchGroupHit {
    pub id: String,
    pub title: String,
    pub match_at: usize,
    pub match_len: usize,
}

/// `path` = 这块板在导航栏面包屑里的可读路径（`["Home", "工作"]`，含自己），由服务端按 `parent_id` 链拼好，前端不做层级查询（客户端只有扁平列表）。
/// `icon` / `color` = 画板自己的封面与底色（`boards.icon` / `boards.color` **原样搬运**）；`childBoards` = 这块板下**活的**子画板数。见 `features/24-search.md`「外观」。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchBoardGroup {
    pub board_id: String,
    pub name: String,
    pub path: Vec<String>,
    /// 画板封面（`boards.icon` 原样；`None` = 默认灰块）
    #[serde(default)]
    pub icon: Option<String>,
    /// 画板图标底色 token（`boards.color` 原样；`None` = 默认灰）
    #[serde(default)]
    pub color: Option<String>,
    /// 这块板下活的子画板数（分组元信息行「N boards」）
    #[serde(default)]
    pub child_boards: usize,
    /// **板名本身**命中了关键词（面板把"板名命中、板内无卡命中"的板也列出来）。
    pub name_hit: bool,
    pub cards: Vec<SearchCardHit>,
    /// 这块板上命中的分组（标题匹配）。
    #[serde(default)]
    pub groups: Vec<SearchGroupHit>,
}

/// 搜索关键词的长度上限（**按字符**）。
///
/// **单一来源**：服务端按它截断后**原样回显** `query`，前端拿回显跟输入框比对，才知道"这包结果是不是当前这次搜索的"（`oink-canvas/ui/src/search.rs` 的 `fresh`）；两边口径不一致时超长查询的 `query` 永远对不上 → 面板一片空白。放在本 crate 因为前端 wasm 也够得着。
pub const SEARCH_QUERY_MAX: usize = 200;

/// 关键词按**字符**截到 [`SEARCH_QUERY_MAX`]，**服务端与前端共用的唯一实现**（byte 截断会把 UTF-8 切坏）。
pub fn truncate_query(query: &str) -> String {
    query.chars().take(SEARCH_QUERY_MAX).collect()
}

/// `totalHits` = **能展示的命中条数**（板名命中的板不计入、只在 `data` 技术字段里出现关键词的卡也不计入）；超过搜索侧的上限时它就是那个上限值，并由 `truncated` 表明"还有更多"，面板据此提示用户把关键词写精确一点。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub query: String,
    pub total_hits: usize,
    pub truncated: bool,
    pub boards: Vec<SearchBoardGroup>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn search_hits_tolerate_missing_optional_fields_and_name_camel_case() {
        let hit: SearchCardHit = serde_json::from_value(json!({
            "id": "c1",
            "kind": "note",
            "title": "Note",
            "matchAt": 1,
            "matchLen": 2
        }))
        .expect("旧搜索命中可缺可选字段");
        assert!(hit.snippet.is_none());
        assert_eq!((hit.snippet_at, hit.snippet_len), (0, 0));
        let wire = serde_json::to_value(&hit).unwrap();
        assert_eq!(wire["matchAt"], 1);
        assert_eq!(wire["matchLen"], 2);
        assert_eq!(wire["kind"], "note");

        let group: SearchBoardGroup = serde_json::from_value(json!({
            "boardId": "b1",
            "name": "Board",
            "path": ["Board"],
            "nameHit": false,
            "cards": []
        }))
        .expect("旧画板分组可缺图标/子板数/分组");
        assert_eq!(group.child_boards, 0);
        assert!(group.icon.is_none() && group.color.is_none() && group.groups.is_empty());
        let wire = serde_json::to_value(&group).unwrap();
        assert_eq!(wire["boardId"], "b1");
        assert_eq!(wire["nameHit"], false);
    }

    #[test]
    fn response_round_trips_and_query_is_char_capped() {
        let response = SearchResponse {
            query: "query".into(),
            total_hits: 1,
            truncated: false,
            boards: vec![SearchBoardGroup {
                board_id: "b1".into(),
                name: "Board".into(),
                path: vec!["Board".into()],
                icon: None,
                color: None,
                child_boards: 0,
                name_hit: true,
                cards: vec![],
                groups: vec![SearchGroupHit {
                    id: "g1".into(),
                    title: "Group".into(),
                    match_at: 0,
                    match_len: 1,
                }],
            }],
        };
        let wire = serde_json::to_value(&response).unwrap();
        assert_eq!(wire["totalHits"], 1);
        assert_eq!(wire["boards"][0]["groups"][0]["matchAt"], 0);
        assert_eq!(serde_json::from_value::<SearchResponse>(wire).unwrap(), response);

        let long = "长".repeat(SEARCH_QUERY_MAX + 2);
        let cut = truncate_query(&long);
        assert_eq!(cut.chars().count(), SEARCH_QUERY_MAX);
    }
}
