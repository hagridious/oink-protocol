//! 地图 URL → 预览转换层：**Map 卡体里唯一按 provider 分叉的地方**。
//!
//! Map 卡的其余部分（地址栏、标题、预览区、编辑态、拖拽）在 `oink-canvas/ui/src/cards/map.rs` 只有一套共用实现；
//! 新增 provider 只在这里加一个匹配分支，不要把分叉漏进卡体。

/// 短链（需服务端解析最终地址）：goo.gl / maps.app.goo.gl / surl.amap.com。
pub fn needs_resolve(url: &str) -> bool {
    let u = url.trim().to_lowercase();
    u.contains("goo.gl") || u.contains("surl.amap.com")
}

fn looks_like_coords(s: &str) -> bool {
    let parts: Vec<&str> = s.split(',').collect();
    parts.len() == 2
        && parts
            .iter()
            .all(|p| p.trim().trim_start_matches('+').parse::<f64>().is_ok())
}

/// `decodeURIComponent` 的纯 Rust 等价（%XX 按 UTF-8 解码；非法序列原样保留）。
fn decode_uri(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex(bytes[i + 1]), hex(bytes[i + 2]))
        {
            out.push(hi * 16 + lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `encodeURIComponent` 的纯 Rust 等价（保留 `A-Za-z0-9-_.!~*'()`）。
fn encode_uri(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Google `@` 后坐标段 `lat,lng(,zoom)z`（第 1/2 段 = 纬度,经度；第 3 段可选缩放，
/// 带 `z/Z` 后缀）。坐标段须已按 `?&/` 截断；坐标不全返回 None。
/// （google_coords 与 google_embed 共用，避免 @ 解析写两遍。）
fn parse_at_coords(seg: &str) -> Option<(f64, f64, Option<u32>)> {
    let mut lat: Option<f64> = None;
    let mut lng: Option<f64> = None;
    let mut zoom: Option<u32> = None;
    for (i, part) in seg.split(',').enumerate() {
        match i {
            0 => lat = part.parse().ok(),
            1 => lng = part.parse().ok(),
            2 => zoom = part.trim_end_matches(['z', 'Z']).parse().ok(),
            _ => break,
        }
    }
    match (lat, lng) {
        (Some(a), Some(b)) => Some((a, b, zoom)),
        _ => None,
    }
}

/// Google 链接中的坐标对（纬度在前；显示串「纬度°N, 经度°E」）：
/// 支持 `/maps/place/名/@lat,lng,…`、`/maps/@lat,lng,…`、`/maps/search/lat,+lng`、
/// `?ll=lat,lng`（q 为坐标文本时也算）。路径里 `@` 常被编码为 `%40` → 先整体解码一次。
fn google_coords(raw: &str) -> Option<String> {
    let raw = &decode_uri(raw);
    let lower = raw.to_lowercase();
    if !lower.contains("google.") {
        return None;
    }
    let mut coords: Option<(f64, f64)> = None;
    if let Some(at) = raw.find('@') {
        let seg: String = raw[at + 1..]
            .chars()
            .take_while(|c| *c != '/' && *c != '?' && *c != '&')
            .collect();
        if let Some((a, b, _)) = parse_at_coords(&seg) {
            coords = Some((a, b));
        }
    }
    if coords.is_none()
        && let Some(qi) = raw.find("?ll=")
    {
        let v = raw[qi + 4..].split('&').next().unwrap_or("").to_string();
        let v = v.replace('+', "");
        if looks_like_coords(&v) {
            let p: Vec<&str> = v.split(',').collect();
            if let (Ok(a), Ok(b)) = (p[0].parse::<f64>(), p[1].parse::<f64>()) {
                coords = Some((a, b));
            }
        }
    }
    if coords.is_none() {
        // /maps/search/<lat>,<+lng>/… 或 /maps/search/<名称>/@… 已由上方处理；这里兜底
        // search 路径里坐标式查询（如 goo.gl 解析结果）
        let path_q = raw.split("://").nth(1).unwrap_or(raw);
        let path = path_q.split('?').next().unwrap_or(path_q);
        let bits: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        for (i, b) in bits.iter().enumerate() {
            if *b == "search" {
                if let Some(rest) = bits.get(i + 1) {
                    let rest = decode_uri(rest).replace('+', "");
                    if looks_like_coords(&rest) {
                        let p: Vec<&str> = rest.split(',').collect();
                        if let (Ok(a), Ok(b)) = (p[0].parse::<f64>(), p[1].parse::<f64>()) {
                            coords = Some((a, b));
                        }
                    }
                }
                break;
            }
        }
    }
    coords.map(|(lat, lng)| fmt_dms_coords(lat, lng))
}

/// 坐标 → 专业显示串「纬度°N, 经度°E」（纬度在前，°N/°S、°E/°W
/// 方向后缀按正负自动判定，数值取绝对值；小数照 f64 最短表示保留，无括号）。
fn fmt_dms_coords(lat: f64, lng: f64) -> String {
    let ns = if lat >= 0.0 { "N" } else { "S" };
    let ew = if lng >= 0.0 { "E" } else { "W" };
    format!("{}°{ns}, {}°{ew}", lat.abs(), lng.abs())
}

/// google.com/maps/* → maps.google.com/maps?q=…&z=…&output=svembed
fn google_embed(original: &str, path_q: &str) -> Option<String> {
    // 坐标 @lat,lng(,zoom)z（可选：/maps/search/<坐标> 等无 '@'）；
    // 路径中 '@' 可能为 %40、中文名已编码 → 用解码后的串做坐标解析
    let dec = decode_uri(original);
    let mut lat: Option<f64> = None;
    let mut lng: Option<f64> = None;
    let mut zoom: Option<u32> = None;
    if let Some(at) = dec.find('@') {
        let after_at = &dec[at + 1..];
        let coords_seg: String = after_at
            .chars()
            .take_while(|c| *c != '/' && *c != '?' && *c != '&')
            .collect();
        if let Some((a, b, z)) = parse_at_coords(&coords_seg) {
            lat = Some(a);
            lng = Some(b);
            zoom = z;
        }
    }

    // 查询词：路径（place 名 / search 查询）优先，其次 ?q=
    let mut q: Option<String> = None;
    let path_part = path_q.split('?').next().unwrap_or(path_q);
    let path_bits: Vec<&str> = path_part.split('/').filter(|p| !p.is_empty()).collect();
    for (i, bit) in path_bits.iter().enumerate() {
        if *bit == "place" || *bit == "search" {
            if let Some(rest) = path_bits.get(i + 1) {
                let rest = decode_uri(rest);
                if looks_like_coords(&rest) {
                    q = Some(rest.replace('+', ""));
                } else {
                    q = Some(rest.replace('+', " "));
                }
            }
            break;
        }
    }
    if q.is_none()
        && let Some(qi) = path_q.find("?q=")
    {
        let v = path_q[qi + 3..].split('&').next().unwrap_or("").to_string();
        q = Some(v.replace('+', " "));
    }
    let qval = q.or_else(|| match (lat, lng) {
        (Some(la), Some(lo)) => Some(format!("{la},{lo}")),
        _ => None,
    })?;
    let z = zoom.unwrap_or(15);
    let mut u = format!(
        "https://maps.google.com/maps?q={}&z={}&output=svembed",
        encode_uri(&qval),
        z
    );
    if let (Some(la), Some(lo)) = (lat, lng) {
        u.push_str(&format!("&ll={la},{lo}"));
    }
    Some(u)
}

/// 高德分享形态一次解析的结果（坐标提取与 embed 构建**共用**，p=/position 只解析一遍）。
struct AmapShare {
    lat: f64,
    lng: f64,
    /// 名称（未提供为空串；可含逗号）
    name: String,
    /// poiid（`p` 参数第 1 段；无则空串，embed 可省 id，实测无需 id 即可渲染）
    poi_id: String,
}

/// 解析高德分享/短链解析形态的查询参数（embed 与坐标提取共用）：
/// - `uri.amap.com/marker?position=经度,纬度&name=…`、`ditu.amap.com?location=经度,纬度`
/// - `to=经度,纬度`（uri.amap.com 导航）
/// - **`?p=<poiid>,<纬度>,<经度>,<名称…>`**（surl.amap.com 短链解析后的形态：
///   第 1 段=poiid、第 2/3 段=纬度,经度、第 4 段起=名称，名称内可含逗号）
///
/// 坐标不全返回 None。
fn parse_amap_share(dec: &str) -> Option<AmapShare> {
    let query = dec.split('?').nth(1)?;
    let mut lat: Option<f64> = None;
    let mut lng: Option<f64> = None;
    let mut name = String::new();
    let mut poi_id = String::new();
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        match k {
            "position" | "location" | "to" => {
                let v = v.replace('+', "");
                if let Some((a, b)) = v.split_once(',') {
                    lng = a.trim().parse().ok();
                    lat = b.trim().parse().ok();
                }
            }
            "p" => {
                let parts: Vec<&str> = v.split(',').collect();
                if parts.len() >= 3 {
                    poi_id = parts[0].trim().to_string();
                    lat = parts[1].trim().parse().ok();
                    lng = parts[2].trim().parse().ok();
                    if parts.len() > 3 {
                        name = parts[3..].join(",").trim().to_string();
                    }
                }
            }
            "name" | "query" => name = v.to_string(),
            _ => {}
        }
    }
    Some(AmapShare {
        lat: lat?,
        lng: lng?,
        name,
        poi_id,
    })
}

/// 高德分享/短链解析形态中的坐标（显示为「纬度°N, 经度°E」）。
fn amap_coords(raw: &str) -> Option<String> {
    let dec = decode_uri(raw);
    let lower = dec.to_lowercase();
    if !(lower.contains("amap.com") || lower.contains("uri.amap.com")) {
        return None;
    }
    let s = parse_amap_share(&dec)?;
    Some(fmt_dms_coords(s.lat, s.lng))
}

/// 高德分享链接 → 官方 `/ssr/embed/place?name=&lng=&lat=`（id 可省）。
fn amap_embed_from_share(raw: &str) -> Option<String> {
    let s = parse_amap_share(&decode_uri(raw))?;
    let name = encode_uri(&s.name);
    let poi_id = encode_uri(&s.poi_id);
    let url = if poi_id.is_empty() {
        format!(
            "https://www.amap.com/ssr/embed/place?name={name}&lng={}&lat={}&platform=pc",
            s.lng, s.lat
        )
    } else {
        format!(
            "https://www.amap.com/ssr/embed/place?id={poi_id}&name={name}&lng={}&lat={}&platform=pc",
            s.lng, s.lat
        )
    };
    Some(url)
}

/// url（或解析后最终地址）中的坐标对「纬度°N, 经度°E」：Google 或高德均适用。
pub fn url_coords(raw: &str) -> Option<String> {
    google_coords(raw).or_else(|| amap_coords(raw))
}

/// URL → 可 iframe 的 src；不支持返回 None。
pub fn map_iframe_src(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let lower = s.to_lowercase();
    // 已是官方 embed 形态。Google 的旧 output=embed 已开始被 X-Frame-Options 拒绝，
    // 统一升级到 output=svembed；已有卡里缓存的旧 URL 也在这一步换掉。
    if lower.contains("/maps/embed") {
        return Some(s.to_string());
    }
    if lower.contains("google") && (lower.contains("output=embed") || lower.contains("output=svembed")) {
        return Some(s.replace("output=embed", "output=svembed"));
    }
    let after_scheme = s.find("://").map(|i| &s[i + 3..])?;
    let host_end = after_scheme.find(['/', '?', '#']).unwrap_or(after_scheme.len());
    let host = &after_scheme[..host_end];
    let path_q = &after_scheme[host_end..];
    // 高德：官方 embed 或「带坐标/名称」的分享链接可嵌入；**普通 place/<id> 页
    // 在 iframe 里会被登录墙挡住且无 key 无法补 name/lng/lat → 不支持内嵌**
    // （实测：官方 /ssr/embed/place 需 name+lng+lat，纯 id 不渲染）
    if host.contains("amap.com") || host.contains("ditu.amap.com") || host.contains("uri.amap.com") {
        if s.contains("/ssr/embed/") {
            // 官方 embed 缺 lng/lat 时会落登录墙/错误页（控制台报 webTracker/login 错误）。
            if !amap_embed_has_coords(s) {
                return None;
            }
            return Some(with_amap_pc_platform(s));
        }
        return amap_embed_from_share(s);
    }
    if host.starts_with("map.baidu.com") {
        return Some(s.to_string());
    }
    // Google：转 output=svembed
    if host.contains("google.") && path_q.starts_with("/maps") {
        return google_embed(s, path_q);
    }
    None
}

/// 这个 URL 是不是"地图链接"，**粘贴一条 URL 文本时决定建 Map 卡还是 Link 卡**
/// （URL 文本粘贴要识别成 link/video/map 卡）。
///
/// 判据 = **provider 域名**（高德 / 百度 / Google Maps）或**已知地图短链**，
/// 与"当场能不能嵌"**无关**：不可嵌的形态由卡内自己显示「解析失败」，短链由卡内
/// `needs_resolve` 走 `POST /api/resolve-url`。**新增 provider 时这里与 `map_iframe_src`
/// 一起加分支。** 故意**不**用宽泛的 `goo.gl`（普通 goo.gl 短链不一定是地图）。
pub fn looks_like_map_url(raw: &str) -> bool {
    let u = raw.trim().to_lowercase();
    if u.is_empty() {
        return false;
    }
    if u.contains("surl.amap.com") || u.contains("maps.app.goo.gl") || u.contains("goo.gl/maps") {
        return true;
    }
    let after_scheme = u.split_once("://").map(|(_, r)| r).unwrap_or(u.as_str());
    let host = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    host.contains("amap.com")
        || host.starts_with("map.baidu.com")
        || (host.contains("google.") && after_scheme.contains("/maps"))
}

/// 地图 URL 的 provider 标记（`data.media.provider`）；不认识的返回 `"map"`。
pub fn provider(raw: &str) -> &'static str {
    let u = raw.trim().to_lowercase();
    if u.contains("amap.com") {
        "amap"
    } else if u.contains("map.baidu.com") {
        "baidu"
    } else if u.contains("google.") || u.contains("goo.gl") {
        "google"
    } else {
        "map"
    }
}

/// 官方 `/ssr/embed/place` 是否带了必需坐标（缺坐标会被高德登录页接管）。
fn amap_embed_has_coords(raw: &str) -> bool {
    let u = raw.to_lowercase();
    (u.contains("lng=") && u.contains("lat=")) || u.contains("position=")
}

/// 官方嵌入页要求 `platform=pc`，否则部分环境会按移动页/登录页处理。
fn with_amap_pc_platform(raw: &str) -> String {
    let s = raw.trim();
    let lower = s.to_lowercase();
    if lower.contains("platform=pc") {
        return s.to_string();
    }
    let sep = if s.contains('?') { '&' } else { '?' };
    format!("{s}{sep}platform=pc")
}

/// 高德「普通 `place/<id>` 页」判定（无法嵌入 → 卡内显示提示）。
pub fn amap_plain_place(raw: &str) -> bool {
    let u = raw.trim().to_lowercase();
    let amap = u.contains("amap.com") || u.contains("uri.amap.com") || u.contains("ditu.amap.com");
    if !amap {
        return false;
    }
    if u.contains("/ssr/embed/") {
        return !amap_embed_has_coords(raw);
    }
    // place 详情页（/place/<id>）或 uri 短链无坐标
    u.contains("/place/") || (u.contains("uri.amap.com") && !u.contains("position="))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amap_embed_requires_coordinates() {
        assert!(
            map_iframe_src("https://www.amap.com/ssr/embed/place?id=B0FF").is_none(),
            "无坐标的官方 embed 会落登录墙，不能进 iframe"
        );
        assert!(amap_plain_place("https://www.amap.com/ssr/embed/place?id=B0FF"));
        let ok = "https://www.amap.com/ssr/embed/place?name=x&lng=120.4&lat=31.3";
        let src = map_iframe_src(ok).unwrap();
        assert!(src.starts_with(ok) && src.contains("platform=pc"), "{src}");
        assert!(!amap_plain_place(ok));
        assert!(map_iframe_src("https://www.amap.com/place/B0FF").is_none());
        assert!(!amap_plain_place("https://surl.amap.com/32PvgHx0MeRI"));
        assert!(!amap_plain_place("http://wb.amap.com/?p=B0FFG1O9GF%2C31.3%2C120.4"));
    }

    #[test]
    fn google_uses_svembed_and_keeps_coordinates() {
        let url = "https://www.google.com/maps/place/%E8%8B%8F%E5%B7%9E%E7%A7%91%E6%8A%80%E5%9F%8E/@31.33588,120.4212151,17z/data=!3m1!4b1";
        let src = map_iframe_src(url).expect("full Google Maps URL must embed");
        assert!(src.contains("output=svembed"), "{src}");
        assert!(src.contains("ll=31.33588,120.4212151"), "{src}");
        assert!(!src.contains("output=embed"), "{src}");
        assert!(
            map_iframe_src("https://maps.google.com/maps?q=x&output=embed")
                .unwrap()
                .contains("output=svembed")
        );
    }
}
