//! **跨机器内容层白名单**（`docs/features/22-card-exchange.md`）：`.oink` 板级容器按 kind
//! 搬运 `data` 的哪些键。单卡 `oink://` 文本封装随 todo 卡一起退役（ADR-0008），本模块只剩
//! 容器共用的白名单与「URL 直出」判据。
//!
//! **显式不带**：`id` / `boardId` / `x` / `y` / `zIndex` / `createdAt` / `updatedAt` / `deletedAt` /
//! `assetId`，用**结构**保证「导入永远新增」，而不是靠代码自觉。
//!
//! 分享容器覆盖的另外几种由服务端 share 模块在**这一份**之上追加（不是两套平行白名单）。

use crate::types::{Card, CardKind};

/// **URL 类卡片**（`link`）在 `Cmd+C` 时写进系统剪贴板的**原始 URL**
/// （复制出来就是一个能直接粘到浏览器/聊天窗口里打开的链接）。
///
/// 返回 `None` = 这张卡不该走 URL 直出（其它 kind），**或**它的 `url` 为空/只有空白
/// （半成品卡：没有 URL 可复制，调用方跳过并记日志，不硬造一段空文本）。
pub fn plain_url_of(card: &Card) -> Option<&str> {
    if !card.kind.is_url_card() {
        return None;
    }
    card.data
        .get("url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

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
        // 其余 kind 不跨机器（返回空表兜底）
        _ => &[],
    }
}

#[cfg(test)]
mod tests;
