//! 画笔（Draw 卡）矢量笔迹逻辑，纯数据/几何、无 UI：`Stroke` 是一条笔迹，`stroke_outline_d` 把笔迹
//! 建成丝带轮廓（半径沿法线偏移 + 两端半圆收头 + 二次曲线闭合）转成 SVG `<path d>`；
//! 绘画弹窗与落卡渲染共用同一份几何。

use serde::{Deserialize, Serialize};

/// 一条笔迹：color = 色板 token（见 STROKE_COLORS），width = 基础/最大笔宽，points = 卡局部坐标点列（至少 1 点）。
/// `widths` 与 points 等长（局部单位，由速度推导）；None = 固定宽笔迹（均匀丝带）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Stroke {
    pub color: String,
    pub width: f64,
    pub points: Vec<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widths: Option<Vec<f64>>,
}

impl Stroke {
    pub fn new(color: String, width: f64) -> Self {
        Self {
            color,
            width,
            points: Vec::new(),
            widths: None,
        }
    }

    /// 第 i 点的实际宽度（有 widths 用逐点值，否则用基础宽）。
    pub fn point_width(&self, i: usize) -> f64 {
        self.widths
            .as_ref()
            .and_then(|ws| ws.get(i))
            .copied()
            .unwrap_or(self.width)
    }
}

// ---- 可变宽：捕获时按速度推导每点宽度 ----

/// 快笔最细 = 基础宽的 40%。
pub const WIDTH_MIN_RATIO: f64 = 0.4;
/// 屏幕空间速度低于此（px/ms）= 满宽。
pub const WIDTH_SLOW_SPEED: f64 = 0.12;
/// 屏幕空间速度高于此（px/ms）= 最细。
pub const WIDTH_FAST_SPEED: f64 = 0.7;
/// 宽度平滑系数（0..1）：越大越跟手、越小越稳。
pub const WIDTH_SMOOTH: f64 = 0.35;

/// 速度 → 宽度比例（1.0 = 满宽，WIDTH_MIN_RATIO = 最细）。
pub fn width_factor(speed: f64) -> f64 {
    let t = ((speed - WIDTH_SLOW_SPEED) / (WIDTH_FAST_SPEED - WIDTH_SLOW_SPEED)).clamp(0.0, 1.0);
    1.0 - (1.0 - WIDTH_MIN_RATIO) * t
}

// ---- 轮廓丝带渲染 ----

/// 手抖修正：渲染前对点列做居中滑动平均（binomial [0.25,0.5,0.25] 低通滤波，端点固定、不滞后光标）；
/// 强度 = 滤波次数（0 = 关）。
pub const POINT_SMOOTH_PASSES: u32 = 2;

/// 点列低通滤波：一阶 3 点 binomial 滤波，`passes` 次；端点保持原值，点数不变（与 widths 对齐）。
fn smooth_points(pts: &[(f64, f64)], passes: u32) -> Vec<(f64, f64)> {
    let n = pts.len();
    if n <= 3 || passes == 0 {
        return pts.to_vec();
    }
    let mut cur: Vec<(f64, f64)> = pts.to_vec();
    for _ in 0..passes {
        let next: Vec<(f64, f64)> = (0..n)
            .map(|i| {
                if i == 0 || i == n - 1 {
                    cur[i]
                } else {
                    (
                        0.25 * cur[i - 1].0 + 0.5 * cur[i].0 + 0.25 * cur[i + 1].0,
                        0.25 * cur[i - 1].1 + 0.5 * cur[i].1 + 0.25 * cur[i + 1].1,
                    )
                }
            })
            .collect();
        cur = next;
    }
    cur
}

/// 画笔笔迹色板（11 色）：色板行顺序，去掉「透明」；不做反色，所选即所画。
pub const STROKE_COLORS: [&str; 11] = [
    "white",
    "light-gray",
    "gray",
    "black",
    "red",
    "orange",
    "yellow",
    "green",
    "blue",
    "purple",
    "teal",
];

/// 画笔光标（「手 + 铅笔」18×18 线稿）的 CSS `cursor` 值：32×32 显示、热区 `2 26`、颜色按主题具体色生成。
pub fn cursor_css_for_color(color: &str) -> String {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 18 18"><path d="M5.668,10.511a2.187,2.187,0,0,0-1.868.534,5.748,5.748,0,0,0-1.192,2.127,2.5,2.5,0,0,1-1.494,2.122.267.267,0,0,0-.151.317.4.4,0,0,0,.286.293c.261.065.558.126.88.178,1.156.178,3.327.328,4.8-.735a3.064,3.064,0,0,0,1.255-2.022,3.031,3.031,0,0,0-2.519-2.814Z" transform="translate(-0.105 -1.169)" fill="{color}"/><path d="M9.645,10.82c3.217-3.659,7.3-8.689,6.234-9.759s-5.5,3.922-8.689,7.415A4.471,4.471,0,0,1,9.645,10.82Z" transform="translate(-0.806 -0.101)" fill="{color}"/></svg>"##
    );
    format!(
        r#"url("data:image/svg+xml;base64,{}") 2 26, crosshair"#,
        crate::base64::encode_standard_padded(svg.as_bytes())
    )
}

/// token → CSS 变量串（svg 的 style:fill / canvas 的 fillStyle 均可用）；「白 / 浅灰」走对应的
/// 语义 / 原色 token，自定义 hex 原样返回。
pub fn color_css(token: &str) -> String {
    if crate::palette::is_custom_hex(token) {
        return token.to_ascii_lowercase();
    }
    match token {
        "white" => "var(--surface-background)".to_string(),
        "light-gray" => "var(--color-oink-gray-100)".to_string(),
        _ => format!("var(--color-{token})"),
    }
}

/// token → 具体色值，只给没有 CSS 变量环境的场合（board 分享导出的 draw SVG）。色值与
/// `oink-canvas/ui/style/tailwind.css` 的 `@theme` 逐字一致（`oink-canvas/ui/src/style_tests.rs` 盯住）；
/// 未知 token 回退正文深色。
pub fn color_hex(token: &str) -> String {
    if crate::palette::is_custom_hex(token) {
        return token.to_ascii_lowercase();
    }
    let hex = match token {
        "white" | "oink-white" => "#ffffff",
        "light-gray" => "#f3f4f6",
        "gray" => "#d4d4d4",
        "black" => "#000000",
        "red" => "#ffc9c9",
        "orange" => "#ffd6a7",
        "yellow" => "#fff085",
        "green" => "#b9f8cf",
        "blue" => "#bedbff",
        "purple" => "#e9d4ff",
        "teal" => "#96f7e4",
        // 默认与未知 token：正文深色。
        _ => "#1e2939",
    };
    hex.to_string()
}

/// 自定义 hex 恰好命中固定色时归一成 token（色板选中态才能亮）。
pub fn token_for_hex(hex: &str) -> Option<&'static str> {
    STROKE_COLORS
        .iter()
        .copied()
        .find(|token| color_hex(token).eq_ignore_ascii_case(hex.trim()))
}

/// 具体色值 + 透明度 → `rgba(...)`（canvas `fillStyle` 只吃具体色）：用于 token 的半透明版本，
/// 别写死 `rgba(...)` 字面量。认 `#rgb` / `#rrggbb` / `rgb(r, g, b)`，认不出原样返回。
pub fn with_alpha(color: &str, alpha: f64) -> String {
    let t = color.trim();
    let hex_byte = |s: &str| u8::from_str_radix(s, 16).ok();
    let rgb = if let Some(hex) = t.strip_prefix('#') {
        if !hex.is_ascii() {
            return color.to_string();
        }
        match hex.len() {
            3 => {
                let dup = |i: usize| hex_byte(&hex[i..i + 1].repeat(2));
                match (dup(0), dup(1), dup(2)) {
                    (Some(r), Some(g), Some(b)) => (r, g, b),
                    _ => return color.to_string(),
                }
            }
            6 => match (hex_byte(&hex[0..2]), hex_byte(&hex[2..4]), hex_byte(&hex[4..6])) {
                (Some(r), Some(g), Some(b)) => (r, g, b),
                _ => return color.to_string(),
            },
            _ => return color.to_string(),
        }
    } else if let Some(inner) = t.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) {
        let parts: Vec<f64> = inner.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        if parts.len() < 3 {
            return color.to_string();
        }
        (parts[0] as u8, parts[1] as u8, parts[2] as u8)
    } else {
        return color.to_string();
    };
    let (r, g, b) = rgb;
    format!("rgba({r},{g},{b},{alpha})")
}

/// 笔迹轮廓 path d：半径 = point_width/2（可变宽）或 width/2（固定宽）；绘画弹窗（Path2D 同串）与落卡 SVG 共用。
pub fn stroke_outline_d(s: &Stroke, sx: f64, sy: f64) -> String {
    stroke_outline_d_padded(s, sx, sy, 0.0)
}

/// 轮廓 path d + 统一加厚 pad（选中光晕用）。
pub fn stroke_outline_d_padded(s: &Stroke, sx: f64, sy: f64, pad: f64) -> String {
    smooth_closed_d(&outline_polygon(s, pad), sx, sy)
}

/// 轮廓多边形（未缩放、局部坐标），含两端半圆头采样；pad = 半径统一加厚量（0 = 正常）。
fn outline_polygon(s: &Stroke, pad: f64) -> Vec<(f64, f64)> {
    // 手抖修正：先低通滤波（端点固定、点数不变 → widths 对齐），再建丝带；数据保持原始。
    let pts = smooth_points(&s.points, POINT_SMOOTH_PASSES);
    if pts.is_empty() {
        return Vec::new();
    }
    let n = pts.len();
    if n == 1 {
        // 单点兜底 = 一个圆。
        let r = (s.point_width(0) / 2.0 + pad).max(0.1);
        let (cx, cy) = pts[0];
        let mut c = Vec::with_capacity(25);
        for k in 0..=24 {
            let a = k as f64 * std::f64::consts::TAU / 24.0;
            c.push((cx + r * a.cos(), cy + r * a.sin()));
        }
        return c;
    }
    let r_at = |i: usize| (s.point_width(i) / 2.0 + pad).max(0.1);
    let mut dirs: Vec<(f64, f64)> = Vec::with_capacity(n - 1);
    let mut norms: Vec<(f64, f64)> = Vec::with_capacity(n - 1);
    for w in pts.windows(2) {
        let dx = w[1].0 - w[0].0;
        let dy = w[1].1 - w[0].1;
        let len = dx.hypot(dy);
        if len < 1e-9 {
            dirs.push((1.0, 0.0));
            norms.push((0.0, 1.0));
        } else {
            dirs.push((dx / len, dy / len));
            norms.push((-dy / len, dx / len));
        }
    }
    // 每点法线 = 相邻段法线平均（端点用自身段）。
    let normal_at = |i: usize| -> (f64, f64) {
        if n == 2 || i == 0 {
            return norms[0];
        }
        if i == n - 1 {
            return *norms.last().unwrap();
        }
        let a = norms[i - 1];
        let b = norms[i];
        let (nx, ny) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let l = nx.hypot(ny);
        if l < 1e-9 { a } else { (nx / l, ny / l) }
    };
    let side = |sign: f64| -> Vec<(f64, f64)> {
        (0..n)
            .map(|i| {
                let nr = normal_at(i);
                let r = r_at(i);
                (pts[i].0 + nr.0 * r * sign, pts[i].1 + nr.1 * r * sign)
            })
            .collect()
    };
    let a_pts = side(1.0);
    let b_pts = side(-1.0);
    // 半圆头采样：φ 从 +n 扫到 -n（经过外朝方向）；两端点由两侧点列提供、不重复采样。
    // 12 段采样：6 段在大宽度下圆头呈多边形棱角，15° 步进视觉圆滑。
    fn cap_push(
        center: (f64, f64),
        r: f64,
        nrm: (f64, f64),
        out: (f64, f64),
        ks: impl Iterator<Item = i32>,
        poly: &mut Vec<(f64, f64)>,
    ) {
        for k in ks {
            let phi = k as f64 * std::f64::consts::PI / 12.0;
            let (c, s_) = (phi.cos(), phi.sin());
            poly.push((
                center.0 + r * (nrm.0 * c + out.0 * s_),
                center.1 + r * (nrm.1 * c + out.1 * s_),
            ));
        }
    }

    let mut poly: Vec<(f64, f64)> = Vec::with_capacity(n * 2 + 26);
    poly.push(a_pts[0]);
    poly.extend_from_slice(&a_pts[1..n]);
    cap_push(
        pts[n - 1],
        r_at(n - 1),
        normal_at(n - 1),
        dirs[n - 2],
        1..=11,
        &mut poly,
    );
    poly.push(b_pts[n - 1]);
    for i in (0..n - 1).rev() {
        poly.push(b_pts[i]);
    }
    cap_push(
        pts[0],
        r_at(0),
        normal_at(0),
        (-dirs[0].0, -dirs[0].1),
        (1..=11).rev(),
        &mut poly,
    );
    poly
}

/// 闭合二次曲线平滑 path（控制点 = 多边形顶点，锚点 = 相邻中点）。
fn smooth_closed_d(points: &[(f64, f64)], sx: f64, sy: f64) -> String {
    let m = points.len();
    if m == 0 {
        return String::new();
    }
    if m == 1 {
        return format!("M{} {}Z", points[0].0 * sx, points[0].1 * sy);
    }
    let mid = |a: (f64, f64), b: (f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let m0 = mid(points[0], points[1]);
    let mut d = format!("M{} {}", m0.0 * sx, m0.1 * sy);
    for i in 1..m {
        let c = points[i];
        let t = mid(points[i], points[(i + 1) % m]);
        d.push_str(&format!(" Q{} {} {} {}", c.0 * sx, c.1 * sy, t.0 * sx, t.1 * sy));
    }
    d.push('Z');
    d
}

/// 命中检测：点到笔迹的最近距离 ≤ 阈值（由调用方给）；返回命中的笔迹下标。
pub fn hit_test(strokes: &[Stroke], px: f64, py: f64, threshold: f64) -> Option<usize> {
    for (i, s) in strokes.iter().enumerate() {
        if point_to_stroke(s, px, py) <= threshold {
            return Some(i);
        }
    }
    None
}

/// 裁剪留白：取 max(笔宽/2+1 圆头不裁边, 图形最大边 ×5%, 12px)。
const CROP_PAD_RATIO: f64 = 0.05;
const CROP_PAD_MIN: f64 = 12.0;

/// 裁剪笔迹到图形包围盒：把全部点平移到 0..w × 0..h，w/h = bbox + padding；无点时返回 None。
/// 返回 (裁剪后 strokes, w, h, shift_x, shift_y)，shift 是裁剪前局部空间里的平移量，供保存时定位卡片。
pub fn crop_strokes(strokes: &[Stroke]) -> Option<(Vec<Stroke>, f64, f64, f64, f64)> {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    let mut max_w = 0.0_f64;
    let mut any = false;
    for s in strokes {
        if s.width > max_w {
            max_w = s.width;
        }
        for &(x, y) in &s.points {
            any = true;
            if x < min_x {
                min_x = x;
            }
            if y < min_y {
                min_y = y;
            }
            if x > max_x {
                max_x = x;
            }
            if y > max_y {
                max_y = y;
            }
        }
    }
    if !any {
        return None;
    }
    let bbox_w = max_x - min_x;
    let bbox_h = max_y - min_y;
    let pad = (max_w / 2.0 + 1.0)
        .max(bbox_w.max(bbox_h) * CROP_PAD_RATIO)
        .max(CROP_PAD_MIN);
    let w = (bbox_w + 2.0 * pad).ceil();
    let h = (bbox_h + 2.0 * pad).ceil();
    let shift_x = min_x - pad;
    let shift_y = min_y - pad;
    let shifted = strokes
        .iter()
        .map(|s| {
            let mut ns = s.clone();
            ns.points = s.points.iter().map(|&(x, y)| (x - shift_x, y - shift_y)).collect();
            ns
        })
        .collect();
    Some((shifted, w, h, shift_x, shift_y))
}

/// 点到笔迹折线的最近距离。
fn point_to_stroke(s: &Stroke, px: f64, py: f64) -> f64 {
    let pts = &s.points;
    if pts.is_empty() {
        return f64::MAX;
    }
    let mut best = f64::MAX;
    if pts.len() == 1 {
        return dist(px, py, pts[0].0, pts[0].1);
    }
    for w in pts.windows(2) {
        let d = dist_to_segment(px, py, w[0].0, w[0].1, w[1].0, w[1].1);
        if d < best {
            best = d;
        }
    }
    best
}

fn dist(x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    (x1 - x0).hypot(y1 - y0)
}

fn dist_to_segment(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax;
    let dy = by - ay;
    let len2 = dx * dx + dy * dy;
    if len2 == 0.0 {
        return dist(px, py, ax, ay);
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
    dist(px, py, ax + t * dx, ay + t * dy)
}

/// 从卡片 data 解析 strokes（缺省返回空）。
pub fn parse_strokes(data: &serde_json::Value) -> Vec<Stroke> {
    data.get("strokes")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|s| serde_json::from_value::<Stroke>(s.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// 从卡片 data 读绘制区逻辑尺寸 w/h（缺省 w=260、h=自动按 4:3 兜底）。
pub fn parse_size(data: &serde_json::Value) -> (f64, f64) {
    let w = data.get("w").and_then(|v| v.as_f64()).unwrap_or(260.0);
    let h = data.get("h").and_then(|v| v.as_f64()).unwrap_or(w * 0.75);
    (w, h)
}

#[cfg(test)]
mod tests;
