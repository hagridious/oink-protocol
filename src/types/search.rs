//! 全局搜索的 wire 形状与关键词截断（面板与服务端共用）。

use serde::{Deserialize, Serialize};

use super::CardKind;

/// 全局搜索一条卡片命中（`GET /api/search`）。只带面板要显示的东西：`title` 取命中字段里最有标题感的
/// （link/video 的 title、file 的 fileName、note 的 title），取不到才退化成 `snippet`；`snippet` 是围绕命中位置的原文。
/// `matchAt` / `matchLen` = 关键词在 `title` 里的字符区间（只给首个命中）；`snippetAt` / `snippetLen` 区间在 `snippet` 里。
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

/// 全局搜索一块画板的命中分组（每个条目 = 一块板，下面列命中的卡）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchGroupHit {
    pub id: String,
    pub title: String,
    pub match_at: usize,
    pub match_len: usize,
}

/// `path` = 面包屑可读路径（含自己），服务端按 `parent_id` 链拼好；`icon` / `color` 是 `boards.icon` / `boards.color` 原样搬运；
/// `childBoards` = 活的子画板数。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchBoardGroup {
    pub board_id: String,
    pub name: String,
    pub path: Vec<String>,
    /// 画板封面（`boards.icon` 原样；`None` = 默认灰块）。
    #[serde(default)]
    pub icon: Option<String>,
    /// 画板图标底色 token（`boards.color` 原样；`None` = 默认灰）。
    #[serde(default)]
    pub color: Option<String>,
    /// 活的子画板数（分组元信息行「N boards」）。
    #[serde(default)]
    pub child_boards: usize,
    /// 板名本身命中了关键词（板名命中、板内无卡命中的板也列出）。
    pub name_hit: bool,
    pub cards: Vec<SearchCardHit>,
    /// 这块板上命中的分组（标题匹配）。
    #[serde(default)]
    pub groups: Vec<SearchGroupHit>,
}

/// 搜索关键词长度上限（按字符）。单一来源：服务端按它截断后原样回显 `query`，前端拿回显跟输入框比对
/// （`oink-canvas/ui/src/search.rs` 的 `fresh`）；两边口径不一致时超长查询会对不上。
pub const SEARCH_QUERY_MAX: usize = 200;

/// 关键词按字符截到 [`SEARCH_QUERY_MAX`]（byte 截断会把 UTF-8 切坏）。
pub fn truncate_query(query: &str) -> String {
    query.chars().take(SEARCH_QUERY_MAX).collect()
}

/// `totalHits` = 能展示的命中条数（板名命中的板与只在 `data` 技术字段命中的卡不计入）；超过上限时由 `truncated` 表明还有更多。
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
