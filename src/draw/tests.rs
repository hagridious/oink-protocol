//! 绘制区工具的纯函数单测；与 `style/tailwind.css` 的耦合闸门在 canvas `ui/src/style_tests.rs`。

use super::*;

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
