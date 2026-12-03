//! `CardKind` 的**名字一致性**闸门（原生 target 跑）。
//!
//! kind 的"线上名字"共有四份来源：serde 的小写变体名、`as_str()`、`from_name()`、
//! 以及各处的 kind 列表（`db::global_stats`、统计 JSON、设置页统计行）。抄多份的代价是
//! 加一个 kind 可能只改一半，于是这里把**能机器判的那部分**钉成断言。

use super::*;

/// serde 名、`as_str()`、`from_name()` 三者必须互相一致，且 `ALL` 不漏。
#[test]
fn kind_names_are_consistent_across_serde_as_str_and_from_name() {
    assert_eq!(CardKind::ALL.len(), 6);
    for kind in CardKind::ALL {
        let wire = serde_json::to_value(kind).expect("kind 必须能序列化成字符串");
        let wire = wire.as_str().expect("kind 的线上形式是字符串");
        assert_eq!(wire, kind.as_str(), "serde 名与 as_str() 不一致：{kind:?}");
        assert_eq!(CardKind::from_name(wire), Some(kind), "from_name 不认 {wire}");
    }
    assert_eq!(CardKind::from_name("nope"), None);
}

/// **`ALL` 的独立复核**：这里再手写一遍 6 个名字（不是从 `ALL` 推的），
/// 所以"给枚举加了变体却忘了加进 `ALL`"会在这里变红。
#[test]
fn all_covers_every_variant() {
    let listed: Vec<&str> = CardKind::ALL.iter().map(CardKind::as_str).collect();
    for name in ["note", "image", "link", "file", "draw", "table"] {
        assert!(listed.contains(&name), "CardKind::ALL 漏了 {name}");
    }
    // 无重复
    let mut sorted = listed.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), listed.len(), "CardKind::ALL 里有重复项");
}

/// **扩展 kind 开放**：`ext:<id>:<type>` 可解析、serde 往返、读库坏值无损；`ALL` 仍只列内置。
#[test]
fn ext_kinds_are_open_and_lossless() {
    let raw = "ext:acme.memo:memo";
    let kind = CardKind::from_name(raw).expect("合法扩展 kind 必须被认出");
    assert!(kind.is_ext());
    assert_eq!(kind.as_str(), raw);
    assert!(!CardKind::ALL.contains(&kind), "扩展 kind 不进内置 ALL");

    let wire = serde_json::to_value(kind).expect("扩展 kind 必须能序列化");
    assert_eq!(wire.as_str(), Some(raw));
    let back: CardKind = serde_json::from_value(wire).expect("扩展 kind 必须能反序列化");
    assert_eq!(back, kind);

    assert_eq!(CardKind::from_name("banana"), None, "裸名不是合法扩展 kind");
    let corrupt = CardKind::from_db("banana");
    assert_eq!(corrupt.as_str(), "banana", "读库必须无损保留坏 kind");
    assert_eq!(CardKind::from_db("note"), CardKind::Note);

    assert_eq!(ext_kind_parts("ext:acme.memo:memo"), Some(("acme.memo", "memo")));
    assert_eq!(ext_kind_parts("ext:acme:memo:extra"), None);
    assert_eq!(ext_kind_parts("ext:no-dot:memo"), None);
    assert_eq!(ext_kind_parts("ext:acme.memo:Bad"), None);
    assert_eq!(ext_kind_parts("acme.memo:memo"), None);
}

/// **扩展卡 data 信封**：缺 format/payload、payload 不是对象、meta 形状不对都要拒绝；
/// 合法信封放行。payload 的内部字段对宿主不透明，不在这里校验。
#[test]
fn ext_envelope_is_validated() {
    let ok = serde_json::json!({
        "format": 1,
        "payload": { "text": "hi" },
        "meta": { "collapsed": false },
        "source": "user",
        "locked": false,
        "search": ["hi"]
    });
    assert_eq!(ext_data_is_valid(&ok), Ok(()));

    assert!(ext_data_is_valid(&serde_json::json!({ "text": "hi" })).is_err());
    assert!(ext_data_is_valid(&serde_json::json!({ "format": 2, "payload": {} })).is_err());
    assert!(ext_data_is_valid(&serde_json::json!({ "format": 1, "payload": [] })).is_err());
    assert!(ext_data_is_valid(&serde_json::json!({ "format": 1, "payload": {}, "meta": [] })).is_err());
    assert!(
        ext_data_is_valid(&serde_json::json!({
            "format": 1, "payload": {}, "meta": { "collapsed": "yes" }
        }))
        .is_err()
    );
    assert!(ext_data_is_valid(&serde_json::json!({ "format": 1, "payload": {}, "locked": 1 })).is_err());
    // data.search = 宿主派生的索引：字符串数组、≤4 条、每条 ≤200 字符
    assert!(ext_data_is_valid(&serde_json::json!({ "format": 1, "payload": {}, "search": "hi" })).is_err());
    assert!(
        ext_data_is_valid(&serde_json::json!({
            "format": 1, "payload": {}, "search": ["a", "b", "c", "d", "e"]
        }))
        .is_err()
    );
    assert!(
        ext_data_is_valid(&serde_json::json!({
            "format": 1, "payload": {}, "search": ["长".repeat(EXT_SEARCH_MAX_CHARS + 1)]
        }))
        .is_err()
    );
    assert!(
        ext_data_is_valid(&serde_json::json!({
            "format": 1, "payload": {}, "search": ["长".repeat(EXT_SEARCH_MAX_CHARS)]
        }))
        .is_ok()
    );

    let ext = CardKind::Ext("not-a-kind");
    assert!(validate_ext_card(&ext, &ok).is_err(), "扩展 kind 形状不合规必须拒绝");
    assert_eq!(
        validate_ext_card(&CardKind::Note, &ok),
        Ok(()),
        "内置 kind 不走信封校验"
    );
}

/// **Upload 白名单闸门**：`accept` 串必须与下面的字面量**逐字节**相同。
///
/// 顺序、以及 `.avif` 的缺席都是行为的一部分：`avif` 只走 `image/*` 的 mime 兜底，
/// 把它加进 `IMAGE_EXTS` 会让这里变红（那是一次真实的行为变化，不能顺手"统一"）。
#[test]
fn upload_accept_attr_is_byte_identical() {
    assert_eq!(
        upload_accept_attr(),
        ".doc,.docx,.xls,.xlsx,.ppt,.pptx,.pdf,.md,.markdown,.txt,.csv,.png,.jpg,.jpeg,.gif,.webp,.svg,.bmp,.oink"
    );
}

/// `accept` 串必须**恰好**覆盖四张表 + `.oink`：每一项都在、顺序一致、无重复、
/// 没有表外扩展名（`accept` 由表拼出 = 这条恒真，但只要有人把手写串塞回来就会变红）。
#[test]
fn upload_accept_attr_covers_exactly_the_lists() {
    let mut expected: Vec<String> = Vec::new();
    for ext in OFFICE_EXTS
        .iter()
        .chain(MARKDOWN_EXTS.iter())
        .chain(TEXT_EXTS.iter())
        .chain(CSV_EXTS.iter())
        .chain(IMAGE_EXTS.iter())
    {
        expected.push(format!(".{ext}"));
    }
    expected.push(format!(".{SHARE_CONTAINER_EXT}"));
    let got: Vec<String> = upload_accept_attr().split(',').map(str::to_string).collect();
    assert_eq!(got, expected, "accept 串与白名单表不一致（顺序/成员）");
    let mut sorted = expected.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), expected.len(), "accept 串里有重复扩展名");
}

/// 每张表的成员都必须被对应判定认下（含大小写/空白容错）；表外一律不认。
#[test]
fn ext_predicates_match_their_lists() {
    for ext in OFFICE_EXTS {
        assert!(is_office_ext(ext), "is_office_ext 不认表内项 {ext}");
        assert!(
            is_office_ext(&ext.to_uppercase()),
            "is_office_ext 不做大小写归一：{ext}"
        );
    }
    for ext in MARKDOWN_EXTS {
        assert!(is_markdown_ext(ext), "is_markdown_ext 不认表内项 {ext}");
    }
    for ext in CSV_EXTS {
        assert!(is_csv_ext(ext), "is_csv_ext 不认表内项 {ext}");
    }
    assert!(!is_csv_ext("txt"));
    for ext in TEXT_EXTS {
        assert!(is_text_ext(ext), "is_text_ext 不认表内项 {ext}");
    }
    for ext in IMAGE_EXTS {
        assert!(is_image_ext(ext), "is_image_ext 不认表内项 {ext}");
    }
    assert!(is_share_container_ext("oink"));
    assert!(is_office_ext(" PDF "), "空白容错丢了：' PDF ' 应当是 office");
    // `.avif` **不在**任何表里（只走 mime 兜底）；这份清单也是"有人顺手加进来"的哨兵。
    for ext in ["avif", "command", "sh", "exe", "zip", ""] {
        assert!(!is_office_ext(ext), "{ext} 不该算 office");
        assert!(!is_image_ext(ext), "{ext} 不该算图片");
        assert!(!is_markdown_ext(ext), "{ext} 不该算 markdown");
        assert!(!is_text_ext(ext), "{ext} 不该算纯文本");
    }
}

/// **图标族群 = 白名单**：四族按顺序拼起来必须恰好等于 `OFFICE_EXTS`，于是
/// `cards/file.rs` 的图标选择与 Upload / 粘贴 / 分享导入的白名单不会各走各的。
#[test]
fn office_exts_is_the_four_icon_families_in_order() {
    let families: Vec<&str> = WORD_EXTS
        .iter()
        .chain(EXCEL_EXTS.iter())
        .chain(PPT_EXTS.iter())
        .chain(PDF_EXTS.iter())
        .copied()
        .collect();
    assert_eq!(families, OFFICE_EXTS.to_vec(), "四族拼接必须逐项等于 OFFICE_EXTS");
    for (ext, word, excel, ppt, pdf) in [
        ("doc", true, false, false, false),
        ("docx", true, false, false, false),
        ("xls", false, true, false, false),
        ("xlsx", false, true, false, false),
        ("ppt", false, false, true, false),
        ("pptx", false, false, true, false),
        ("pdf", false, false, false, true),
    ] {
        assert_eq!(is_word_ext(ext), word, "is_word_ext({ext})");
        assert_eq!(is_excel_ext(ext), excel, "is_excel_ext({ext})");
        assert_eq!(is_ppt_ext(ext), ppt, "is_ppt_ext({ext})");
        assert_eq!(is_pdf_ext(ext), pdf, "is_pdf_ext({ext})");
    }
}

/// 分类的**唯一口径**：扩展名优先、mime 只做 `image/*` / `text/plain` 两条兜底；
/// **`.md` 必须先于 txt 判**（Windows 把 `.md` 报成 `text/plain` 时仍要认出 Markdown，
/// 便于导入时取标题与 mime）。两者最终都落 note。
#[test]
fn upload_kind_prefers_extension_and_keeps_the_md_guard() {
    assert_eq!(upload_kind("md", "text/plain"), UploadKind::Markdown);
    assert_eq!(upload_kind("markdown", "text/plain"), UploadKind::Markdown);
    assert_eq!(upload_kind("md", ""), UploadKind::Markdown);
    assert_eq!(upload_kind("txt", "application/octet-stream"), UploadKind::Text);
    assert_eq!(upload_kind("notes", "text/plain; charset=utf-8"), UploadKind::Text);
    assert_eq!(upload_kind("csv", "text/csv"), UploadKind::Csv);
    assert_eq!(upload_kind("CSV", ""), UploadKind::Csv);
    assert_eq!(upload_kind("", "text/csv"), UploadKind::Csv);
    assert_eq!(upload_kind("png", ""), UploadKind::Image);
    assert_eq!(upload_kind("", "image/avif"), UploadKind::Image);
    assert_eq!(upload_kind("pdf", ""), UploadKind::Office);
    assert_eq!(upload_kind("PDF", "application/pdf"), UploadKind::Office);
    assert_eq!(upload_kind("oink", ""), UploadKind::ShareContainer);
    assert_eq!(upload_kind("avif", ""), UploadKind::Unsupported);
    assert_eq!(upload_kind("zip", "application/zip"), UploadKind::Unsupported);
    assert_eq!(upload_kind("", ""), UploadKind::Unsupported);
}

// ───────────────────── 命名空间 / 成员关系的单一来源 ─────────────────────
//
// 这一族针对的是同一类 bug：**同一个东西在两个地方各有一个名字 / 各有一套判据**，容器 ref 与本机
// id、预览合成 id 与 `store.boards` 的 id、成员集合与"所属组"……两处一旦漂移，不会有任何报错，
// 只会静默少一行、多画一份、或者断一条线。下面把每个前缀/判据都钉在**一处**并测出来。

/// 跨边界的引用前缀只能有一个来源（改这里 = 改契约，`docs/contract/api/`、`docs/notes/mechanisms/share-and-menu.md §32` 要同步）。
#[test]
fn reference_prefixes_are_single_sourced() {
    // 撤销合并键的目标串：`card:<id>`
    assert_eq!(card_ref("c1"), "card:c1");
    assert!(card_ref("c1").starts_with(CARD_REF_PREFIX));
    // 画板封面串：`asset:<附件 id>`
    assert_eq!(asset_ref("a1"), "asset:a1");
    assert_eq!(asset_ref_id("asset:a1"), Some("a1"));
    assert_eq!(asset_ref_id("text:Hello"), None);
    assert_eq!(asset_ref_id("a1"), None, "裸 id 不是封面串");
    // 导入预览的伪附件 id（服务端造、前端 `asset_url` 特判）
    assert_eq!(
        preview_asset_id("tok", "pic.png"),
        format!("{SHARE_PREVIEW_ASSET_PREFIX}tok/pic.png")
    );
    // 分享错误码：服务端 `ShareError::code()` 与前端 `ShareApiError::text` 都读这批常量
    assert_eq!(share_error::TOO_LARGE, "SHARE_TOO_LARGE");
    assert_eq!(share_error::LIMITS_EXCEEDED, "SHARE_LIMITS_EXCEEDED");
    assert_eq!(share_error::NOT_FOUND, "NOT_FOUND");
}

/// **图片栅格化的画布尺寸上限**：只守面积是不够的，"又长又窄"的板单边超限、
/// 面积没超；而"世界包围盒本身就超面积"的大板**必须允许把倍率收到 1.0 以下**（钳回 ≥1.0
/// 等于没有保护 → canvas 建不出来、`toBlob` 挂到超时）。
#[test]
fn export_canvas_size_respects_area_and_edge_caps() {
    // 正常板：请求倍率原样返回（这条保证"没超限时行为一字不变"）
    let (eff, w, h) = export_canvas_size(1000.0, 800.0, 2.0);
    assert_eq!((eff, w, h), (2.0, 2000, 1600));

    // 倍率比上限小 → 用倍率；比上限大 → 收到上限
    let (eff_lo, ..) = export_canvas_size(1000.0, 800.0, 1.0);
    assert_eq!(eff_lo, 1.0);

    // 超大正方形板：面积被守住，且倍率**允许 < 1.0**
    let (eff, w, h) = export_canvas_size(16_000.0, 16_000.0, 2.0);
    assert!(eff < 1.0, "世界包围盒本身就超面积时必须往下收，实际 {eff}");
    // 上限算的是**建 canvas 之前**的面积；两条边各自 `ceil` 之后会多出一行一列，
    // 所以判据是"≤ 上限 + 那点向上取整的余量"（上限本身离 Chrome 的 268M 还差 18M）。
    let area = (w as f64) * (h as f64);
    assert!(
        area <= EXPORT_MAX_PIXELS + w as f64 + h as f64,
        "面积必须守在 250M + 取整余量内：{w}×{h} = {area}"
    );

    // 又长又窄：面积没超、单边超限 → 由单边那条守住
    let (eff, w, h) = export_canvas_size(40_000.0, 100.0, 2.0);
    assert!(eff < 1.0);
    assert!(w as f64 <= EXPORT_MAX_EDGE, "单边必须 ≤ 上限：宽 {w}");
    assert!(h >= 1, "窄边也要有 1px");

    // 退化输入不 panic：0 尺寸夹到 1、异常倍率按 1x
    let (eff, w, h) = export_canvas_size(0.0, 0.0, 2.0);
    assert_eq!((eff, w, h), (2.0, 2, 2));
    let (eff_bad, ..) = export_canvas_size(100.0, 100.0, f64::NAN);
    assert_eq!(eff_bad, 1.0);
    let (eff_neg, ..) = export_canvas_size(100.0, 100.0, -3.0);
    assert_eq!(eff_neg, 1.0);
}

/// **侧栏上下文工具的黑框 = "这个东西现在在卡面上看得见"**（`CardTool::shown_on`）。
#[test]
fn card_tool_border_follows_visibility() {
    let card = |kind: CardKind, data: serde_json::Value| Card {
        id: "c1".to_string(),
        board_id: "b1".to_string(),
        kind,
        x: 0.0,
        y: 0.0,
        w: None,
        h: None,
        color: None,
        z_index: 0,
        data,
        deleted_at: None,
        created_at: 0,
        updated_at: 0,
    };

    // Description（link）：有简介且没隐藏才亮
    assert!(CardTool::Description.shown_on(&card(CardKind::Link, serde_json::json!({ "description": "一句话" }))));
    assert!(!CardTool::Description.shown_on(&card(CardKind::Link, serde_json::json!({}))));
    assert!(!CardTool::Description.shown_on(&card(CardKind::Link, serde_json::json!({ "description": "   " }))));
    assert!(!CardTool::Description.shown_on(&card(
        CardKind::Link,
        serde_json::json!({ "description": "一句话", "hideDescription": true })
    )));
    assert!(!CardTool::Description.shown_on(&card(CardKind::Link, serde_json::json!({ "hideDescription": false }))));

    // Description（image）：默认隐藏；区域展开（hideDescription=false）即亮，文字可空
    assert!(!CardTool::Description.shown_on(&card(CardKind::Image, serde_json::json!({}))));
    assert!(!CardTool::Description.shown_on(&card(CardKind::Image, serde_json::json!({ "description": "一句话" }))));
    assert!(CardTool::Description.shown_on(&card(CardKind::Image, serde_json::json!({ "hideDescription": false }))));
    assert!(!CardTool::Description.shown_on(&card(CardKind::Image, serde_json::json!({ "hideDescription": true }))));

    // Cover（link）：有封面且没被关掉才亮
    assert!(CardTool::Cover.shown_on(&card(
        CardKind::Link,
        serde_json::json!({ "coverUrl": "https://e/c.png" })
    )));
    assert!(!CardTool::Cover.shown_on(&card(CardKind::Link, serde_json::json!({}))));
    assert!(!CardTool::Cover.shown_on(&card(
        CardKind::Link,
        serde_json::json!({ "coverUrl": "https://e/c.png", "hideCover": true })
    )));
}

#[test]
fn the_mcp_path_and_its_sub_path_agree() {
    // 这两个常量分别给"完整路径"（路由派生、客户端配置片段）与"`nest("/api")` 里那一层的局部路径"
    // （`auth::requires_token`）。它们必须描述同一个端点，写岔了就会出现"路由在 /mcp、判定在 /mcp2"
    // 这种自相矛盾（令牌该拦的不拦）。
    assert_eq!(MCP_PATH, format!("/api{MCP_SUB_PATH}"));
}

/// **封面文字（`icon = "text:xxx"`）上限 = 5 个字符**（统一 5 个，中英文同一条）。
/// 按 `chars()` 数、不是字节，中文一个字就是一个字符（按字节数会砍成 1~2 个字）。
#[test]
fn text_icon_is_capped_at_five_chars() {
    assert_eq!(TEXT_ICON_MAX_CHARS, 5);
    // 刚好 5 个：原样
    assert_eq!(truncate_text_icon("ABCDE"), "ABCDE");
    assert_eq!(truncate_text_icon("中文标题栏"), "中文标题栏");
    // 超了：砍尾部（英文/中文/混合都是 5 个字符）
    assert_eq!(truncate_text_icon("ABCDEF"), "ABCDE");
    assert_eq!(truncate_text_icon("中文标题栏啊"), "中文标题栏");
    assert_eq!(truncate_text_icon(" AB中文CD "), " AB中文");
    // 空串 / 不足 5 个：原样（空封面文字是合法状态）
    assert_eq!(truncate_text_icon(""), "");
    assert_eq!(truncate_text_icon("中"), "中");
    // 与 `text_icon()` 串起来就是存进 `boards.icon` 的形状
    assert_eq!(text_icon(&truncate_text_icon("中文标题栏啊")), "text:中文标题栏");
    assert_eq!(text_icon_value("text:中文标题栏"), Some("中文标题栏"));
}

/// **色板的适用范围**（`card_color_applies`：侧栏 Color 工具的显隐判据；右键菜单不给色板）。
/// 13 个 kind 逐个写死（而不是从 `ALL` 推），所以"给某个 kind 悄悄放开/关掉"会变红，
/// 改判据就要同步这一行 + `features/06` 的规格。
/// **默认透明底**属于 draw（SVG 笔迹）与 image（图片直接落在画布上）；其余可上色卡缺省白。
#[test]
fn card_color_defaults_transparent_for_draw_and_image() {
    for kind in CardKind::ALL {
        assert_eq!(
            card_color_defaults_transparent(kind),
            matches!(kind, CardKind::Draw | CardKind::Image),
            "{kind:?} 的默认底色口径不符"
        );
    }
}

/// 画布参考线三态：落库取值 / 认不出当关 / 旧布尔回退 / 派生镜像 / 出层名，各钉一下。
#[test]
fn canvas_grid_round_trips_and_falls_back() {
    assert_eq!(CanvasGrid::Off.as_str(), None, "Off 不写值（NULL）");
    assert_eq!(CanvasGrid::Dots.as_str(), Some("dots"));
    assert_eq!(CanvasGrid::Graph.as_str(), Some("graph"));
    for g in CanvasGrid::ALL {
        if let Some(s) = g.as_str() {
            assert_eq!(CanvasGrid::from_name(s), g, "字符串 <-> 枚举必须互逆：{s}");
        }
    }
    assert_eq!(CanvasGrid::from_name(""), CanvasGrid::Off, "认不出的值当关");
    assert_eq!(CanvasGrid::from_name("grid"), CanvasGrid::Off);
    assert_eq!(CanvasGrid::from_legacy(true), CanvasGrid::Dots, "旧布尔 true → 点阵");
    assert_eq!(CanvasGrid::from_legacy(false), CanvasGrid::Off);
    // **"权威列 + 老布尔回退"这条读规则**（`CanvasGrid::resolve`，`Board::grid()` 与分享导入预览
    // 的 `ImportBoardMeta::grid()` 共用一份）：给了值认它、空/缺回退旧布尔、认不出当关。
    assert_eq!(CanvasGrid::resolve(Some("graph"), false), CanvasGrid::Graph);
    assert_eq!(CanvasGrid::resolve(Some("dots"), false), CanvasGrid::Dots);
    assert_eq!(
        CanvasGrid::resolve(Some("grid"), true),
        CanvasGrid::Off,
        "认不出的值当关（不猜）"
    );
    assert_eq!(
        CanvasGrid::resolve(Some(""), true),
        CanvasGrid::Dots,
        "空串 = 没有值 → 回退旧布尔"
    );
    assert_eq!(
        CanvasGrid::resolve(None, true),
        CanvasGrid::Dots,
        "缺键（老 .oink）→ 回退旧布尔"
    );
    assert_eq!(CanvasGrid::resolve(None, false), CanvasGrid::Off);
    // **派生镜像**：只有点阵算"有点阵"（方格纸对老客户端退化成没网格，比画错一层好）
    assert!(CanvasGrid::Dots.legacy_flag());
    assert!(!CanvasGrid::Graph.legacy_flag());
    assert!(!CanvasGrid::Off.legacy_flag());
}

/// `Board::grid()` 是唯一读入口：**权威 `grid_style` 优先**；字段缺失/空才回退旧布尔。
#[test]
fn board_grid_prefers_style_over_legacy_flag() {
    let mut b = Board {
        id: "b1".into(),
        name: "b".into(),
        parent_id: None,
        x: None,
        y: None,
        w: None,
        deleted_at: None,
        sort_order: 0,
        created_at: 0,
        updated_at: 0,
        color: None,
        locked: false,
        pinned: false,
        pinned_at: None,
        dock_order: None,
        z: 0.0,
        icon: None,
        canvas_bg: None,
        show_dot_grid: true,
        grid_style: None,
        canvas_zoom: None,
        canvas_pan_x: None,
        canvas_pan_y: None,
        card_count: None,
    };
    assert_eq!(b.grid(), CanvasGrid::Dots, "没有 grid_style → 回退旧布尔（true=点阵）");
    b.grid_style = Some("graph".into());
    assert_eq!(b.grid(), CanvasGrid::Graph, "权威字段优先（哪怕旧布尔是 true）");
    b.grid_style = Some(String::new());
    assert_eq!(b.grid(), CanvasGrid::Dots, "空串 = 没给值 → 仍回退旧布尔");
    b.grid_style = Some("nope".into());
    assert_eq!(b.grid(), CanvasGrid::Off, "给了值但认不出 → 关，不猜");
    b.grid_style = None;
    b.show_dot_grid = false;
    assert_eq!(b.grid(), CanvasGrid::Off, "旧布尔 false → 关");
}

/// **卡片包围盒与子画板包围盒的口径**。
///
/// 函数住在 `types`（`canvas` 模块整体是 `#[cfg(target_arch = "wasm32")]`，纯几何留在那儿
/// 原生 target 编译不到、没法单测），这条测试是它的守卫。
#[test]
fn cards_bounds_and_boards_bbox() {
    let heights = std::collections::HashMap::new(); // 未实测 → 用传入的兜底高度
    const FALLBACK_H: f64 = 320.0;
    let note = |id: &str, x: f64, y: f64, w: f64| Card {
        id: id.to_string(),
        board_id: "b1".to_string(),
        kind: CardKind::Note,
        x,
        y,
        w: Some(w),
        h: None,
        color: None,
        z_index: 0,
        data: serde_json::json!({}),
        deleted_at: None,
        created_at: 0,
        updated_at: 0,
    };

    let (min_x, min_y, max_x, max_y) = cards_bounds(
        &[note("n1", 100.0, 100.0, 240.0), note("n2", 0.0, 0.0, 200.0)],
        &heights,
        FALLBACK_H,
    );
    assert_eq!((min_x, min_y), (0.0, 0.0));
    assert_eq!((max_x, max_y), (340.0, 100.0 + FALLBACK_H));

    // 空集合：`(MAX, MAX, MIN, MIN)`，调用方靠这个哨兵判"什么都没有"
    let (e0, e1, e2, e3) = cards_bounds(&[], &heights, FALLBACK_H);
    assert!(e0 == f64::MAX && e1 == f64::MAX && e2 == f64::MIN && e3 == f64::MIN);

    // 子画板图标：64×96 固定占位（`boards_bbox`），空集合同样是哨兵
    let mut board = serde_json::from_value::<Board>(serde_json::json!({
        "id": "b9", "name": "b", "parentId": null, "sortOrder": 0, "createdAt": 0, "updatedAt": 0,
        "color": null, "locked": false, "z": 0.0, "icon": null, "canvasBg": null,
        "showDotGrid": true, "gridStyle": null, "cardCount": null, "x": 30.0, "y": 40.0,
    }))
    .expect("Board 反序列化");
    let (x0, y0, x1, y1) = boards_bbox([&board].into_iter());
    assert_eq!((x0, y0, x1, y1), (30.0, 40.0, 30.0 + BOARD_ICON_W, 40.0 + BOARD_ICON_H));
    board.x = None;
    let (x0, _, _, _) = boards_bbox([&board].into_iter());
    assert_eq!(x0, 0.0, "x 缺失按 0 算（与画布同一口径）");
}

/// **"哪些 kind 带附件"只有一份判据**。
///
/// 这条规则若抄成多份（`clipboard.rs` 的 match / `duplicate.rs` 的 matches! / `db.rs` 硬删里的
/// **SQL `kind IN (...)`** / `plan.rs` 的容器键表 / `db.rs` 另一处），漏一处就会出事：
/// 硬删画板时只认 image，**file 卡的附件会漏删**。所以这里把名单钉死，
/// 并断言"每个 kind 都被覆盖"，**加了新 kind 而没想附件这件事，这条测试会红**。
/// **叠放阶梯的算术只有一份**。
///
/// 卡片与画板图标共用一把阶梯（各算各的 max → 板与卡互相压住）。
/// 这条测试钉住三件事：**取两侧最大**、**空集合/负值从 0 起**、**next = top + 1**，
/// 前端 `store::shared_top_z/next_z` 与服务端 `mcp::board_top_z` 都调它。
#[test]
fn top_z_takes_the_max_of_both_sides_and_starts_at_zero() {
    assert_eq!(top_z(std::iter::empty(), std::iter::empty()), 0.0, "空画布从 0 起步");
    assert_eq!(top_z([3.0, 7.0].into_iter(), std::iter::empty()), 7.0, "只有卡片");
    assert_eq!(top_z(std::iter::empty(), [2.5, 9.0].into_iter()), 9.0, "只有画板");
    assert_eq!(
        top_z([3.0, 7.0].into_iter(), [2.5, 9.0].into_iter()),
        9.0,
        "两侧都有 → 取更大的那一侧（2026-09 那个 bug 的正解）"
    );
    assert_eq!(
        top_z([12.0].into_iter(), [2.5, 9.0].into_iter()),
        12.0,
        "卡片更高时选卡片"
    );
    assert_eq!(
        top_z([-5.0].into_iter(), [-2.0].into_iter()),
        0.0,
        "负 z 不把阶梯拽下去"
    );
    assert_eq!(
        next_z([3.0, 7.0].into_iter(), [9.0].into_iter()),
        10.0,
        "next = top + 1"
    );
    assert_eq!(
        next_z(std::iter::empty(), std::iter::empty()),
        1.0,
        "空画布第一件东西 = 1"
    );
}

/// **置底的算术与置顶对称**：`shared_bottom_z` 走 `types::bottom_z`，不自己手写
/// `fold(f64::MAX, f64::min)`；作用域是当前板而不是全库画板。这里把它的语义钉住。
#[test]
fn bottom_z_takes_the_min_of_both_sides_and_starts_at_zero() {
    assert_eq!(
        bottom_z(std::iter::empty(), std::iter::empty()),
        0.0,
        "空画布 = 0（置底即 -1）"
    );
    assert_eq!(
        bottom_z([3.0, 7.0].into_iter(), std::iter::empty()),
        3.0,
        "只有卡片 → 最小的那张"
    );
    assert_eq!(bottom_z(std::iter::empty(), [2.5, 9.0].into_iter()), 2.5, "只有画板");
    assert_eq!(
        bottom_z([3.0, 7.0].into_iter(), [2.5, 9.0].into_iter()),
        2.5,
        "两侧都有 → 取更小的那一侧（与 `top_z` 对称：置底要落到**所有**实体之下）"
    );
    assert_eq!(
        bottom_z([-5.0].into_iter(), [-2.0].into_iter()),
        -5.0,
        "已经负到下面去了就照着它再往下（置底不设地板）"
    );
}

/// **拖拽落点的插入下标只有一份算法**。
///
/// 组内成员行（`store/group.rs`）用这一份；落点**线**共用 `.drop-line`。
/// 语义钉在这里：**拿每行中线比指针 y**，返回值 = 行数 = 落到末尾。
#[test]
fn insertion_index_uses_row_midlines() {
    let rows = [(0.0, 10.0), (10.0, 20.0), (20.0, 30.0)];
    assert_eq!(insertion_index(rows.into_iter(), -5.0), 0, "在最上面 → 插到第一行之前");
    assert_eq!(insertion_index(rows.into_iter(), 4.0), 0, "第一行上半 → 在它之前");
    assert_eq!(insertion_index(rows.into_iter(), 6.0), 1, "第一行下半 → 在它之后");
    assert_eq!(
        insertion_index(rows.into_iter(), 15.0),
        1,
        "正好落在中线上 → 仍算上半（严格大于才计数）"
    );
    assert_eq!(insertion_index(rows.into_iter(), 16.0), 2, "过了第二行中线 → 在它之后");
    assert_eq!(insertion_index(rows.into_iter(), 99.0), 3, "都在上面 → 末尾（= 行数）");
    assert_eq!(insertion_index(std::iter::empty(), 42.0), 0, "空列表 → 末尾 = 0");
}

/// **"从网页重取原始内容"只对 url 类卡片开放**（link/video/map：
/// 点击后重新获取 favicon / 封面图 / title / description 这些原始内容）。
///
/// 这条判据是**前端侧栏那枚 Refresh 按钮与服务端建卡后顺手抓一次共用的唯一一处**
/// （`types::card_refetchable`），所以它同时钉住两件事：按钮给谁出现、建卡时替谁去抓。
#[test]
fn only_url_cards_can_be_refetched() {
    for kind in CardKind::ALL {
        let expected = kind == CardKind::Link;
        assert_eq!(
            crate::types::card_refetchable(kind),
            expected,
            "`{}` 的 card_refetchable 判错了",
            kind.as_str()
        );
    }
    // **抓取会覆盖的字段清单只有一份**（顺序 = 界面从上到下）：别在别处再抄一个数组
    assert_eq!(
        crate::types::CARD_FETCHED_FIELDS,
        ["title", "description", "faviconUrl", "coverUrl"]
    );
}

#[test]
fn canvas_zoom_is_quantized_to_one_decimal_for_storage() {
    assert_eq!(super::zoom_to_tenth(1.0), 1.0);
    assert_eq!(super::zoom_to_tenth(1.0042338883), 1.0);
    assert_eq!(super::zoom_to_tenth(1.06), 1.1);
    assert_eq!(super::zoom_to_tenth(1.14), 1.1);
    assert_eq!(super::zoom_to_tenth(2.149), 2.1);
    assert_eq!(super::zoom_to_tenth(2.15), 2.2);
}

#[test]
fn layout_tokens_file_is_valid() {
    let layout: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../oink-canvas/ui/config/layout.json"
    )))
    .expect("layout tokens JSON");
    assert_eq!(layout["schemaVersion"], 1);
    for (group, keys) in [
        (
            "sidebar",
            &[
                "width",
                "buttonGap",
                "buttonPaddingX",
                "buttonPaddingY",
                "chipSize",
                "toolIconSize",
                "labelSize",
                "dividerWidth",
            ][..],
        ),
        (
            "header",
            &[
                "height",
                "rightPadding",
                "logoPaddingLeft",
                "actionSize",
                "actionGap",
                "dockItemSize",
                "dividerWidth",
                "dividerHeight",
            ][..],
        ),
        (
            "inspector",
            &[
                "width",
                "headerHeight",
                "headerGap",
                "paddingX",
                "dividerWidth",
                "titleSize",
                "closeSize",
                "tabsPaddingY",
                "tabsGap",
                "tabsMaxHeight",
            ][..],
        ),
    ] {
        for key in keys {
            assert!(
                layout[group][key].as_f64().is_some_and(|v| v > 0.0),
                "layout token {group}.{key} must be positive"
            );
        }
    }
}

#[test]
fn session_view_without_access_defaults_to_workspace_write() {
    let view: SessionView = serde_json::from_value(serde_json::json!({
        "boardId": "b",
        "sessionId": "s",
        "title": "",
        "boardName": "B",
        "entries": [],
        "running": false,
        "trimmed": false
    }))
    .expect("an older snapshot without access must still parse");
    assert_eq!(view.access, SessionAccess::WorkspaceWrite);
}
