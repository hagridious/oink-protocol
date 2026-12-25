//! 跨机器内容层白名单（`docs/features/22-card-exchange.md`）：`.oink` 板级容器按 kind 搬运 `data` 的哪些键。
//! 这里只留不依赖画布形状的 `data_keys`；「URL 直出」判据在 `oink-canvas/ui/src/card_exchange.rs`。
//! 显式不带 `id` / `boardId` / `x` / `y` / `zIndex` / `createdAt` / `updatedAt` / `deletedAt` / `assetId`，
//! 用结构保证「导入永远新增」；分享容器覆盖的另外几种由服务端 share 模块在这一份之上追加。

use crate::types::CardKind;

/// `data` 键白名单（按 kind），是内容层的唯一取值口径，board 分享（`oink.board/1`）也复用：
/// 多出来的键丢弃；漏掉的键就是这张卡不跨机器的部分（如 `assetId`）。
pub fn data_keys(kind: CardKind) -> &'static [&'static str] {
    match kind {
        // note 的正文、Tiptap canonical、标题与用户高度；不带 showTitle/collapsed。
        CardKind::Note => &["text", "content", "title", "noteHeight"],
        // `coverUrl` / `hideCover` 是卡自己的内容/显示状态，随 `.oink` 进出；只带 URL，不带字节（封面是外链）。
        CardKind::Link => &[
            "version",
            "view",
            "media",
            "url",
            "title",
            "description",
            "faviconUrl",
            "coverUrl",
            "hideDescription",
            "hideCover",
        ],
        // 扩展卡搬信封的可搬运内容与索引；`locked` / `source` / `discoverId` 由通用键处理，`runId` 不跨机器。
        CardKind::Ext(_) => &["format", "payload", "meta", "search"],
        // 其余 kind 不跨机器。
        _ => &[],
    }
}

#[cfg(test)]
mod tests;
