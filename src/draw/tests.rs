//! 绘制区工具的单元测试：`color_hex` 与 `@theme` 最终值一致、`with_alpha` 认浏览器色值。

use super::*;

/// `@theme` 里某个 token 的色值（`--color-<token>: <值>;`），并沿 `var(--color-*)` 别名链
/// 解析到最终具体色值；Phase 2 起语义 token 指向原色，不能再要求第一层就是 hex。
fn theme_value(css: &str, token: &str) -> Option<String> {
    let mut token = token.to_string();
    for _ in 0..8 {
        let needle = format!("--color-{token}:");
        let mut found = None;
        for line in css.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix(&needle) {
                let v = rest.split(';').next()?.trim();
                let v = v.split("/*").next()?.trim();
                if !v.is_empty() {
                    found = Some(v.to_ascii_lowercase());
                    break;
                }
            }
        }
        let value = found?;
        if let Some(inner) = value.strip_prefix("var(--color-").and_then(|s| s.strip_suffix(')')) {
            token = inner.to_string();
            continue;
        }
        return Some(value);
    }
    None
}

/// **约束 8 的闸门**：`color_hex` 是"没有 CSS 变量环境"（导出 SVG / 分享容器）时的具体色值，
/// 与 `oink-canvas/ui/style/tailwind.css` 的 `@theme` 最终值必须一致（夹具是 `tests/fixtures/tailwind.css`）；这两处各写一遍，改一边忘另一边
/// 只会静默产出偏色的导出图，所以由这条用例盯着。
#[test]
fn color_hex_matches_theme_tokens_verbatim() {
    let css = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/tailwind.css"));
    for token in STROKE_COLORS {
        // 色板里的「白 / 浅灰」没有同名 --color-*，分别落在 surface / 原色 token。
        let token_name = match token {
            "white" => "oink-white",
            "light-gray" => "oink-gray-100",
            _ => token,
        };
        let Some(themed) = theme_value(css, token_name) else {
            panic!("--color-{token_name} is missing from @theme (the palette and the token table have drifted apart)");
        };
        assert_eq!(
            color_hex(token),
            themed,
            "color_hex(\"{token}\") 与 @theme 的 --color-{token_name} 不一致"
        );
    }
    // 未知 token 的兜底 = 正文深色，也必须与 token 同值
    assert_eq!(color_hex("nope"), "#1e2939".to_string());
}

/// 选中光晕（画布黑 token `resolve_color("ink") 15%`）走 `with_alpha`：浏览器从 `--color-*` 读回来的就是 `#rrggbb`
/// （自定义属性不做色彩计算），短写与 `rgb()` 也要认；**认不出必须原样返回**
/// （退回不透明，而不是画成透明或别的颜色）。
#[test]
fn with_alpha_parses_real_browser_color_formats() {
    assert_eq!(with_alpha("#1f2328", 0.15), "rgba(31,35,40,0.15)");
    assert_eq!(with_alpha("#abc", 0.5), "rgba(170,187,204,0.5)");
    assert_eq!(with_alpha("rgb(31, 35, 40)", 0.2), "rgba(31,35,40,0.2)");
    assert_eq!(with_alpha("  #1f2328  ", 0.15), "rgba(31,35,40,0.15)");
    // 认不出的形态一律原样返回（canvas 自己解析，或退回不透明）
    for odd in [
        "oklab(0.25 0 0)",
        "red",
        "var(--text-body)",
        "#12",
        "#zzzzzz",
        "rgb(1,2)",
    ] {
        assert_eq!(with_alpha(odd, 0.15), odd, "{odd} 不应被改写");
    }
}
