//! 跨端共享的 id / 封面前缀与构造器；消费方不得另写字面量（`check-id-namespaces` 会挡）。

/// 撤销合并键的目标前缀（`card:<卡 id>`）：同一张卡上的连续样式修改合并成一条撤销。
pub const CARD_REF_PREFIX: &str = "card:";

/// `card:<id>` 目标串（撤销合并键用）。
pub fn card_ref(card_id: &str) -> String {
    format!("{CARD_REF_PREFIX}{card_id}")
}

/// 本机附件 id 前缀（`asset:<附件 id>`）：画板封面串带它，图片卡的 `data.assetId` 是裸 id；
/// 写入与读取（`oink-canvas/ui/src/board.rs` 渲染、服务端封面解析 / 深复制）必须用同一份。
pub const ASSET_ID_PREFIX: &str = "asset:";

/// `asset:<附件 id>`（画板封面串）。
pub fn asset_ref(asset_id: &str) -> String {
    format!("{ASSET_ID_PREFIX}{asset_id}")
}

/// 从封面串里取附件 id（不是 `asset:` 前缀 → `None`）。
pub fn asset_ref_id(icon: &str) -> Option<&str> {
    icon.strip_prefix(ASSET_ID_PREFIX)
}

/// 品牌图标 asset 的 id 前缀：封面渲染据此区分单色 SVG 与位图；只有 `oink-core/src/server/transport/routes/brand.rs`
/// 建 asset 时加前缀、`oink-canvas/ui/src/board.rs` 判前缀。不用 payload 的 `mime`：id 随导出/导入/快照一起走。
pub const BRAND_ASSET_PREFIX: &str = "brand-";

/// 这枚附件是不是品牌图标（见 [`BRAND_ASSET_PREFIX`]）。
pub fn is_brand_asset(asset_id: &str) -> bool {
    asset_id.starts_with(BRAND_ASSET_PREFIX)
}

/// 最近使用的 scope：v1 只有画板封面；服务端校验与前端请求共用。
pub const RECENT_SCOPE_BOARD_ICON: &str = "board.icon";

/// 画板文字封面前缀（`text:<内容>`）：写入与读取一律走下面三个函数，不要在别处再写 `"text:"` 字面量。
pub const TEXT_ICON_PREFIX: &str = "text:";

/// 是不是文字封面（`text:...`）。
pub fn is_text_icon(icon: &str) -> bool {
    icon.starts_with(TEXT_ICON_PREFIX)
}

/// 封面文字最多 5 个字符（中英文同一条，按 `chars()` 数）；输入框 `maxlength` 与渲染截断都取它。
pub const TEXT_ICON_MAX_CHARS: usize = 5;

/// 按 [`TEXT_ICON_MAX_CHARS`] 截断封面文字。
pub fn truncate_text_icon(text: &str) -> String {
    text.chars().take(TEXT_ICON_MAX_CHARS).collect()
}

/// 文字封面里的文本（不是文字封面 → `None`；空串合法）。
pub fn text_icon_value(icon: &str) -> Option<&str> {
    icon.strip_prefix(TEXT_ICON_PREFIX)
}

/// 由文本构造文字封面串；空串策略由调用方定（画布上空文字 = 无封面）。
pub fn text_icon(text: &str) -> String {
    format!("{TEXT_ICON_PREFIX}{text}")
}

/// 导入预览的伪附件 id 前缀：`share-preview:<token>/<容器内文件名>`。服务端造
/// （`oink-core/src/server/capabilities/share.rs`），前端 `oink-canvas/ui/src/client.rs` 的 `asset_url` 特判成
/// `GET /api/import/<token>/<名>`；唯一来源。
pub const SHARE_PREVIEW_ASSET_PREFIX: &str = "share-preview:";

/// 导入预览的伪附件 id（见 [`SHARE_PREVIEW_ASSET_PREFIX`]）。
pub fn preview_asset_id(token: &str, name: &str) -> String {
    format!("{SHARE_PREVIEW_ASSET_PREFIX}{token}/{name}")
}

/// 预览里的合成画板 id 前缀：`share-board-<容器内的板 ref>`。两条预览路径
/// （`oink-core/src/server/capabilities/share/plan.rs`、`.../share/import.rs`）与组内画板成员引用必须逐字一致；
/// 与 [`SHARE_PREVIEW_ASSET_PREFIX`] 同族，只存在于预览载荷里。
pub const PREVIEW_BOARD_ID_PREFIX: &str = "share-board-";

/// 预览里的合成画板 id，唯一构造点。
pub fn preview_board_id(reference: &str) -> String {
    format!("{PREVIEW_BOARD_ID_PREFIX}{reference}")
}
