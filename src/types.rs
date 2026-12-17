//! 通用 wire DTO、常量、事件与共享纯函数的门面；各域正文在 `types/*`，这里再导出保持 `types::X` 旧路径。

pub mod agent;
// **再导出**：拆篇只是把正文挪走、不搬门牌（消费方照旧写 `types::X`）。
pub use agent::*;
pub mod annotation;
pub use annotation::*;
pub mod assets;
pub use assets::*;
pub mod batch;
pub use batch::*;
pub mod canvas;
pub use canvas::*;
pub mod card_data;
// 卡片 `data` 的对象兜底仍走旧路径 `types::ensure_object`。
pub use card_data::ensure_object;
pub mod chat;
pub use chat::*;
pub mod contact;
pub use contact::*;
pub mod due;
pub mod errors;
pub use errors::*;
pub mod events;
pub use events::*;
pub mod extensions;
pub use extensions::*;
pub mod groups;
pub use groups::*;
pub mod kinds;
pub use kinds::*;
pub mod link;
pub use link::*;
pub mod llm;
pub use llm::*;
pub mod plugins;
pub use plugins::*;
pub mod profile;
pub use profile::*;
pub mod refs;
pub use refs::*;
pub mod rich;
pub mod search;
pub use search::*;
pub mod server;
pub use server::*;
pub mod share;
pub use share::*;
pub mod skills;
pub use skills::*;
pub mod store;
pub use store::*;
pub mod table;
pub mod tidy;
pub mod upload;
pub use upload::*;
pub mod view;
pub use view::*;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod error_tests;

#[cfg(test)]
mod version_tests;
