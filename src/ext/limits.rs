//! Shared extension defaults/limits used by both the client projection and server validation.
pub use crate::geometry::DEFAULT_CARD_W;
pub const DEFAULT_CARD_H: f64 = 300.0;
pub const DEFAULT_MIN_W: f64 = 200.0;
pub const DEFAULT_MIN_H: f64 = 120.0;
/// renderer.defaultSize/minSize 宽度上限（manifest schema）。
pub const MAX_CARD_W: f64 = 1200.0;
pub const DEFAULT_MAX_H: u64 = 2_000;
pub const DEFAULT_BUDGET_MS: u32 = 2;
/// renderer.budgetMs 可设范围（manifest schema）。
pub const BUDGET_MIN_MS: u32 = 1;
pub const BUDGET_MAX_MS: u32 = 4;
pub const DEFAULT_POSTER_TIMEOUT_MS: u64 = 8_000;
pub const POSTER_TIMEOUT_MIN_MS: u64 = 1_000;
pub const POSTER_TIMEOUT_MAX_MS: u64 = 15_000;
pub const DEFAULT_INPUT: &str = "passive";
