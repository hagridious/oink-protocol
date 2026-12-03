//! **主题颜色数学**（features/33）：hex/rgb 解析、OKLCH 混合、明度调整、对比度判定。
//!
//! 只服务主题派生：`src/theme.rs` 用它在**读取主题时**把种子算成最终 CSS 值，
//! 所以输出永远是 `#rrggbb` / `rgba(...)`，**不要求浏览器支持相对颜色语法**。
//!
//! 为什么是 OKLCH：同色相下改明度/色度是线性的，浅色与深色主题用同一组系数就能对齐；
//! sRGB 混合会在中间色相上发灰（旧实现手挑 83 个颜色就是为了绕开这个问题）。
//! 解析只认 `#rgb` / `#rrggbb` / `rgb()` / `rgba()`，其余（`var(--…)`、命名色）返回 `None`，
//! 调用方据此跳过而不是猜。

/// CSS 颜色 → sRGB 三元组（0..=1）。解析不了返回 `None`。
pub fn parse(css: &str) -> Option<[f64; 3]> {
    let v = css.trim().to_ascii_lowercase();
    if let Some(rest) = v.strip_prefix('#') {
        let hex: String = match rest.len() {
            3 => rest.chars().flat_map(|c| [c, c]).collect(),
            6 => rest.to_string(),
            _ => return None,
        };
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let n = u32::from_str_radix(&hex, 16).ok()?;
        return Some([
            ((n >> 16) & 0xff) as f64 / 255.0,
            ((n >> 8) & 0xff) as f64 / 255.0,
            (n & 0xff) as f64 / 255.0,
        ]);
    }
    let inner = v
        .strip_prefix("rgba(")
        .or_else(|| v.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let nums: Vec<&str> = inner
        .split([',', ' ', '/'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if nums.len() < 3 {
        return None;
    }
    let mut out = [0.0; 3];
    for (i, raw) in nums[..3].iter().enumerate() {
        let (body, percent) = match raw.strip_suffix('%') {
            Some(v) => (v, true),
            None => (*raw, false),
        };
        let x: f64 = body.parse().ok()?;
        let x = if percent { x * 2.55 } else { x };
        if !(0.0..=255.0).contains(&x) {
            return None;
        }
        out[i] = x / 255.0;
    }
    Some(out)
}

/// sRGB 三元组 → `#rrggbb`。
pub fn to_hex(rgb: [f64; 3]) -> String {
    let c = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", c(rgb[0]), c(rgb[1]), c(rgb[2]))
}

/// sRGB 三元组 + alpha → `rgba(r, g, b, a)`（用于阴影）。
pub fn to_rgba(rgb: [f64; 3], alpha: f64) -> String {
    let c = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "rgba({}, {}, {}, {})",
        c(rgb[0]),
        c(rgb[1]),
        c(rgb[2]),
        (alpha.clamp(0.0, 1.0) * 1000.0).round() / 1000.0
    )
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// sRGB → OKLab。
fn to_oklab(rgb: [f64; 3]) -> [f64; 3] {
    let [r, g, b] = rgb.map(srgb_to_linear);
    let l = 0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b;
    let m = 0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b;
    let s = 0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
}

/// OKLab → sRGB（可能越界，由 [`to_hex`] 截断）。
fn from_oklab(lab: [f64; 3]) -> [f64; 3] {
    let [l, a, b] = lab;
    let l_ = l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m_ = l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s_ = l - 0.089_484_177_5 * a - 1.291_485_548_0 * b;
    let (l, m, s) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let r = 4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s;
    let g = -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s;
    let bb = -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s;
    [linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(bb)]
}

/// sRGB → OKLCH（L 0..=1，C ≥ 0，H 角度）。
fn to_oklch(rgb: [f64; 3]) -> [f64; 3] {
    let [l, a, b] = to_oklab(rgb);
    let c = (a * a + b * b).sqrt();
    let mut h = b.atan2(a).to_degrees();
    if h < 0.0 {
        h += 360.0;
    }
    [l, c, h]
}

fn from_oklch(oklch: [f64; 3]) -> [f64; 3] {
    let [l, c, h] = oklch;
    let rad = h.to_radians();
    from_oklab([l, c * rad.cos(), c * rad.sin()])
}

/// 最短弧插值色相。
fn mix_hue(a: f64, b: f64, p: f64) -> f64 {
    let d = b - a;
    let d = if d > 180.0 {
        d - 360.0
    } else if d < -180.0 {
        d + 360.0
    } else {
        d
    };
    (a + d * p).rem_euclid(360.0)
}

/// **OKLCH 混合**：`p = 0` 返回 `a`，`p = 1` 返回 `b`。任一侧解析失败返回 `None`。
pub fn mix(a: &str, b: &str, p: f64) -> Option<String> {
    let p = p.clamp(0.0, 1.0);
    let (ca, cb) = (parse(a)?, parse(b)?);
    // 同色相且低色度时保持色相稳定（灰阶混合不引入偏色）。
    let (la, lc, lh) = {
        let [l, c, h] = to_oklch(ca);
        (l, c, h)
    };
    let (lb, lc2, lh2) = {
        let [l, c, h] = to_oklch(cb);
        (l, c, h)
    };
    let out = [la + (lb - la) * p, lc + (lc2 - lc) * p, mix_hue(lh, lh2, p)];
    Some(to_hex(from_oklch(out)))
}

/// 把颜色的 OKLCH 明度平移 `delta`（负值变暗），色相与色度不变。
pub fn shift_lightness(css: &str, delta: f64) -> Option<String> {
    let [l, c, h] = to_oklch(parse(css)?);
    Some(to_hex(from_oklch([(l + delta).clamp(0.0, 1.0), c, h])))
}

/// 把颜色的 OKLCH 明度直接设为 `l`。
pub fn with_lightness(css: &str, l: f64) -> Option<String> {
    let [_, c, h] = to_oklch(parse(css)?);
    Some(to_hex(from_oklch([l.clamp(0.0, 1.0), c, h])))
}

/// 把色度乘以系数（`0` = 灰阶）。
pub fn with_chroma(css: &str, factor: f64) -> Option<String> {
    let [l, c, h] = to_oklch(parse(css)?);
    Some(to_hex(from_oklch([l, (c * factor).max(0.0), h])))
}

/// WCAG 相对亮度。
pub fn luminance(css: &str) -> Option<f64> {
    let rgb = parse(css)?;
    let [r, g, b] = rgb.map(srgb_to_linear);
    Some(0.2126 * r + 0.7152 * g + 0.0722 * b)
}

/// WCAG 对比度（1..=21）。任一侧解析失败返回 `None`。
pub fn contrast(a: &str, b: &str) -> Option<f64> {
    let (la, lb) = (luminance(a)?, luminance(b)?);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    Some((hi + 0.05) / (lo + 0.05))
}

/// 底色是不是深色（阈值 0.22 与 `palette::prefers_light_text` 同一判据）。
pub fn is_dark(css: &str) -> bool {
    luminance(css).is_some_and(|l| l < 0.22)
}

/// **对比色**：在 `#ffffff` 与主题墨色 `ink` 里挑对比度更高的那个。
///
/// 比"非黑即白"更贴合主题：One Dark 的深色面配 `#282c34` 而不是纯黑。
pub fn on_color(bg: &str, ink: &str) -> Option<String> {
    let white = "#ffffff";
    let c_white = contrast(bg, white)?;
    let c_ink = contrast(bg, ink).unwrap_or(0.0);
    if c_ink >= c_white {
        Some(to_hex(parse(ink)?))
    } else {
        Some(white.to_string())
    }
}

/// 让前景在底色上达到 `target` 对比度：不够就沿明度轴往"远离底色"的方向推。
///
/// 用于语义色（`--text-danger` 之类）：同一个 `--color-danger` 在浅色底上要变暗、
/// 深色底上要变亮，否则 4.5:1 过不去。
pub fn ensure_contrast(fg: &str, bg: &str, target: f64) -> Option<String> {
    let start = parse(fg)?;
    if contrast(fg, bg).is_some_and(|c| c >= target) {
        return Some(to_hex(start));
    }
    let [l, c, h] = to_oklch(start);
    // 往远离底色的方向走：底色深就往亮推，反之往暗推。
    let step = if is_dark(bg) { 0.04 } else { -0.04 };
    let mut cur = l;
    for _ in 0..25 {
        cur = (cur + step).clamp(0.0, 1.0);
        let candidate = to_hex(from_oklch([cur, c, h]));
        if contrast(&candidate, bg).is_some_and(|x| x >= target) {
            return Some(candidate);
        }
    }
    Some(to_hex(from_oklch([cur, c, h])))
}

/// 从 `fg` 朝 `bg` 淡化，直到对比度**不低于** `target`；返回最后一个达标的颜色。
///
/// 用于文字阶：固定百分比在深色主题上会淡化过头（surface 不是纯黑），
/// 按目标对比度淡化才能让 Light / Dark / 任意主题的手感一致。
pub fn fade_to_contrast(fg: &str, bg: &str, target: f64) -> Option<String> {
    if contrast(fg, bg)? <= target {
        return Some(to_hex(parse(fg)?));
    }
    let mut best = to_hex(parse(fg)?);
    for step in 1..=20 {
        let candidate = mix(fg, bg, step as f64 / 20.0)?;
        if contrast(&candidate, bg)? <= target {
            return Some(best);
        }
        best = candidate;
    }
    Some(best)
}

/// 带透明度的颜色（阴影用）。
pub fn alpha(css: &str, a: f64) -> Option<String> {
    Some(to_rgba(parse(css)?, a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_rgb() {
        assert_eq!(parse("#fff"), Some([1.0, 1.0, 1.0]));
        assert_eq!(parse("#000000"), Some([0.0, 0.0, 0.0]));
        assert!(parse("rgb(0, 41, 57)").is_some());
        assert!(parse("rgba(0, 41, 57, 0.5)").is_some());
        assert_eq!(parse("var(--text-body)"), None);
        assert_eq!(parse("transparent"), None);
    }

    #[test]
    fn hex_round_trip_is_stable() {
        for hex in ["#ffffff", "#000000", "#1e2939", "#abb2bf", "#61afef"] {
            let rgb = parse(hex).unwrap();
            assert_eq!(to_hex(rgb), hex);
        }
    }

    #[test]
    fn oklch_round_trip_is_close() {
        for hex in ["#1e2939", "#abb2bf", "#61afef", "#e06c75"] {
            let out = to_hex(from_oklch(to_oklch(parse(hex).unwrap())));
            assert_eq!(out, hex);
        }
    }

    #[test]
    fn mix_endpoints_are_exact() {
        assert_eq!(mix("#ffffff", "#1e2939", 0.0).unwrap(), "#ffffff");
        assert_eq!(mix("#ffffff", "#1e2939", 1.0).unwrap(), "#1e2939");
    }

    #[test]
    fn mix_toward_ink_darkens() {
        let out = mix("#ffffff", "#1e2939", 0.18).unwrap();
        assert!(luminance(&out).unwrap() < luminance("#ffffff").unwrap());
        assert!(luminance(&out).unwrap() > luminance("#1e2939").unwrap());
    }

    #[test]
    fn fade_stops_at_the_target_contrast() {
        let out = fade_to_contrast("#abb2bf", "#2c313a", 2.8).unwrap();
        let ratio = contrast(&out, "#2c313a").unwrap();
        assert!((2.8..3.4).contains(&ratio), "{out} {ratio}");
    }

    #[test]
    fn contrast_picks_readable_color() {
        assert_eq!(on_color("#ffffff", "#1e2939").unwrap(), "#1e2939");
        assert_eq!(on_color("#1e2939", "#f4f4f5").unwrap(), "#ffffff");
        assert!(contrast("#ffffff", "#1e2939").unwrap() > 12.0);
    }

    #[test]
    fn ensure_contrast_pushes_until_readable() {
        let out = ensure_contrast("#e7000b", "#18181b", 4.5).unwrap();
        assert!(contrast(&out, "#18181b").unwrap() >= 4.5);
    }

    #[test]
    fn dark_detection_matches_threshold() {
        assert!(is_dark("#18181b"));
        assert!(!is_dark("#f9fafb"));
    }
}
