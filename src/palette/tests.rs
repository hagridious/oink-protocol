//! `src/palette.rs` 的**视觉闸门**单测：把每一列 class / CSS 字符串逐字钉住。
//!
//! 表改了（或 class 拼错、字母表口径被"顺手统一"）→ 这里变红，逼你同时确认 `docs/contract/tokens/`
//! 的颜色 token 表与五个消费点。原生 target 跑：`cargo test --lib palette`。

use super::*;

/// 唯一表的逐字期望：`(card_token, canvas_token, card_class, menu_class, canvas_menu_class,
/// canvas_css, dark)`，顺序 = 菜单 DOM 顺序。
const EXPECTED: [(&str, &str, &str, &str, &str, &str, bool); 12] = [
    // 透明 / Surface / 黑 / 浅灰 / 灰 / zinc-500 / zinc-700 / 红 / 绿 / 蓝 / 黄 / 默认
    (
        "transparent",
        "transparent",
        "bg-transparent",
        "swatch-checker",
        "swatch-checker",
        "transparent",
        false,
    ),
    (
        "white",
        "white",
        "bg-surface",
        "bg-surface",
        "bg-surface",
        "var(--surface-background)",
        false,
    ),
    (
        "black",
        "ink",
        "bg-black",
        "bg-black",
        "bg-black",
        "var(--color-black)",
        true,
    ),
    (
        "light-gray",
        "light-gray",
        "bg-oink-gray-100",
        "bg-oink-gray-100",
        "bg-oink-gray-100",
        "#f3f4f6",
        false,
    ),
    (
        "gray",
        "gray",
        "bg-gray",
        "bg-gray",
        "bg-gray",
        "var(--color-gray)",
        false,
    ),
    (
        "zinc-500",
        "zinc-500",
        "bg-oink-zinc-500",
        "bg-oink-zinc-500",
        "bg-oink-zinc-500",
        "#71717a",
        true,
    ),
    (
        "zinc-700",
        "zinc-700",
        "bg-oink-zinc-700",
        "bg-oink-zinc-700",
        "bg-oink-zinc-700",
        "#3f3f46",
        true,
    ),
    ("red", "red", "bg-red", "bg-red", "bg-red", "var(--color-red)", false),
    (
        "green",
        "green",
        "bg-green",
        "bg-green",
        "bg-green",
        "var(--color-green)",
        false,
    ),
    (
        "blue",
        "blue",
        "bg-blue",
        "bg-blue",
        "bg-blue",
        "var(--color-blue)",
        false,
    ),
    (
        "yellow",
        "yellow",
        "bg-yellow",
        "bg-yellow",
        "bg-yellow",
        "var(--color-yellow)",
        false,
    ),
    (
        "default",
        "default",
        "swatch-default",
        "swatch-default",
        "swatch-default",
        "",
        false,
    ),
];

/// 逐行逐列钉住：任何一列改了都会在这一条里报出具体位置。
#[test]
fn swatch_table_is_pinned_verbatim() {
    assert_eq!(
        SWATCHES.len(),
        EXPECTED.len(),
        "色板项数必须恒为 12（透明/Surface/黑/浅灰/灰/zinc-500/zinc-700/四色/默认），侧栏 6 列 × 2 行；"
    );
    for (i, (sw, e)) in SWATCHES.iter().zip(EXPECTED.iter()).enumerate() {
        assert_eq!(
            (
                sw.card_token,
                sw.canvas_token,
                sw.card_class,
                sw.menu_class,
                sw.canvas_menu_class,
                sw.canvas_css,
                sw.dark
            ),
            (e.0, e.1, e.2, e.3, e.4, e.5, e.6),
            "第 {i} 行色板与钉住的字符串不一致"
        );
        assert_eq!(sw.is_default(), e.0 == "default", "第 {i} 行 default 标记不一致");
    }
}

#[test]
fn legacy_card_tokens_are_gone_and_draw_keeps_11_colors() {
    for token in ["orange", "purple", "teal", "cyan", "pink", "mint", "lime", "gold"] {
        assert!(by_card_token(token).is_none(), "{token} 不再兼容");
        assert!(!is_writable_color(token), "{token} 不再允许新写入");
    }
    assert!(is_writable_color("zinc-500"));
    assert!(!is_writable_color("default"), "默认格不是颜色 token");
    let draw = draw_swatches();
    assert_eq!(draw.len(), 11, "绘画笔迹仍是独立 11 色");
    assert_eq!(draw.first().map(|s| s.card_token), Some("white"));
    assert_eq!(draw.last().map(|s| s.card_token), Some("teal"));
}

/// 「浅灰」是 12 个固定色之一，始终固定为固定灰；新板的默认画布是 NULL，
/// 走 `--canvas-background`，不能靠改这一格来跟随主题。
#[test]
fn light_gray_canvas_swatch_stays_fixed() {
    let sw = by_canvas_token("light-gray").expect("浅灰必须在画布色板表里");
    assert_eq!(sw.a11y_key, "color.lightGray");
    assert_eq!(sw.canvas_css, "#f3f4f6");
    assert_eq!(sw.canvas_menu_class, "bg-oink-gray-100");
    assert_eq!(sw.card_class, "bg-oink-gray-100");
}

/// **刻意差异**：卡片黑 = `black` / 画布黑 = `ink`；「白」两边同是 `bg-surface`
/// （画布白块不自带 `border`，只靠 `.canvas-swatch--empty` 的 1px 外环，
/// 否则 border 1px + 外环 1px = 视觉 2px）。
#[test]
fn deliberate_card_vs_canvas_differences_are_kept() {
    let black = by_card_token("black").expect("黑块必须按卡片 token `black` 查到");
    assert_eq!(
        black.canvas_token, "ink",
        "画布黑是 `ink`，改成 `black` 会让存量画布底色失效"
    );
    assert_ne!(black.card_token, black.canvas_token, "卡片黑与画布黑的 token 刻意不同");

    let white = by_canvas_token("white").expect("白块必须按画布 token `white` 查到");
    assert_eq!(
        white.card_class, "bg-surface",
        "卡片白 = 真白（`--surface-background`）"
    );
    assert_eq!(
        white.canvas_menu_class, "bg-surface",
        "画布白块也走 `bg-surface` + `--empty` 1px 外环；不要再叠 border（会变 2px）"
    );
    assert_eq!(white.card_class, white.canvas_menu_class);

    // **透明 ≠ 白**：透明那格没有 `bg-*` 颜色，
    // 面板里画棋盘格；白那格是真白。两者 token / class / CSS 值全不同。
    let clear = by_card_token(TRANSPARENT_TOKEN).expect("透明那一格必须在表里");
    assert!(
        clear.is_transparent(),
        "`is_transparent` 是「画棋盘 / 真的不填色」的唯一判据"
    );
    assert_eq!(clear.card_class, "bg-transparent", "透明 = 真的不填色");
    assert_eq!(clear.menu_class, "swatch-checker", "面板那格画小棋盘格");
    assert_eq!(clear.canvas_css, "transparent");
    assert_ne!(clear.card_token, white.card_token);
    assert_ne!(clear.card_class, white.card_class);
    assert!(!white.is_transparent());
}

/// **侧栏 Color 按钮里那枚小色块**（`swatch_fill`）：
/// 与色板面板里被圈住的那一枚**同口径**，已设的颜色取表里的 CSS 列；没设过按目标的缺省色
/// 「白」画一块白（按钮底下是灰板，透明会被看成"没有色块"）。
#[test]
fn swatch_fill_follows_the_setting() {
    for (token, css) in [
        ("black", "var(--color-black)"),
        ("gray", "var(--color-gray)"),
        ("red", "var(--color-red)"),
        ("blue", "var(--color-blue)"),
    ] {
        assert_eq!(swatch_fill(Some(token), "gray"), css, "已设的 {token} 应取表里那一列");
    }
    assert_eq!(
        swatch_fill(None, "gray"),
        "var(--color-gray)",
        "显式 default_token=gray 时取灰（画板缺省另走 board_cover_fill）"
    );
    assert_eq!(
        swatch_fill(None, "white"),
        "var(--surface-background)",
        "卡片没设过 = 缺省白卡（色板里圈「白」那一格）"
    );
    assert_eq!(
        swatch_fill(Some("transparent"), "gray"),
        "transparent",
        "透明那一格 = **真的不填色**（按钮里靠 `checker` 开关画棋盘，不靠这个字符串）"
    );
    assert_eq!(swatch_fill(Some(TRANSPARENT_TOKEN), "white"), "transparent");
    assert_eq!(
        swatch_fill(Some("white"), "gray"),
        "var(--surface-background)",
        "白 = `--surface-background`（真白，不再是「透明假装白」）"
    );
    assert_eq!(
        swatch_fill(Some("mint"), "black"),
        "var(--surface-background)",
        "未知值也兜底白块"
    );
}

/// card_token / canvas_token 必须两两唯一（查表 `find` 靠它；重复会让高亮错块）。
#[test]
fn tokens_are_unique() {
    // 用迭代器而不是下标：clippy 的 `needless_range_loop` 会挑后者，而这种"两两配对"用
    // `enumerate` + `skip` 表达得更直白（也不需要再写 `SWATCHES[i]` 三次）。
    for (i, a) in SWATCHES.iter().enumerate() {
        for b in SWATCHES.iter().skip(i + 1) {
            assert_ne!(a.card_token, b.card_token, "card_token 重复");
            assert_ne!(a.canvas_token, b.canvas_token, "canvas_token 重复");
            assert_ne!(a.canvas_css, b.canvas_css, "canvas_css 重复");
        }
    }
}

/// 只有黑是深色底（卡片切白字 / sidebar 反白都只认它）。
#[test]
fn dark_swatches_are_black_and_the_two_zincs() {
    for sw in &SWATCHES {
        let want = matches!(sw.card_token, "black" | "zinc-500" | "zinc-700");
        assert_eq!(sw.dark, want, "{} 的 dark 标记不对", sw.card_token);
    }
    assert!(is_dark_card(&Some("black".to_string())));
    assert!(is_dark_card(&Some("zinc-500".to_string())));
    assert!(is_dark_card(&Some("zinc-700".to_string())));
    for t in ["transparent", "white", "ink", "gray", "purple", "mint"] {
        assert!(!is_dark_card(&Some(t.to_string())), "{t} 不该判成深色卡");
    }
    assert!(!is_dark_card(&None));
}

/// **约束 8 闸门**：表里用到的每个 `--color-*` token 都必须真的在 `oink-canvas/ui/style/tailwind.css` 的
/// `@theme` 里定义（token 改名而表没跟上 = 色块变空；`transparent` 是 Tailwind 内建，跳过）。
#[test]
fn every_color_token_exists_in_theme() {
    let css = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/tailwind.css"));
    for sw in &SWATCHES {
        if sw.is_default() {
            for class in [sw.card_class, sw.menu_class, sw.canvas_menu_class] {
                assert_eq!(class, "swatch-default");
            }
            assert!(
                css.contains(".swatch-default"),
                "`.swatch-default` 没在 tailwind.css 里定义"
            );
            continue;
        }
        for class in [sw.card_class, sw.menu_class, sw.canvas_menu_class] {
            // 「透明」那格：**卡片底色是"真的不填色"**（`bg-transparent`），**面板那两格画棋盘格**
            // （`.swatch-checker`，样式表里必须有这个类），它故意没有 `bg-*` 颜色。
            if sw.is_transparent() {
                let is_menu = class.contains("swatch-checker");
                if is_menu {
                    assert!(
                        css.contains(".swatch-checker"),
                        "`.swatch-checker` 没在 tailwind.css 里定义"
                    );
                } else {
                    assert_eq!(class, "bg-transparent", "透明那格的卡片底色必须是「不填色」");
                }
                continue;
            }
            let token = class
                .split_whitespace()
                .find_map(|w| w.strip_prefix("bg-"))
                .unwrap_or_else(|| panic!("{class:?} holds no bg-* colour utility"));
            if token == "transparent" {
                continue;
            }
            if token == "surface" {
                assert!(
                    css.contains("--surface-background:"),
                    "class {class:?} 的 bg-surface 在 @theme 找不到 --surface-background"
                );
                continue;
            }
            assert!(
                css.contains(&format!("--color-{token}:")),
                "class {class:?} 的 bg-{token} 在 @theme 找不到 --color-{token}"
            );
        }
        if let Some(rest) = sw.canvas_css.strip_prefix("var(--color-") {
            let token = rest.strip_suffix(')').expect("canvas_css 的 var() 未闭合");
            assert!(
                css.contains(&format!("--color-{token}:")),
                "canvas_css 的 --color-{token} 在 @theme 找不到"
            );
        }
    }
}

/// **自定义色（`#rrggbb`）**：判据 / 规范化 / 亮度反色 / 两个消费点的取值。
/// 这套是 native 单测（纯字符串与算术），守住"只认 6 位十六进制"这条窄契约。
#[test]
fn custom_hex_is_narrow_and_normalised() {
    // 合法：大小写都认（存的时候统一小写）
    assert!(is_custom_hex("#aabbcc"));
    assert!(is_custom_hex("#AABBCC"));
    assert_eq!(normalize_custom_hex("#AABBCC").as_deref(), Some("#aabbcc"));
    assert_eq!(normalize_custom_hex("  #0f0f0f ").as_deref(), Some("#0f0f0f"));
    // 不合法：长度不对 / 缺 # / 出现了非十六进制字符 / 函数式颜色 / 色板 token
    for bad in ["#abc", "#aabbccdd", "aabbcc", "#aabbcg", "red", "", "#", "rgb(1,2,3)"] {
        assert!(!is_custom_hex(bad), "{bad:?} 不该被当成自定义色");
        assert_eq!(normalize_custom_hex(bad), None, "{bad:?} 不该被规范化通过");
    }
}

/// **文字反色按亮度**：暗色配白字、亮色配正文色字，阈值两侧各取一个典型值。
/// token 仍走表里的 `dark` 列（人工挑的），这里只钉自定义色那条路。
#[test]
fn custom_hex_flips_text_by_luminance() {
    for dark in ["#000000", "#1f2328", "#123456", "#5b1a1a"] {
        assert!(prefers_light_text(dark), "{dark} 是深色，该配白字");
    }
    for light in ["#ffffff", "#f3c6dd", "#ffe066", "#bcd6f0", "#c8c8c8"] {
        assert!(!prefers_light_text(light), "{light} 是浅/中色，该配正文色字");
    }
    // 中灰 `#808080` 正好压在交叉点上：与白字 3.94:1、与正文色字 3.99:1（几乎相等），
    // 阈值 0.22 落在它下方 → 判给白字。**这是有意为之的边界**，不把它的归属当产品承诺。
    assert!(prefers_light_text("#808080"));
    assert!(!prefers_light_text("banana"), "解析不了的值不切白字");
    // 与 `is_dark_card` 接线：自定义色走亮度、token 走表
    assert!(is_dark_card(&Some("#000000".to_string())));
    assert!(!is_dark_card(&Some("#ffffff".to_string())));
    assert!(is_dark_card(&Some("black".to_string())));
    assert!(!is_dark_card(&None));
}

/// **画布底色的深色判据**（`is_dark_canvas`）：与卡片同一件事、**另一列**，黑在画布列叫 `"ink"`
/// （在卡片列才叫 `"black"`），两列都要认；自定义色按亮度。
/// 判据若只认 token 字面值（`== Some("black")` / `== Some("ink")`），**自定义深色会一律漏判**，
/// 这条把它钉死。
#[test]
fn dark_judgement_covers_both_columns_and_custom_hexes() {
    // 画布列：`"ink"` = 黑（深）；**色板里其余 token 全是浅色**，判据直接跟着表走，
    // 免得再加一格时漏掉这里（退出色板的存量 token 另列，它们仍要能被读/渲染）
    assert!(is_dark_canvas(&Some("ink".to_string())));
    for sw in SWATCHES.iter() {
        assert_eq!(
            is_dark_canvas(&Some(sw.canvas_token.to_string())),
            sw.dark,
            "画布 token {} 的深浅必须与表里的 dark 列一致",
            sw.canvas_token
        );
    }
    for t in [
        "transparent",
        "gray",
        "light-gray",
        "white",
        "red",
        "yellow",
        "green",
        "cyan",
        "blue",
        "purple",
        "pink",
    ] {
        assert!(!is_dark_canvas(&Some(t.to_string())), "画布 token {t} 不该判成深色");
    }
    assert!(!is_dark_canvas(&None), "没设底色 = 默认浅底");
    // 自定义色按亮度（同一阈值 0.22）
    assert!(is_dark_canvas(&Some("#3b2a6b".to_string())));
    assert!(!is_dark_canvas(&Some("#ffd166".to_string())));
    // 卡片列那条同样认自己的 token 与自定义色（两条判据同源、只差列）
    assert!(is_dark_card(&Some("#3b2a6b".to_string())));
    assert!(!is_dark_card(&Some("#ffd166".to_string())));
}

/// **颜色目标的口径只有一处**（`ColorKind`：默认哪一枚 + 白块写什么），侧栏面板、工具栏按钮色块
/// 都读它；右键菜单没有颜色入口（入口唯一在左侧工具栏）。这条把四种目标钉死。
///
/// group 的颜色目标是**内容区（成员区）底色**，
/// 缺省 = `.group-body` 自己的 `--sidebar-background` 灰，它就是色板里的「浅灰」→ `default_token` =
/// **`light-gray`**；「白」写显式 `"white"`（body 透明 → 露出 `.group-card` 的白底 = 白，见
/// `palette::group_body_css`）。
#[test]
fn board_cover_fill_uses_the_real_default_not_the_palette_gray() {
    use crate::palette::{board_cover_fill, swatch_fill};
    assert_eq!(board_cover_fill(None), "var(--board-cover-background-default)");
    assert_eq!(board_cover_fill(Some("gray")), swatch_fill(Some("gray"), "gray"));
    assert_ne!(
        board_cover_fill(None),
        board_cover_fill(Some("gray")),
        "画板缺省底 #d1d5dc 与色板深灰 #d4d4d4 不是同一个值"
    );
}

#[test]
fn color_kind_defaults_are_pinned_in_one_place() {
    use crate::palette::ColorKind;
    // 画板 = 缺省封面底色不在色板里（不圈任何格）；group 内容区 = 缺省浅灰（**就是**色板里那格）；
    // 普通卡片 = 缺省白卡（圈「白」那一格）
    assert_eq!(ColorKind::Board.default_token(), "");
    assert_eq!(ColorKind::GroupBody.default_token(), "light-gray");
    assert_eq!(ColorKind::Card.default_token(), "white");
    assert_eq!(
        ColorKind::TransparentCard.default_token(),
        crate::palette::TRANSPARENT_TOKEN,
        "draw / image 的缺省底色是真透明"
    );
    // 白块语义：画板 / group 内容区 / 透明卡写显式 `"white"`（真白，不用 transparent 假装白）；
    // 普通卡片 = 清空（`None` 就是白卡）
    assert_eq!(ColorKind::Board.white_token(), Some("white"));
    assert_eq!(ColorKind::GroupBody.white_token(), Some("white"));
    assert_eq!(ColorKind::Card.white_token(), None);
    assert_eq!(
        ColorKind::TransparentCard.white_token(),
        Some("white"),
        "透明卡没有 `None=白` 的语义，选白必须写显式 token"
    );
}

/// **两个消费点的取值**：卡片底色的内联覆盖（token/未知值给 `None`，只自定义色给值）
/// 与 Color 按钮里那枚小色块的填充（自定义色原样、token 仍走 `var(--color-*)`）。
#[test]
fn custom_hex_flows_to_bg_override_and_button_swatch() {
    let custom = Some("#aabbcc".to_string());
    assert_eq!(custom_bg(&custom).as_deref(), Some("#aabbcc"));
    assert_eq!(
        custom_bg(&Some("red".to_string())),
        None,
        "token 不该走内联（底色由 class 给）"
    );
    assert_eq!(custom_bg(&Some("white".to_string())), None, "存量值也不走");
    assert_eq!(custom_bg(&None), None);

    assert_eq!(swatch_fill(Some("#AABBCC"), "transparent"), "#aabbcc");
    assert_eq!(swatch_fill(Some("red"), "transparent"), "var(--color-red)");
    assert_eq!(
        swatch_fill(None, "transparent"),
        "transparent",
        "缺省就是「透明」那一格 = 真的没有填充"
    );
    assert_eq!(swatch_fill(None, "white"), "var(--surface-background)");
    assert_eq!(swatch_fill(None, "gray"), "var(--color-gray)");
}

/// **group 内容区底色在"按钮那枚小色块"上的口径**，缺省必须画**内容区
/// 实际的缺省底**，不能走 [`swatch_fill`] 的空串兜底（那会画成一块白，见 `ColorKind::GroupBody`）。
///
/// 三条 class 口径（body / 缺口补丁 / 文字色，`palette::group_body_css` + `oink-canvas/ui/src/cards/mod.rs` 的 `tinted_class`）
/// **不住在纯模块里**（只有 wasm 目标编译）→ 它们的判据在
/// `scripts/e2e/scenarios/group-body-color.mjs` 里按**渲染出来的背景色**验，不在这里抄一遍。
#[test]
fn prefers_light_text_accepts_short_hex_and_rgb() {
    assert!(prefers_light_text("#000"));
    assert!(prefers_light_text("#000000"));
    assert!(prefers_light_text("rgb(0, 0, 0)"));
    assert!(prefers_light_text("rgb(30, 41, 57)"));
    assert!(!prefers_light_text("#fff"));
    assert!(!prefers_light_text("rgb(243, 244, 246)"));
    assert!(!prefers_light_text("white"));
}

#[test]
fn group_body_button_swatch_falls_back_to_the_real_default() {
    assert_eq!(crate::palette::group_body_fill(None), "var(--color-oink-gray-100)");
    assert_eq!(
        crate::palette::group_body_fill(Some("transparent")),
        "transparent",
        "透明 = 真的不填色（按钮里同样靠 checker 画棋盘）"
    );
    assert_eq!(
        crate::palette::group_body_fill(Some("white")),
        "var(--surface-background)"
    );
    assert_eq!(
        crate::palette::group_body_fill(Some("light-gray")),
        "var(--color-oink-gray-100)"
    );
    assert_eq!(crate::palette::group_body_fill(Some("red")), "var(--color-red)");
    assert_eq!(crate::palette::group_body_fill(Some("#AABBCC")), "#aabbcc");
}

/// **写入口判据**（REST / MCP 三处共用）：色板 token（卡片列或画布列）或自定义色；
/// 存量旧值与没见过的名字都不收，它们是"读得回来"的老数据，不是可写的取值。
#[test]
fn writable_colour_accepts_palette_and_hex_only() {
    for sw in SWATCHES.iter().filter(|sw| !sw.is_default()) {
        assert!(is_writable_color(sw.card_token), "{} 该可写", sw.card_token);
        assert!(is_writable_color(sw.canvas_token), "{} 该可写", sw.canvas_token);
    }
    assert!(!is_writable_color("default"), "默认格不是颜色 token");
    assert!(is_writable_color("#aabbcc"));
    assert!(is_writable_color("#AABBCC"), "大小写都收（存的时候统一小写）");
    for bad in ["cyan", "pink", "amber", "mint", "banana", "#abc", ""] {
        assert!(!is_writable_color(bad), "{bad:?} 不该可写");
    }
}

#[test]
fn divider_mix_is_85_15_and_picks_black_or_white_by_background() {
    assert_eq!(
        divider_line_mix("var(--surface-background)", false),
        "color-mix(in oklab, var(--surface-background) 85%, black)"
    );
    assert_eq!(
        divider_line_mix("var(--surface-background)", true),
        "color-mix(in oklab, var(--surface-background) 85%, white)"
    );
    assert_eq!(
        divider_line_mix_for_background("#ffffff"),
        "color-mix(in oklab, #ffffff 85%, black)"
    );
    assert_eq!(
        divider_line_mix_for_background("#18181b"),
        "color-mix(in oklab, #18181b 85%, white)"
    );
}

#[test]
fn canvas_line_mix_is_the_single_formula_for_graph_and_sidebar() {
    assert_eq!(
        canvas_line_mix("var(--sidebar-background)", false, 6),
        "color-mix(in oklab, var(--sidebar-background) 94%, black)"
    );
    assert_eq!(
        canvas_line_mix("var(--sidebar-background)", false, 10),
        "color-mix(in oklab, var(--sidebar-background) 90%, black)"
    );
    assert_eq!(
        canvas_line_mix("var(--border-color-strong)", true, 6),
        "color-mix(in oklab, var(--border-color-strong) 94%, white)"
    );
    assert_eq!(
        canvas_line_mix("transparent", false, 10),
        "color-mix(in oklab, var(--canvas-background) 90%, black)"
    );
    assert_eq!(
        canvas_line_mix("var(--color-black)", true, 10),
        "color-mix(in oklab, var(--fill-color-dark) 90%, white)"
    );
}
