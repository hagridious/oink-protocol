//! **跨机器内容层白名单**（`docs/features/22-card-exchange.md`）：`.oink` 板级容器按 kind
//! 搬运 `data` 的哪些键。单卡 `oink://` 文本封装不在本模块（ADR-0008）。
//!
//! 这里只留**不依赖画布形状**的 `data_keys`（core 的 `.oink` 导入/分享也在用）；
//! 「URL 直出」判据要读画布的 `Card`，已搬到 `oink-canvas`（`oink-canvas/ui/src/card_exchange.rs`）。
//!
//! **显式不带**：`id` / `boardId` / `x` / `y` / `zIndex` / `createdAt` / `updatedAt` / `deletedAt` /
//! `assetId`，用**结构**保证「导入永远新增」，而不是靠代码自觉。
//!
//! 分享容器覆盖的另外几种由服务端 share 模块在**这一份**之上追加（不是两套平行白名单）。

use crate::types::CardKind;

/// `data` 键白名单（按 kind），**这是"内容层"的唯一取值口径，board 分享（`oink.board/1`）也复用它**：
/// 负载里多出来的键一律丢弃（防"负载塞入无关键"），漏掉的键就是这张卡不跨机器的部分（如 `assetId`）。
pub fn data_keys(kind: CardKind) -> &'static [&'static str] {
    match kind {
        // note 的正文、Tiptap canonical、标题与用户高度；没有标题栏，不带 showTitle/collapsed。
        CardKind::Note => &["text", "content", "title", "noteHeight"],
        // `coverUrl`（抓到的 `og:image`）与 `hideCover`（Preview 工具关掉封面）都是**卡自己的内容/显示
        // 状态** → 随 `.oink` 容器一起进出。注意：**只带 URL，不带字节**（封面是外链，收端直连加载，
        // `AGENTS.md` 约束 6）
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
        // 扩展卡搬信封的可搬运内容与索引；`locked` / `source` / `discoverId` 由通用键处理。
        // `runId` 是宿主临时键，不跨机器。
        CardKind::Ext(_) => &["format", "payload", "meta", "search"],
        // 其余 kind 不跨机器（返回空表兜底）
        _ => &[],
    }
}

#[cfg(test)]
mod tests;
