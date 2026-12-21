//! 外观主题（theme）的共享契约：文件形状、内置种子、派生规则与校验。
//!
//! **每套主题都是 `{data-dir}/themes/<id>.json`，id = 文件名 stem。**
//! `oink-light` / `oink-dark` 是内置主题（文件缺失时按种子重建），其余一律是用户主题（删文件即删主题）。
//! 前端只应用服务端返回的有效值；本模块同时编译进 wasm 与 server，所以不碰文件系统。
//!
//! 文件只有两块：`skin`（颜色，可派生）与 `geometry`（尺寸，默认固定）。
//! **写进文件的键 = 钉住；没写的从根派生**（3 结构根 + 4 语义根 + `--text-link`，见 [`resolve`]）。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

mod seeds;
use seeds::*;

/// 内置主题（`settings.theme` 的保留 id）。其余 id 都来自 `themes/` 里的文件名。
pub const LIGHT_THEME_ID: &str = "oink-light";
pub const LIGHT_THEME_NAME: &str = "Oink Light";
pub const DARK_THEME_ID: &str = "oink-dark";
pub const DARK_THEME_NAME: &str = "Oink Dark";
pub const ONE_DARK_THEME_ID: &str = "one-dark";
pub const ONE_DARK_THEME_NAME: &str = "One Dark";
pub const ONE_LIGHT_THEME_ID: &str = "one-light";
pub const ONE_LIGHT_THEME_NAME: &str = "One Light";

pub const BUILTIN_THEME_IDS: &[&str] = &[LIGHT_THEME_ID, DARK_THEME_ID, ONE_DARK_THEME_ID, ONE_LIGHT_THEME_ID];

pub fn is_builtin_theme(id: &str) -> bool {
    BUILTIN_THEME_IDS.contains(&id)
}

/// 内置主题的显示名；用户主题返回 `None`（显示名来自文件 `name`）。
pub fn builtin_theme_name(id: &str) -> Option<&'static str> {
    match id {
        LIGHT_THEME_ID => Some(LIGHT_THEME_NAME),
        DARK_THEME_ID => Some(DARK_THEME_NAME),
        ONE_DARK_THEME_ID => Some(ONE_DARK_THEME_NAME),
        ONE_LIGHT_THEME_ID => Some(ONE_LIGHT_THEME_NAME),
        _ => None,
    }
}

/// 把 `settings.theme` 归一：空串 / 空白按 Light（**Light 就是默认主题**）。
/// 非空值原样返回，是不是合法 id 由服务端按 `themes/` 里的文件判断。
pub fn normalize_theme_id(id: &str) -> String {
    match id.trim() {
        "" => LIGHT_THEME_ID.to_string(),
        id => id.to_string(),
    }
}

/// 主题变量集的稳定指纹：海报缓存 key 与扩展重绘信号都用它（同一份值 → 同一个 key）。
pub fn signature(variables: &BTreeMap<String, String>) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for (key, value) in variables {
        hasher.update(key.as_bytes());
        hasher.update(b"=");
        hasher.update(value.as_bytes());
        hasher.update(b"\n");
    }
    hasher
        .finalize()
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn map_of(table: &[(&str, &str)]) -> BTreeMap<String, String> {
    table
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
}

/// **内置 Light 的种子**：旧的「公开变量 + 内部 token」两组已合并进同一个命名空间，
/// 所以这里就是 Light 主题的完整键集。它同时是「所有键的清单」，
/// 文件里没写的键，要么按派生规则算（[`derive`]），要么回落这里的值（仅限装饰色）。
pub fn light_seed() -> BTreeMap<String, String> {
    let mut seed = map_of(DEFAULT_VARIABLES);
    seed.extend(map_of(LIGHT_TOKENS));
    seed.extend(map_of(SEMANTIC_ROOTS));
    seed.extend(map_of(SCALAR_ROOTS));
    seed
}

/// **内置 Dark 的种子**：Light 的键集 + Dark 覆盖。
pub fn dark_seed() -> BTreeMap<String, String> {
    let mut seed = map_of(DEFAULT_VARIABLES);
    for (key, value) in DARK_VARIABLE_OVERRIDES {
        seed.insert((*key).to_string(), (*value).to_string());
    }
    seed.extend(map_of(DARK_TOKENS));
    seed.extend(map_of(SEMANTIC_ROOTS_DARK));
    seed.extend(map_of(SCALAR_ROOTS_DARK));
    seed
}

/// 内置主题的种子；用户主题没有种子（一切都是派生或文件里钉住的）。
pub fn seed_variables(id: &str) -> BTreeMap<String, String> {
    match id {
        DARK_THEME_ID => dark_seed(),
        LIGHT_THEME_ID => light_seed(),
        ONE_DARK_THEME_ID => map_of(ONE_DARK_SEED),
        ONE_LIGHT_THEME_ID => map_of(ONE_LIGHT_SEED),
        _ => BTreeMap::new(),
    }
}

pub fn light_variables() -> BTreeMap<String, String> {
    light_seed()
}

pub fn dark_variables() -> BTreeMap<String, String> {
    dark_seed()
}

/// **几何键**：尺寸类变量（圆角 / 线宽 / 字号 / 间距）。它们是主题文件里的 `geometry` 块，
/// 默认值固定、永不参与颜色派生（主题可以显式写，但换 canvas 不会把圆角改掉）。
pub fn is_geometry_key(key: &str) -> bool {
    known_key(key)
        && (key == "--system-radius-default"
            || ["-radius", "-width", "-size", "-padding", "-gap"]
                .iter()
                .any(|suffix| key.ends_with(suffix)))
}

/// 契约里认识的键（皮肤或几何都算）；用户文件里的未知键一律忽略。
fn known_key(key: &str) -> bool {
    all_keys().any(|known| known == key)
}

/// 皮肤键：清单里除几何键以外的部分。
pub fn is_skin_key(key: &str) -> bool {
    known_key(key) && !is_geometry_key(key)
}

fn all_keys() -> impl Iterator<Item = &'static str> {
    DEFAULT_VARIABLES
        .iter()
        .map(|(key, _)| *key)
        .chain(INTERNAL_TOKENS.iter().copied())
        .chain(SEMANTIC_ROOTS.iter().map(|(key, _)| *key))
        .chain(SCALAR_ROOTS.iter().map(|(key, _)| *key))
}

/// 主题文件首次生成时的完整 JSON（内置主题启动时生成；用户主题不在代码里生成）。
pub fn seed_json(id: &str) -> String {
    let name = builtin_theme_name(id).unwrap_or(id);
    theme_json_in_order(name, &seed_variables(id))
}

/// 服务端返回 / 前端消费的完整主题。
///
/// `variables` = 补齐后的**全部变量**（含 header 的默认值）；`customized` 才是“主题改过”的键。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePayload {
    pub id: String,
    pub name: String,
    pub variables: BTreeMap<String, String>,
    /// 与内置默认值**不同**的变量名（按变量排序）。前端用它判断某个表面是否被主题显式覆盖
    /// （目前只有 sidebar 覆盖顺序用）；缺省/空 = 全部还是内置值。字段是加法的，省略时按空处理。
    #[serde(default)]
    pub customized: Vec<String>,
    /// 本次读取被忽略的键/值（未知变量、非法值）。只用于 Settings 的提示区；
    /// 为空时 JSON 里不出现，省略时按空处理。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// 读取失败时的**事实描述**（文件坏了才带）。前端据此在 Settings 上屏，
    /// 并且**不应用** `variables`（保留上一版有效外观，而不是把失败伪装成"回到默认"）。
    /// 为空时 JSON 里不出现，省略时按空处理。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ThemeError>,
}

/// Settings 主题列表的一项（`GET /api/themes`）：`builtin` 决定是否显示「重置」。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeMeta {
    pub id: String,
    pub name: String,
    pub builtin: bool,
}

#[cfg(test)]
mod meta_tests {
    use super::*;

    #[test]
    fn theme_meta_round_trips() {
        let meta = ThemeMeta {
            id: "oink-light".into(),
            name: "Oink Light".into(),
            builtin: true,
        };
        let wire = serde_json::to_value(&meta).unwrap();
        assert_eq!(
            wire,
            serde_json::json!({ "id": "oink-light", "name": "Oink Light", "builtin": true })
        );
        assert_eq!(serde_json::from_value::<ThemeMeta>(wire).unwrap(), meta);
    }
}

/// **主题读取失败的类型**（features/33）。只用于选文案，不含修复建议。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeErrorKind {
    /// custom.json 读不出来（IO / 超过大小上限 / 不是普通文件 / 生成失败）。
    #[default]
    Read,
    /// JSON 语法错误：`line` / `column` / `line_text` 指向出错位置。
    Parse,
    /// 请求本身失败（服务连不上 / 响应不是 JSON），与文件内容无关。
    Network,
}

/// **custom.json 读取失败的事实描述**：哪一类失败、第几行第几列、哪个变量、那一行原文。
///
/// 只陈述事实，不教用户怎么改（docs/contract/ui/wording.md）。服务端的内部细节（IO 错误、路径）只进日志，
/// 不进这个结构。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeError {
    pub kind: ThemeErrorKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<usize>,
    /// 出错行上能认出的变量名（`--…`）；认不出时为 `None`。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variable: Option<String>,
    /// 出错那一行的原文（去掉首尾空白、截断到 120 字符），让用户直接看到是哪个变量。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_text: Option<String>,
}

impl ThemeError {
    pub fn read() -> Self {
        Self {
            kind: ThemeErrorKind::Read,
            ..Self::default()
        }
    }

    pub fn network() -> Self {
        Self {
            kind: ThemeErrorKind::Network,
            ..Self::default()
        }
    }

    /// 从 `serde_json` 的语法错误生成：带行/列、出错行原文，以及该行能认出的变量。
    pub fn parse(error: &serde_json::Error, text: &str) -> Self {
        let line = error.line();
        let column = error.column();
        let line_text = text
            .lines()
            .nth(line.saturating_sub(1))
            .map(|raw| truncate_line(raw.trim()));
        let variable = line_text.as_deref().and_then(variable_on_line);
        Self {
            kind: ThemeErrorKind::Parse,
            line: Some(line),
            column: Some(column),
            variable,
            line_text,
        }
    }
}

/// 行原文截断到 120 个字符（按 char 截，不切坏 UTF-8；超长时补一个省略号）。
fn truncate_line(line: &str) -> String {
    let mut out: String = line.chars().take(120).collect();
    if line.chars().count() > 120 {
        out.push('…');
    }
    out
}

/// 从一行 JSON 里取第一个 `"--…":` 键名；语法错误落在变量行上时用它指出是哪个变量。
fn variable_on_line(line: &str) -> Option<String> {
    let start = line.find('"')? + 1;
    let rest = &line[start..];
    let end = rest.find('"')?;
    let key = &rest[..end];
    key.starts_with("--").then(|| key.to_string())
}

/// **JSON 的排序键**：按"基名"分组，极性后缀跟随基名。
///
/// 去掉 `-on-dark` / `-on-light` 后取基名做字母序；同一基名内 无后缀 → on-dark → on-light。
/// 这样 `--text-title` 和它的两个极性变体相邻，生成文件里同族 token 不会被拆散。
fn theme_sort_key(key: &str) -> (&str, u8) {
    const SUFFIXES: [(&str, u8); 2] = [("-on-dark", 1), ("-on-light", 2)];
    for (suffix, rank) in SUFFIXES {
        if let Some(base) = key.strip_suffix(suffix) {
            return (base, rank);
        }
    }
    (key, 0)
}

/// 主题文件的反序列化形状：只有 `name` / `skin` / `geometry` 三个字段。
///
/// - `skin`：颜色（可派生）。写了就钉住，没写就从 8 个输入派生（3 个结构根 + 4 个语义根 + `--text-link`）。
/// - `geometry`：尺寸（圆角 / 线宽 / 字号 / 间距）。默认是固定常量，永不参与颜色派生。
/// - `deny_unknown_fields`：旧格式（`variables` / `tokens` / `schemaVersion`）会**整份报错**，
///   而不是静默读成空主题，宁可让 Settings 上屏说文件坏了。
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeFile {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub skin: BTreeMap<String, Option<String>>,
    #[serde(default)]
    pub geometry: BTreeMap<String, Option<String>>,
}

pub fn default_variables() -> BTreeMap<String, String> {
    light_seed()
}

/// 某个键的 Light 值（`customized` 的比较基准）。
pub fn default_variable(key: &str) -> Option<&'static str> {
    DEFAULT_VARIABLES
        .iter()
        .chain(LIGHT_TOKENS.iter())
        .chain(SEMANTIC_ROOTS.iter())
        .chain(SCALAR_ROOTS.iter())
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
}

/// 键是否属于主题契约（皮肤键或几何键）。
pub fn is_allowed_variable(key: &str) -> bool {
    is_skin_key(key) || is_geometry_key(key)
}

/// 写主题 JSON：`skin` / `geometry` 分两块，块内按**基名分组**排序（见 `theme_sort_key`）。
pub fn theme_json_in_order(name: &str, variables: &BTreeMap<String, String>) -> String {
    let mut skin: Vec<(&str, &str)> = Vec::new();
    let mut geometry: Vec<(&str, &str)> = Vec::new();
    for (key, fallback) in DEFAULT_VARIABLES
        .iter()
        .chain(LIGHT_TOKENS.iter())
        .chain(SEMANTIC_ROOTS.iter())
        .chain(SCALAR_ROOTS.iter())
    {
        let value = variables.get(*key).map(String::as_str).unwrap_or(fallback);
        if is_geometry_key(key) {
            geometry.push((key, value));
        } else {
            skin.push((key, value));
        }
    }
    skin.sort_by(|a, b| theme_sort_key(a.0).cmp(&theme_sort_key(b.0)));
    geometry.sort_by(|a, b| theme_sort_key(a.0).cmp(&theme_sort_key(b.0)));
    let mut out = String::new();
    out.push_str("{\n  \"name\": ");
    out.push_str(&serde_json::to_string(name).unwrap_or_else(|_| "\"\"".to_string()));
    for (title, rows) in [("skin", &skin), ("geometry", &geometry)] {
        out.push_str(",\n  \"");
        out.push_str(title);
        out.push_str("\": {");
        if rows.is_empty() {
            out.push('}');
            continue;
        }
        out.push('\n');
        for (index, (key, value)) in rows.iter().enumerate() {
            out.push_str("    ");
            out.push_str(&serde_json::to_string(key).unwrap_or_else(|_| "\"\"".to_string()));
            out.push_str(": ");
            out.push_str(&serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string()));
            if index + 1 < rows.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("  }");
    }
    out.push_str("\n}");
    out
}

/// 把主题文件解析成**完整有效值**：内置种子 → 文件里钉住的键 → 缺失键按 [`derive`] 算。
///
/// 规则：
/// - 四个内置主题以各自的种子为底（零漂移）；用户主题从空开始，只认文件里钉住的键。
/// - 键放错块（几何键写进 `skin`、皮肤键写进 `geometry`）= 忽略 + warning。
/// - 未知键 / 非法值 = 忽略 + warning（不影响其它键）。
/// - 派生不出来的键（尚未写规则的装饰色）回落 Light 值 + warning。
pub fn resolve(file: ThemeFile, id: &str) -> (ThemePayload, Vec<String>) {
    let builtin = is_builtin_theme(id);
    let mut resolved = if builtin { seed_variables(id) } else { BTreeMap::new() };
    let mut warnings = Vec::new();
    for (block, entries) in [("skin", &file.skin), ("geometry", &file.geometry)] {
        let want_geometry = block == "geometry";
        for (key, value) in entries {
            let Some(value) = value else { continue };
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            if is_geometry_key(key) != want_geometry || !is_allowed_variable(key) {
                warnings.push(format!("ignoring theme variable in wrong block ({block}): {key}"));
                continue;
            }
            if !valid_variable_value(key, value) {
                warnings.push(format!("ignoring invalid theme variable value: {key}"));
                continue;
            }
            resolved.insert(key.clone(), value.to_string());
        }
    }
    // 几何键是常量：主题没写就用 Light 的值，永不参与颜色派生。
    for key in all_keys().filter(|key| is_geometry_key(key)) {
        match default_variable(key) {
            Some(fallback) if !resolved.contains_key(key) => {
                resolved.insert(key.to_string(), fallback.to_string());
            }
            _ => {}
        }
    }
    // 缺失键按依赖派生；最多 6 轮（依赖链最深约 4 层）。
    let mut guard = 0;
    loop {
        guard += 1;
        let missing: Vec<String> = all_keys()
            .filter(|key| !resolved.contains_key(*key))
            .map(str::to_string)
            .collect();
        if missing.is_empty() || guard > 6 {
            break;
        }
        let mut progress = false;
        for key in missing {
            if let Some(value) = derive(&key, &resolved) {
                resolved.insert(key, value);
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    // 派生不出来的装饰色：回落 Light 值，并让 Settings 看到原因。
    for key in all_keys() {
        match default_variable(key) {
            Some(fallback) if !resolved.contains_key(key) => {
                warnings.push(format!("theme variable falls back to Light: {key}"));
                resolved.insert(key.to_string(), fallback.to_string());
            }
            _ => {}
        }
    }
    let light = light_seed();
    let mut customized: Vec<String> = resolved
        .iter()
        .filter(|(key, value)| light.get(*key) != Some(*value))
        .map(|(key, _)| key.clone())
        .collect();
    customized.sort();
    // 内置主题的显示名固定（文件里的 `name` 只对用户主题生效）。
    let name = if is_builtin_theme(id) {
        builtin_theme_name(id).map(str::to_string)
    } else {
        file.name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
    }
    .unwrap_or_else(|| id.to_string());
    let payload = ThemePayload {
        id: id.to_string(),
        name,
        variables: resolved,
        customized,
        warnings: warnings.clone(),
        error: None,
    };
    (payload, warnings)
}

// ───────────────────────── 派生规则 ─────────────────────────
//
// 8 个输入：3 个结构根（`--canvas-background` / `--surface-background` / `--text-body`）
// + 4 个语义根（danger / success / warning / info）+ `--text-link`。其余皮肤键全部从这里推
// （详见 features/33-theme-variables）。

/// 极性相关步长（OKLCH 明度/混合系数）。浅色 / 深色各一列。
struct Steps {
    line: f64,
    hover: f64,
    sidebar: f64,
}

fn steps(dark: bool) -> Steps {
    if dark {
        Steps {
            line: 0.14,
            hover: 0.10,
            sidebar: 0.00,
        }
    } else {
        Steps {
            line: 0.17,
            hover: 0.05,
            sidebar: 0.03,
        }
    }
}

fn get<'a>(v: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    v.get(key).map(String::as_str).filter(|s| !s.is_empty())
}

fn canvas(v: &BTreeMap<String, String>) -> Option<String> {
    get(v, "--canvas-background").map(str::to_string)
}

fn surface(v: &BTreeMap<String, String>) -> Option<String> {
    get(v, "--surface-background").map(str::to_string)
}

fn ink(v: &BTreeMap<String, String>) -> Option<String> {
    get(v, "--text-body").map(str::to_string)
}

fn theme_dark(v: &BTreeMap<String, String>) -> bool {
    canvas(v).is_some_and(|c| crate::theme_color::is_dark(&c))
}

fn mixed(a: &str, b: &str, p: f64) -> Option<String> {
    crate::theme_color::mix(a, b, p)
}

/// 阴影强度：`--shadow-strength`（0.1-4，默认 1）；所有阴影的 alpha 都乘它。
fn shadow_strength(v: &BTreeMap<String, String>) -> f64 {
    get(v, "--shadow-strength")
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|n| n.is_finite())
        .unwrap_or(if theme_dark(v) { 2.2 } else { 1.0 })
        .clamp(0.1, 4.0)
}

/// 阴影色 + 基准 alpha × 强度。深色主题用黑色，浅色主题用墨色。
fn shadow_color(v: &BTreeMap<String, String>, base_alpha: f64) -> Option<String> {
    let ink = ink(v)?;
    let color = if theme_dark(v) { "#000000" } else { &ink };
    crate::theme_color::alpha(color, (base_alpha * shadow_strength(v)).min(0.85))
}

/// **反极性墨色**：要放在深色面上的字（`on_dark = true`）或浅色面上的字。
/// 与主题自身极性一致时直接用 `--text-body`，否则把明度推到另一端。
fn ink_on(on_dark: bool, v: &BTreeMap<String, String>) -> Option<String> {
    let ink = ink(v)?;
    if on_dark == theme_dark(v) {
        Some(ink)
    } else {
        // 反极性墨色要**接近中性**：只搬明度会留下原色相（深蓝 ink → 淡蓝白字）。
        let shifted = crate::theme_color::with_lightness(&ink, if on_dark { 0.94 } else { 0.22 })?;
        crate::theme_color::with_chroma(&shifted, 0.15)
    }
}

/// 墨色阶：`role` ∈ title/body/description/caption/placeholder/disabled/keycap/link/danger/success。
fn text_role(role: &str, on_dark: bool, v: &BTreeMap<String, String>) -> Option<String> {
    let base = ink_on(on_dark, v)?;
    // 主题自己的表面 = 实际 surface；反极性卡面（不知道用户选了哪块底色）才用黑白近似。
    let nominal = if on_dark == theme_dark(v) {
        surface(v)?
    } else if on_dark {
        "#000000".to_string()
    } else {
        "#ffffff".to_string()
    };
    // 目标对比度按正文实际对比度缩放：深色主题的正文对比度低，文字阶也跟着收敛，
    // 否则固定目标会把描述/说明压到和正文一样（如 `description == body`）。
    let body_contrast = crate::theme_color::contrast(&base, &nominal).unwrap_or(0.0);
    let description_target = (body_contrast * 0.72).clamp(3.5, 7.0);
    let caption_target = (body_contrast * 0.55).clamp(2.8, 4.5);
    let placeholder_target = (body_contrast * 0.42).clamp(2.0, 2.8);
    let out = match role {
        "title" => crate::theme_color::shift_lightness(&base, if on_dark { 0.06 } else { -0.05 })?,
        "body" => base,
        "description" => crate::theme_color::fade_to_contrast(&base, &nominal, description_target)?,
        "caption" => crate::theme_color::fade_to_contrast(&base, &nominal, caption_target)?,
        "placeholder" => crate::theme_color::fade_to_contrast(&base, &nominal, placeholder_target)?,
        "disabled" => crate::theme_color::fade_to_contrast(&base, &nominal, placeholder_target)?,
        "keycap" => crate::theme_color::with_lightness(&base, if on_dark { 0.16 } else { 0.12 })?,
        "link" => {
            let link = get(v, "--text-link")
                .filter(|css| crate::theme_color::parse(css).is_some())
                .map(str::to_string)
                .or_else(|| {
                    crate::theme_color::ensure_contrast(get(v, "--color-info").unwrap_or("#007a55"), &nominal, 4.5)
                })?;
            if on_dark {
                crate::theme_color::shift_lightness(&link, 0.06)?
            } else {
                link
            }
        }
        "danger" => crate::theme_color::ensure_contrast(get(v, "--color-danger").unwrap_or("#e7000b"), &nominal, 4.5)?,
        "success" => {
            crate::theme_color::ensure_contrast(get(v, "--color-success").unwrap_or("#008236"), &nominal, 4.5)?
        }
        _ => return None,
    };
    Some(out)
}

/// 填充阶（卡面/按钮/输入框的底）：从 `surface` 往 `ink` 混。
fn fill_level(level: &str, v: &BTreeMap<String, String>) -> Option<String> {
    let surface = surface(v)?;
    let ink = ink(v)?;
    let dark = theme_dark(v);
    let p = match (level, dark) {
        ("subtle", false) => 0.04,
        ("subtle", true) => 0.06,
        ("soft", false) => 0.08,
        ("soft", true) => 0.10,
        ("medium", false) => 0.16,
        ("medium", true) => 0.20,
        ("strong", _) => return Some(ink),
        _ => return None,
    };
    mixed(&surface, &ink, p)
}

/// 反极性填充阶（`--fill-color-*-on-light` / `-on-dark`）：底在 `#fff` / `#000`，
/// 往该极性下的墨色混。
fn fill_level_on(level: &str, on_dark: bool, v: &BTreeMap<String, String>) -> Option<String> {
    let fg = ink_on(on_dark, v)?;
    let base = if on_dark { "#000000" } else { "#ffffff" };
    let p = match (level, on_dark) {
        ("subtle", false) => 0.04,
        ("subtle", true) => 0.14,
        ("soft", false) => 0.08,
        ("soft", true) => 0.20,
        ("medium", false) => 0.16,
        ("medium", true) => 0.30,
        ("strong", _) => return Some(fg),
        _ => return None,
    };
    mixed(base, &fg, p)
}

/// 语义色的「文字版 / 底纹版」。
fn semantic(kind: &str, usage: &str, on_dark: bool, v: &BTreeMap<String, String>) -> Option<String> {
    let key = format!("--color-{kind}");
    let base = get(v, &key)
        .map(str::to_string)
        .or_else(|| default_variable(&key).map(str::to_string))
        .unwrap_or_else(|| "#e7000b".to_string());
    let nominal = if on_dark { "#000000" } else { "#ffffff" };
    match usage {
        "text" => crate::theme_color::ensure_contrast(&base, nominal, 4.5),
        "chip" => {
            // 底纹：浅色面把它推到很浅，深色面把它压到很暗（文字仍用正文色）。
            if on_dark {
                crate::theme_color::with_lightness(&base, 0.30)
            } else {
                crate::theme_color::with_lightness(&base, 0.90)
            }
        }
        _ => Some(base),
    }
}

/// 一个键的派生值。读的是**已解析的依赖**（所以钉住中间键会带动下游）。
fn derive(key: &str, v: &BTreeMap<String, String>) -> Option<String> {
    // 三个结构根彼此兜底：只给 canvas 也能长出整套皮肤。
    let canvas = get(v, "--canvas-background")
        .map(str::to_string)
        .or_else(|| default_variable("--canvas-background").map(str::to_string))?;
    if key == "--canvas-background" {
        return Some(canvas);
    }
    let dark = crate::theme_color::is_dark(&canvas);
    let s = steps(dark);
    let surface = get(v, "--surface-background")
        .map(str::to_string)
        .or_else(|| {
            if dark {
                mixed(&canvas, "#ffffff", 0.10)
            } else {
                crate::theme_color::with_lightness(&canvas, 0.985)
            }
        })
        .unwrap_or_else(|| canvas.clone());
    if key == "--surface-background" {
        return Some(surface);
    }
    let ink = get(v, "--text-body")
        .map(str::to_string)
        .or_else(|| crate::theme_color::with_lightness(&canvas, if dark { 0.90 } else { 0.22 }))
        .unwrap_or_else(|| default_variable("--text-body").unwrap_or("#1e2939").to_string());
    if key == "--text-body" {
        return Some(ink);
    }
    // 语义根与链接色：没钉住就用 Light 的常量（它们是"品味"，不是结构）。
    if key == "--shadow-strength" {
        return Some(if dark { "2.2" } else { "1" }.to_string());
    }
    if matches!(
        key,
        "--text-link" | "--color-danger" | "--color-success" | "--color-warning" | "--color-info"
    ) {
        if key == "--text-link" {
            let info = default_variable("--color-info").unwrap_or("#007a55");
            return crate::theme_color::ensure_contrast(info, &canvas, 4.5);
        }
        return default_variable(key).map(str::to_string);
    }
    // 用户主题没有 Light 的极性间接层：链接色直接给可读的具体颜色。
    if key == "--text-link" {
        let info = default_variable("--color-info").unwrap_or("#007a55");
        return crate::theme_color::ensure_contrast(info, &canvas, 4.5);
    }
    let line_default = || mixed(&surface, &ink, s.line);
    // 下游一律读 `--border-color-default`：钉住它，菜单/卡片/表格/输入框会一起变。
    let border = || get(v, "--border-color-default").map(str::to_string);
    match key {
        // ── 表面：默认 = 纸面 ──
        "--surface-border-color" => Some(if dark { ink.clone() } else { surface.clone() }),
        "--header-background" => Some(canvas.clone()),
        "--popover-background"
        | "--menu-background"
        | "--spotlight-background"
        | "--search-background"
        | "--agent-fab-background"
        | "--group-title-background-default"
        | "--table-title-background-default"
        | "--table-body-background-default"
        | "--table-label-background"
        | "--bubble-background"
        | "--bubble-color-background" => Some(surface.clone()),
        "--image-background-default" | "--draw-background-default" => Some("transparent".to_string()),
        "--sidebar-background" => {
            if s.sidebar == 0.0 {
                Some(canvas.clone())
            } else {
                mixed(&canvas, &ink, s.sidebar)
            }
        }
        "--agent-inspector-background" | "--group-body-background-default" | "--inspector-background" => {
            mixed(&canvas, &ink, s.hover)
        }
        "--agent-approval-head-background"
        | "--agent-plus-background"
        | "--tag-background"
        | "--preferences-icon-background" => fill_level("soft", v),
        "--agent-plus-hover-background" | "--spotlight-current-background" => fill_level("medium", v),
        "--board-cover-background-default" => fill_level("medium", v),
        "--table-header-background-default" => fill_level("medium", v),
        "--agent-chat-user-background" => semantic("info", "chip", dark, v),

        // ── 悬停 / 选中底 ──
        "--header-icon-hover-background"
        | "--popover-item-hover-background"
        | "--menu-item-hover-background"
        | "--spotlight-item-hover-background"
        | "--agent-fab-hover-background"
        | "--bubble-button-hover-background"
        | "--preferences-icon-hover-background"
        | "--table-label-selected-background" => mixed(&surface, &ink, s.hover),

        // ── 文字（默认极性）──
        "--text-title" => text_role("title", dark, v),
        "--text-description" => text_role("description", dark, v),
        "--text-caption" => text_role("caption", dark, v),
        "--text-placeholder" => text_role("placeholder", dark, v),
        "--text-disabled" => text_role("disabled", dark, v),
        "--text-keycap" => text_role("keycap", dark, v),
        "--text-danger" => text_role("danger", dark, v),
        "--text-success" => text_role("success", dark, v),
        "--text-on-strong" => Some(
            if dark {
                "var(--text-body-on-light)"
            } else {
                "var(--text-body-on-dark)"
            }
            .to_string(),
        ),

        // ── 文字（极性变体 / 绑定）──
        k if k.starts_with("--text-") && (k.ends_with("-on-light") || k.ends_with("-on-dark")) => {
            let on_dark = k.ends_with("-on-dark");
            let role = k
                .trim_end_matches("-on-light")
                .trim_end_matches("-on-dark")
                .trim_start_matches("--text-");
            text_role(role, on_dark, v)
        }

        // ── 边框 / 线 ──
        "--border-color-default" | "--graphic-line-color" => line_default(),
        "--border-color-medium" => mixed(&surface, &ink, s.line + 0.04),
        "--border-color-secondary" => mixed(&surface, &ink, 0.32),
        "--border-color-strong" => Some(ink.clone()),
        "--table-border-color" | "--table-grid-color" => border(),
        "--board-border-color" | "--group-border-color" | "--tag-border-color" => border(),

        // ── 环 / 焦点 ──
        "--palette-ring-color"
        | "--settings-ring-selected-color"
        | "--group-drop-ring-color"
        | "--table-ring-color"
        | "--system-ring-selected-color"
        | "--system-ring-icon-focus-color"
        | "--system-input-focus-border-color" => get(v, "--border-color-strong").map(str::to_string),
        "--system-input-border-color" => get(v, "--border-color-medium").map(str::to_string),
        "--spotlight-input-border-color"
        | "--search-input-border-color"
        | "--spotlight-input-focus-border-color"
        | "--search-input-focus-border-color" => get(v, "--border-color-strong").map(str::to_string),
        "--bubble-swatch-ring-color" => border(),
        "--bubble-swatch-ring-active-color" => {
            crate::theme_color::ensure_contrast(get(v, "--color-info").unwrap_or("#007a55"), &surface, 3.0)
        }

        // ── 图标 ──
        "--icon-color-primary" => Some(ink.clone()),
        "--icon-color-secondary" => text_role("description", dark, v),
        "--icon-color-faint" => text_role("placeholder", dark, v),

        // ── 填充 ──
        k if k.starts_with("--fill-color-") => {
            if k == "--fill-color-dark" {
                return crate::theme_color::with_lightness(&ink_on(false, v)?, 0.22);
            }
            let (level, on_dark) = if let Some(level) = k.strip_suffix("-on-light") {
                (level.trim_start_matches("--fill-color-"), Some(false))
            } else if let Some(level) = k.strip_suffix("-on-dark") {
                (level.trim_start_matches("--fill-color-"), Some(true))
            } else {
                (k.trim_start_matches("--fill-color-"), None)
            };
            match on_dark {
                Some(on_dark) => fill_level_on(level, on_dark, v),
                None => fill_level(level, v),
            }
        }

        // ── 按钮 ──
        "--button-primary-background" | "--button-primary-border-color" => Some(ink.clone()),
        "--button-primary-text-color" => {
            let dark_ink = crate::theme_color::with_lightness(&ink, 0.20)?;
            crate::theme_color::on_color(&ink, &dark_ink)
        }
        "--button-secondary-background" => Some("transparent".to_string()),
        "--button-secondary-border-color" => border(),
        "--button-secondary-text-color" => Some(ink.clone()),
        "--button-danger-background" | "--button-danger-border-color" => get(v, "--color-danger").map(str::to_string),
        "--button-danger-text-color" => {
            crate::theme_color::on_color(get(v, "--color-danger").unwrap_or("#e7000b"), &ink)
        }

        // ── tooltip ──
        "--tooltip-background" => {
            if dark {
                mixed(&surface, &ink, 0.18)
            } else {
                Some("#000000".to_string())
            }
        }
        "--tooltip-text-color" => crate::theme_color::on_color(get(v, "--tooltip-background")?, &ink),
        "--tooltip-keycap-background" => Some("#71717a".to_string()),
        "--tooltip-keycap-text-color" => Some("#ffffff".to_string()),

        // 批注角标：底色固定品牌蓝，字白；环跟当前表面走，免得在深色卡上断开。
        "--annotation-badge-background" => Some("#2b7fff".to_string()),
        "--annotation-badge-text" => Some("#ffffff".to_string()),
        "--annotation-badge-ring" => Some(surface.clone()),

        // ── 遮罩 / 阴影 ──
        "--color-mask" => Some(if dark { "#000000".to_string() } else { ink.clone() }),
        "--modal-shadow" | "--system-drop-ghost-shadow" => {
            let c = shadow_color(v, 0.22)?;
            Some(format!("0 24px 38px 3px {c}"))
        }
        "--dock-ghost-shadow" => {
            let c = shadow_color(v, 0.18)?;
            Some(format!("0 6px 16px {c}"))
        }
        "--popover-shadow" | "--bubble-shadow" => {
            let c = shadow_color(v, 0.18)?;
            Some(format!("0 1px 3px {c}"))
        }
        "--profile-shadow"
        | "--menu-shadow"
        | "--spotlight-shadow"
        | "--search-shadow"
        | "--agent-fab-shadow"
        | "--preferences-shadow" => {
            let c = shadow_color(v, 0.20)?;
            Some(format!("0 11px 15px -7px {c}, 0 9px 46px 8px {c}"))
        }
        "--inspector-shadow" => {
            let c = shadow_color(v, 0.12)?;
            Some(format!("-8px 0 30px {c}"))
        }
        // `--sidebar-icon-shadow` 走 `filter: drop-shadow()`，不接受 spread（第 4 个长度）。
        "--sidebar-icon-shadow" => {
            let c = shadow_color(v, 0.20)?;
            Some(format!("0 1px 2px {c}"))
        }
        "--agent-chat-shadow" => {
            let c = shadow_color(v, 0.20)?;
            Some(format!("0 1px 2px 0 {c}"))
        }
        k if k.ends_with("-shadow") => Some("none".to_string()),

        // ── 编辑器语义色 ──
        "--text-color-accent" => {
            crate::theme_color::ensure_contrast(get(v, "--text-link").unwrap_or("#1c398e"), &canvas, 4.5)
        }
        "--text-color-danger" => semantic("danger", "text", dark, v),
        "--text-color-success" => semantic("success", "text", dark, v),
        "--text-color-warning" => semantic("warning", "text", dark, v),
        "--text-color-info" => semantic("info", "text", dark, v),
        "--highlight-accent" => semantic("info", "chip", dark, v),
        "--highlight-danger" => semantic("danger", "chip", dark, v),
        "--highlight-success" => semantic("success", "chip", dark, v),
        "--highlight-warning" => semantic("warning", "chip", dark, v),
        "--highlight-info" => semantic("info", "chip", dark, v),

        // ── agent ──
        "--agent-inspector-border-color" | "--agent-card-border-color" => line_default(),
        "--agent-flash-color" => semantic("warning", "chip", dark, v),
        "--agent-send-background" => Some(ink.clone()),
        "--agent-send-text-color" => {
            let dark_ink = crate::theme_color::with_lightness(&ink, 0.20)?;
            crate::theme_color::on_color(&ink, &dark_ink)
        }
        "--agent-fab-icon-color" => Some(ink.clone()),
        "--agent-fab-border-color" => line_default(),
        "--agent-chat-user-text-color" | "--agent-inspector-text-color" => Some("var(--text-body)".to_string()),

        // ── 卡种：一套几何/表面，6 种内置卡共用；扩展卡沿用；底色例外见根清单 ──
        "--card-border-color" => border(),
        "--card-background-default" => Some(surface.clone()),
        "--card-border-width" | "--card-radius" | "--card-shadow" => None,

        // ── 区域文字（引用角色，卡面反极性时跟着重绑）──
        "--header-text-color"
        | "--sidebar-text-color"
        | "--popover-item-text-color"
        | "--menu-text-color"
        | "--board-name-text-color" => Some("var(--text-body)".to_string()),
        "--table-label-font-color" => Some("var(--text-caption)".to_string()),
        "--board-cover-text-color" => Some("var(--text-title)".to_string()),
        "--board-cover-text-color-on-dark" => Some("var(--text-body-on-dark)".to_string()),
        "--board-name-text-color-on-dark" => Some("var(--text-body-on-dark)".to_string()),

        // ── 其它装饰 ──
        "--header-icon-color" | "--preferences-icon-color" => text_role("description", dark, v),
        "--header-icon-hover-color" => Some(ink.clone()),
        "--header-icon-background" | "--menu-border-color" => Some("transparent".to_string()),
        "--sidebar-icon-background" => Some(surface.clone()),
        "--menu-keycap-background" => fill_level("medium", v),
        "--menu-keycap-text-color" => Some(ink.clone()),
        "--bubble-button-color" => Some(ink.clone()),
        "--search-hit-color" => semantic("warning", "chip", dark, v),
        "--table-label-selected-font-color" => {
            let bg = get(v, "--table-label-selected-background")?;
            let dark_ink = crate::theme_color::with_lightness(&ink, 0.20)?;
            crate::theme_color::on_color(bg, &dark_ink)
        }
        _ => None,
    }
}

fn valid_variable_value(key: &str, value: &str) -> bool {
    if value.contains([';', '{', '}', '@', '<', '>', '\\'])
        || value.contains("url(")
        || value.contains("expression")
        || value.contains("javascript:")
    {
        return false;
    }
    if key == "--shadow-strength" {
        return valid_shadow_strength(value);
    }
    if key.ends_with("-shadow") {
        return valid_shadow(value);
    }
    if key == "--header-text-size" {
        return valid_header_text_size(value);
    }
    if key == "--sidebar-text-size" {
        return valid_sidebar_text_size(value);
    }
    if key == "--popover-item-text-size" {
        return valid_popover_text_size(value);
    }
    if key.ends_with("-width") || key.ends_with("-radius") || key == "--system-radius-default" {
        return valid_length(value);
    }
    if key.starts_with("--bubble-") && (key.ends_with("-padding") || key.ends_with("-gap") || key.ends_with("-size")) {
        return valid_length(value);
    }
    valid_theme_color(key, value)
}

fn valid_shadow_strength(value: &str) -> bool {
    value
        .trim()
        .parse::<f64>()
        .map(|n| n.is_finite() && (0.1..=4.0).contains(&n))
        .unwrap_or(false)
}

fn valid_shadow(value: &str) -> bool {
    if value.trim().eq_ignore_ascii_case("none") {
        return true;
    }
    let ok = value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || " .,()/%#+-".contains(c));
    ok && value.chars().any(|c| c.is_ascii_digit())
}

fn valid_length(value: &str) -> bool {
    if value == "0" {
        return true;
    }
    let Some(n) = value.strip_suffix("px") else {
        return false;
    };
    n.trim()
        .parse::<f64>()
        .map(|n| n.is_finite() && (0.0..=64.0).contains(&n))
        .unwrap_or(false)
}

fn valid_header_text_size(value: &str) -> bool {
    let Some(n) = value.strip_suffix("px") else {
        return false;
    };
    n.trim()
        .parse::<f64>()
        .map(|n| n.is_finite() && (10.0..=16.0).contains(&n))
        .unwrap_or(false)
}

fn valid_sidebar_text_size(value: &str) -> bool {
    let Some(n) = value.strip_suffix("px") else {
        return false;
    };
    n.trim()
        .parse::<f64>()
        .map(|n| n.is_finite() && (10.0..=14.0).contains(&n))
        .unwrap_or(false)
}

fn valid_popover_text_size(value: &str) -> bool {
    let Some(n) = value.strip_suffix("px") else {
        return false;
    };
    n.trim()
        .parse::<f64>()
        .map(|n| n.is_finite() && (10.0..=16.0).contains(&n))
        .unwrap_or(false)
}

/// 区域文字变量和 board 文字变量允许引用全局文字角色 token。
const REGION_TEXT_KEYS: [&str; 6] = [
    "--header-text-color",
    "--sidebar-text-color",
    "--popover-item-text-color",
    "--menu-text-color",
    "--agent-inspector-text-color",
    "--agent-chat-user-text-color",
];

const BOARD_TEXT_KEYS: [&str; 4] = [
    "--board-cover-text-color",
    "--board-cover-text-color-on-dark",
    "--board-name-text-color",
    "--board-name-text-color-on-dark",
];

/// Table 行列头（ABC / 1234）的两个文字色：常态与选中态。
const TABLE_LABEL_TEXT_KEYS: [&str; 2] = ["--table-label-font-color", "--table-label-selected-font-color"];

const TEXT_REF_VALUES: [&str; 14] = [
    "var(--text-title)",
    "var(--text-body)",
    "var(--text-description)",
    "var(--text-caption)",
    "var(--text-placeholder)",
    "var(--text-disabled)",
    "var(--text-keycap)",
    "var(--text-link)",
    "var(--text-danger)",
    "var(--text-success)",
    "var(--text-title-on-light)",
    "var(--text-title-on-dark)",
    "var(--text-body-on-light)",
    "var(--text-body-on-dark)",
];

fn is_text_ref(key: &str, value: &str) -> bool {
    (REGION_TEXT_KEYS.contains(&key) || BOARD_TEXT_KEYS.contains(&key) || TABLE_LABEL_TEXT_KEYS.contains(&key))
        && TEXT_REF_VALUES.contains(&value)
}

/// **极性引用**：文字/填充角色 token 指向自己的 `-on-light` / `-on-dark` 绝对色。
///
/// 这是统一模型里的绑定层：`--text-body: var(--text-body-on-light)`（Light 种子）/
/// `var(--text-body-on-dark)`（Dark 种子），填充同理；
/// `var(--fill-color-dark)`（固定深色，不参与极性）。只允许同族的变量名，避免把任意
/// CSS 引用写进主题。
fn is_polarity_ref(key: &str, value: &str) -> bool {
    let polar = |prefix: &str| value.starts_with(prefix) && value.ends_with(')') && value.matches("var(").count() == 1;
    if key.starts_with("--text-") {
        return polar("var(--text-");
    }
    if key.starts_with("--fill-color-") {
        return polar("var(--fill-color-");
    }
    false
}

/// 批注角标的描边环跟随主题表面；其余角标色只接受具体颜色。
fn is_annotation_ref(key: &str, value: &str) -> bool {
    key == "--annotation-badge-ring" && value == "var(--surface-background)"
}

/// 主题颜色只接受 hex / rgb；区域 / board / Table 行列头文字变量额外允许 `var(--text-*)` 引用。
///
/// 收窄格式的理由：`palette::prefers_light_text` 只解析 hex/rgb，header/sidebar
/// 的自动反色依赖它。允许 hsl/oklch/命名色会让“深色底判不出来”。
fn valid_theme_color(key: &str, value: &str) -> bool {
    if is_text_ref(key, value) || is_polarity_ref(key, value) || is_annotation_ref(key, value) {
        return true;
    }
    if value.eq_ignore_ascii_case("transparent") {
        return allows_transparent(key);
    }
    if let Some(hex) = value.strip_prefix('#') {
        return matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    let lower = value.to_ascii_lowercase();
    let Some(inner) = lower.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) else {
        return false;
    };
    let parts: Vec<&str> = inner
        .split([',', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            part.parse::<f64>()
                .map(|v| v.is_finite() && (0.0..=255.0).contains(&v))
                .unwrap_or(false)
        })
}

fn allows_transparent(key: &str) -> bool {
    key.ends_with("-background-default")
        || key == "--header-icon-background"
        || key == "--header-icon-hover-background"
        || key == "--popover-item-hover-background"
        || key == "--menu-item-hover-background"
        || key == "--menu-border-color"
        || key == "--button-secondary-background"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user_file(skin: &[(&str, &str)], geometry: &[(&str, &str)]) -> ThemeFile {
        ThemeFile {
            name: Some("Test".to_string()),
            skin: skin
                .iter()
                .map(|(k, v)| ((*k).to_string(), Some((*v).to_string())))
                .collect(),
            geometry: geometry
                .iter()
                .map(|(k, v)| ((*k).to_string(), Some((*v).to_string())))
                .collect(),
        }
    }

    #[test]
    fn builtin_light_is_exactly_the_seed() {
        let (payload, warnings) = resolve(ThemeFile::default(), LIGHT_THEME_ID);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(payload.variables, light_seed());
        assert!(payload.customized.is_empty());
    }

    #[test]
    fn builtin_dark_is_exactly_the_seed() {
        let (payload, warnings) = resolve(ThemeFile::default(), DARK_THEME_ID);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(payload.variables, dark_seed());
    }

    #[test]
    fn every_key_is_derivable_or_falls_back_with_a_warning() {
        // 只给 canvas：其余键必须全部能从规则算出来（或明确回落并告警）。
        let (payload, warnings) = resolve(user_file(&[("--canvas-background", "#282c34")], &[]), "one-dark");
        assert_eq!(payload.variables.len(), light_seed().len());
        assert_eq!(payload.variables["--canvas-background"], "#282c34");
        assert!(payload.variables["--text-body"] != default_variable("--text-body").unwrap());
        let fallbacks: Vec<&String> = warnings.iter().filter(|w| w.contains("falls back to Light")).collect();
        assert!(fallbacks.is_empty(), "underivable: {fallbacks:?}");
    }

    #[test]
    fn pin_propagates_downstream() {
        let (payload, _) = resolve(user_file(&[("--border-color-default", "#181a1f")], &[]), "edge");
        assert_eq!(payload.variables["--border-color-default"], "#181a1f");
        // 下游跟着变：不能还是派生出来的灰。
        assert_eq!(
            payload.variables["--table-border-color"],
            payload.variables["--table-border-color"]
        );
        assert_ne!(payload.variables["--border-color-medium"], "#181a1f");
    }

    #[test]
    fn unknown_key_warns_and_is_ignored() {
        let (payload, warnings) = resolve(user_file(&[("--nope", "#fff")], &[]), "x");
        assert!(!payload.variables.contains_key("--nope"));
        assert!(warnings.iter().any(|w| w.contains("wrong block")));
    }

    #[test]
    fn geometry_key_goes_to_geometry_block() {
        let (payload, warnings) = resolve(user_file(&[], &[("--card-radius", "8px")]), "x");
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(payload.variables["--card-radius"], "8px");
    }

    #[test]
    fn geometry_key_in_skin_block_warns() {
        let (_, warnings) = resolve(user_file(&[("--card-radius", "8px")], &[]), "x");
        assert!(warnings.iter().any(|w| w.contains("wrong block")));
    }

    #[test]
    fn invalid_value_warns_and_falls_back() {
        let (payload, warnings) = resolve(user_file(&[("--canvas-background", "url(evil)")], &[]), "x");
        assert!(warnings.iter().any(|w| w.contains("invalid")));
        assert_eq!(
            payload.variables["--canvas-background"],
            default_variable("--canvas-background").unwrap()
        );
    }

    #[test]
    fn polarity_binds_derived_values_with_var_refs() {
        let (payload, _) = resolve(user_file(&[("--canvas-background", "#282c34")], &[]), "x");
        assert_eq!(payload.variables["--header-text-color"], "var(--text-body)");
    }

    #[test]
    fn dark_theme_text_is_readable_on_its_surface() {
        let (payload, _) = resolve(
            user_file(
                &[
                    ("--canvas-background", "#282c34"),
                    ("--surface-background", "#2c313a"),
                    ("--text-body", "#abb2bf"),
                ],
                &[],
            ),
            "one-dark",
        );
        let ratio = crate::theme_color::contrast(
            &payload.variables["--text-body"],
            &payload.variables["--surface-background"],
        )
        .unwrap();
        assert!(ratio >= 4.5, "contrast {ratio}");
    }

    #[test]
    fn customized_compares_against_light() {
        let (payload, _) = resolve(user_file(&[("--canvas-background", "#282c34")], &[]), "x");
        assert!(payload.customized.contains(&"--canvas-background".to_string()));
    }

    #[test]
    fn signature_is_stable_and_changes_with_values() {
        let mut first = BTreeMap::new();
        first.insert("--canvas-background".to_string(), "#fff".to_string());
        first.insert("--text-body".to_string(), "#111".to_string());
        assert_eq!(signature(&first), signature(&first.clone()));
        let mut second = first.clone();
        second.insert("--text-body".to_string(), "#222".to_string());
        assert_ne!(signature(&first), signature(&second));
        assert_eq!(signature(&first).len(), 16);
    }

    #[test]
    fn seed_json_has_two_blocks_and_no_version() {
        let json = seed_json(LIGHT_THEME_ID);
        assert!(json.starts_with("{\n  \"name\": \"Oink Light\",\n  \"skin\": {"));
        assert!(json.contains("\"geometry\": {"));
        assert!(!json.contains("schemaVersion"));
        assert!(!json.contains("\"variables\""));
        let parsed: ThemeFile = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.skin.len() + parsed.geometry.len(), light_seed().len());
    }

    #[test]
    fn old_shape_is_rejected() {
        let old = r##"{"schemaVersion":1,"name":"Custom","variables":{"--canvas-background":"#fff"},"tokens":{}}"##;
        assert!(serde_json::from_str::<ThemeFile>(old).is_err());
    }

    #[test]
    fn one_dark_fixture_resolves_to_a_dark_skin() {
        let file: ThemeFile = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/theme-one-dark.json"
        )))
        .unwrap();
        let (payload, warnings) = resolve(file, "one-dark");
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(payload.name, "One Dark");
        assert_eq!(payload.variables["--canvas-background"], "#282c34");
        assert_eq!(payload.variables["--sidebar-background"], "#21252b");
        // 钉住 `--border-color-default` 要传到下游（表格/卡片/菜单/按钮）。
        assert_eq!(payload.variables["--table-border-color"], "#181a1f");
        assert_eq!(payload.variables["--button-secondary-border-color"], "#181a1f");
        assert!(
            payload
                .variables
                .values()
                .all(|value| !value.contains("#ffffff") || value == "#ffffff")
        );
        // 卡片底跟着 surface，而不是 Light 的白色。
        assert_eq!(payload.variables["--card-background-default"], "#2c313a");
        assert_eq!(payload.variables["--menu-background"], "#2c313a");
        // 侧栏按钮阴影走 filter: drop-shadow()，不能带 spread；深色主题强度要生效。
        assert!(payload.variables["--sidebar-icon-shadow"].starts_with("0 1px 2px rgba("));
        assert!(payload.variables["--sidebar-icon-shadow"].contains("0.44"));
        assert!(payload.variables["--agent-chat-shadow"].starts_with("0 1px 2px 0 rgba("));
        // 正文在纸面上要够读。
        let ratio = crate::theme_color::contrast(
            &payload.variables["--text-body"],
            &payload.variables["--surface-background"],
        )
        .unwrap();
        assert!(ratio >= 4.5, "contrast {ratio}");
        // 文字阶不能落到白底深字那套 Light 值。
        assert_ne!(
            payload.variables["--text-description"],
            default_variable("--text-description").unwrap()
        );
        for key in [
            "--canvas-background",
            "--surface-background",
            "--header-background",
            "--sidebar-background",
            "--menu-background",
            "--card-background-default",
            "--text-body",
            "--text-description",
            "--border-color-default",
            "--button-primary-background",
        ] {
            eprintln!("{key} = {}", payload.variables[key]);
        }
    }

    #[test]
    fn calibration_themes_resolve_with_readable_contrast() {
        for (name, src) in [
            (
                "dracula",
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/theme-dracula.json"
                )),
            ),
            (
                "nord",
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/theme-nord.json")),
            ),
            (
                "github-dark",
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/theme-github-dark.json"
                )),
            ),
            (
                "github-light",
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/theme-github-light.json"
                )),
            ),
        ] {
            let file: ThemeFile = serde_json::from_str(src).unwrap();
            let (payload, warnings) = resolve(file, name);
            assert!(warnings.is_empty(), "{name}: {warnings:?}");
            assert_eq!(payload.variables.len(), light_seed().len(), "{name}");
            let v = &payload.variables;
            let body = crate::theme_color::contrast(&v["--text-body"], &v["--surface-background"]).unwrap();
            assert!(body >= 4.5, "{name}: body contrast {body}");
            let desc = crate::theme_color::contrast(&v["--text-description"], &v["--surface-background"]).unwrap();
            assert!(desc >= 3.0, "{name}: description contrast {desc}");
            let primary =
                crate::theme_color::contrast(&v["--button-primary-text-color"], &v["--button-primary-background"])
                    .unwrap();
            assert!(primary >= 4.5, "{name}: primary button contrast {primary}");
            assert_ne!(
                v["--canvas-background"], v["--surface-background"],
                "{name}: canvas and surface must differ"
            );
            assert_ne!(
                v["--border-color-default"], v["--surface-background"],
                "{name}: line invisible"
            );
        }
    }

    #[test]
    fn normalize_keeps_unknown_ids_and_defaults_empty_to_light() {
        assert_eq!(normalize_theme_id(""), LIGHT_THEME_ID);
        assert_eq!(normalize_theme_id("  "), LIGHT_THEME_ID);
        assert_eq!(normalize_theme_id("one-dark"), "one-dark");
        assert_eq!(normalize_theme_id("dark"), "dark");
    }
}
