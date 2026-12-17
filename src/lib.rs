//! Oink 的 wire 契约与纯函数层。
//!
//! **边界**：本 crate 不依赖 I/O、数据库、HTTP 框架、Leptos/Tauri；wasm 与 native
//! 都必须能编译。它只放"客户端与服务端必须逐字一致"的东西：DTO、常量、错误码、
//! 事件名，以及两侧都要用的纯几何/文本/颜色函数。

#![allow(clippy::clone_on_copy, clippy::redundant_locals)]
#![forbid(unsafe_code)]

/// Protocol crate version (semver). `oinkd` / clients compare it through `/api/version`;
/// this is only for `oink version` and diagnostics.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod base64;
pub mod bilibili;
pub mod card_exchange;
pub mod color;
pub mod draw;
pub mod ext;
mod geometry;
pub mod headers;
pub mod map_embed;
pub mod mcp;
pub mod mime;
pub mod ops;
pub mod palette;
pub mod rich;
mod serde_util;
pub mod state;
pub mod text_span;
pub mod theme;
pub mod theme_color;
pub mod token;
pub mod types;
pub mod url_encoding;

#[cfg(test)]
mod wire_compat;
