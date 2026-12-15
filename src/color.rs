//! **颜色数学**（纯逻辑，无 DOM / 无 leptos）：HSV <-> RGB <-> `#rrggbb` 的换算 + 输入宽容处理。
//!
//! 为什么单独成模块：**取色器**（`oink-canvas/ui/src/color_picker.rs`，wasm-only 的组件）要用这套算术，而这些换算
//! 本身是纯函数，按本仓的口径（"纯逻辑住能在原生跑单测的地方"）放这里，组件只调它。
//!
//! 模型 = **HSV**（色相 0-360 / 饱和度 0-1 / 明度 0-1），与 macOS 取色器、Photoshop、社区标准
//! 实现（`react-colorful` 等）同一个：它和"先挑色相、再在方块里挑浓淡"这套交互一一对应。
//!
//! 写法口径与色板共用一条：[`crate::palette::is_custom_hex`]（`#` + 6 位十六进制），
//! 输出**一律小写**（与 `palette::normalize_custom_hex` 一致，存进库的就是这个）。

/// HSV → RGB（`h` 任意角度、内部取模；`s`/`v` 期望 0..1，越界会被夹住）。标准六扇区算法。
pub fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let (h, s, v) = (h.rem_euclid(360.0), s.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let to8 = |f: f64| ((f + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    (to8(r), to8(g), to8(b))
}

/// RGB → HSV（`h` 0..360、`s`/`v` 0..1）。灰阶（`max == min`）的色相规定为 0。
pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let (rf, gf, bf) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == rf {
        60.0 * (((gf - bf) / d) % 6.0)
    } else if max == gf {
        60.0 * ((bf - rf) / d + 2.0)
    } else {
        60.0 * ((rf - gf) / d + 4.0)
    };
    (
        if h < 0.0 { h + 360.0 } else { h },
        if max == 0.0 { 0.0 } else { d / max },
        max,
    )
}

/// `#rrggbb` → HSV；写法不合法 → `None`（判据复用色板那一条，不另立规矩）。
pub fn hex_to_hsv(hex: &str) -> Option<(f64, f64, f64)> {
    if !crate::palette::is_custom_hex(hex) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[1 + i * 2..3 + i * 2], 16).ok();
    Some(rgb_to_hsv(byte(0)?, byte(1)?, byte(2)?))
}

/// HSV → `#rrggbb`（**小写**）。
pub fn hsv_to_hex(h: f64, s: f64, v: f64) -> String {
    let (r, g, b) = hsv_to_rgb(h, s, v);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// **SV 方块动态那层**要的 CSS 值 = 该色相下最饱和最亮的颜色（等价 `hsl(H 100% 50%)`）。
pub fn hue_css(h: f64) -> String {
    hsv_to_hex(h, 1.0, 1.0)
}

/// 输入框的**宽容处理**：去掉 `#`、只留十六进制、最多 6 位（粘 `#AABBCC` 也能直接用）。
pub fn sanitize_hex_input(raw: &str) -> String {
    raw.chars().filter(char::is_ascii_hexdigit).take(6).collect()
}

/// 像素 → 归一化坐标（0..1，夹住）：SV 方块与色相条的指针位置换算；长度为 0 时回 0
/// （首次渲染/隐藏时 rect 可能全 0，不能除出 NaN）。
pub fn frac(pos: f64, start: f64, len: f64) -> f64 {
    if len <= 0.0 {
        0.0
    } else {
        ((pos - start) / len).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    //! `src/color.rs` 的**原生单测**：HSV <-> RGB <-> hex 的往返、边界与钳制、输入宽容处理、坐标换算。
    //! 这套算术是取色器的地基（纯逻辑、无 DOM），坏在这里比坏在界面上好抓。

    use super::*;

    /// **六条主色相 + 黑白灰**逐字钉住：换了换算算法（或把 RGB/HSV 弄反）会当场红。
    #[test]
    fn hsv_primaries_are_exact() {
        let cases = [
            (0.0, 1.0, 1.0, "#ff0000"),
            (60.0, 1.0, 1.0, "#ffff00"),
            (120.0, 1.0, 1.0, "#00ff00"),
            (180.0, 1.0, 1.0, "#00ffff"),
            (240.0, 1.0, 1.0, "#0000ff"),
            (300.0, 1.0, 1.0, "#ff00ff"),
            // 灰阶与黑白：饱和度 0 / 明度 0 都不带色相
            (0.0, 0.0, 1.0, "#ffffff"),
            (123.0, 0.0, 0.5, "#808080"),
            (0.0, 1.0, 0.0, "#000000"),
        ];
        for (h, s, v, expect) in cases {
            assert_eq!(hsv_to_hex(h, s, v), expect, "hsv({h},{s},{v})");
        }
    }

    /// **往返**：`hex → HSV → hex` 必须回到原值（全色域抽样，含边界与灰阶）。
    #[test]
    fn hex_and_hsv_round_trip() {
        let samples = [
            "#000000", "#ffffff", "#ff0000", "#00ff00", "#0000ff", "#123456", "#aabbcc", "#ac67f4", "#7f7f7f",
            "#f3c6dd", "#0a0b0c", "#fedcba",
        ];
        for hex in samples {
            let (h, s, v) = hex_to_hsv(hex).unwrap_or_else(|| panic!("{hex} must parse"));
            assert_eq!(hsv_to_hex(h, s, v), hex, "{hex} 往返不一致");
        }
        // 非自定义色写法一律解析不了（判据与色板同一条）
        for bad in ["red", "#abc", "aabbcc", "#aabbcg", ""] {
            assert!(hex_to_hsv(bad).is_none(), "{bad:?} 不该解析成功");
        }
    }

    /// **越界与非法输入都被夹住/吞掉**：色相绕圈、S/V 越界、NaN 不产生 panic。
    #[test]
    fn hsv_inputs_are_clamped() {
        assert_eq!(hsv_to_hex(360.0, 1.0, 1.0), "#ff0000", "色相 360 = 0");
        assert_eq!(hsv_to_hex(-120.0, 1.0, 1.0), "#0000ff", "负色相绕回");
        assert_eq!(hsv_to_hex(0.0, 2.0, 2.0), "#ff0000", "S/V 越界夹到 1");
        assert_eq!(hsv_to_hex(0.0, -1.0, -1.0), "#000000", "负 S/V 夹到 0");
        assert_eq!(
            hsv_to_hex(f64::NAN, 1.0, 1.0),
            "#ff0000",
            "NaN 不 panic（rem_euclid → NaN → 扇区 0）"
        );
    }

    /// **色相条那层动态值**：永远是最饱和最亮的那个色相（`hsl(H 100% 50%)`）。
    #[test]
    fn hue_css_is_the_saturated_hue() {
        assert_eq!(hue_css(0.0), "#ff0000");
        assert_eq!(hue_css(120.0), "#00ff00");
        assert_eq!(hue_css(240.0), "#0000ff");
    }

    /// **输入框宽容处理**：粘 `#AABBCC`、夹杂字符、超长都收敛到"至多 6 位十六进制"。
    #[test]
    fn hex_input_is_sanitised() {
        assert_eq!(sanitize_hex_input("#AABBCC"), "AABBCC");
        assert_eq!(sanitize_hex_input("aabbcc"), "aabbcc");
        assert_eq!(sanitize_hex_input("#ac-67 f4"), "ac67f4");
        assert_eq!(sanitize_hex_input("1122334455"), "112233", "最多 6 位");
        assert_eq!(sanitize_hex_input("zzz"), "");
        assert_eq!(sanitize_hex_input(""), "");
    }

    /// **坐标换算**：夹在 0..1；长度为 0（首帧 rect 全 0）不许产生 NaN/Inf。
    #[test]
    fn pointer_fraction_is_clamped() {
        assert_eq!(frac(50.0, 0.0, 100.0), 0.5);
        assert_eq!(frac(-10.0, 0.0, 100.0), 0.0);
        assert_eq!(frac(999.0, 0.0, 100.0), 1.0);
        assert_eq!(frac(10.0, 10.0, 100.0), 0.0);
        let zero = frac(10.0, 0.0, 0.0);
        assert!(zero.is_finite() && zero == 0.0, "长度 0 时必须是有限值");
    }
}
