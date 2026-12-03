//! `oink.ext/1` 的共享纯模型：ABI、动作队列、limits、LRU、UI 模型、poster。
//!
//! 服务端校验（manifest/catalog/registry/schema/state）不在这个 crate；它们在
//! `oink-core`。canvas 的运行时与 `form` 也不在这里。

pub mod abi;
pub mod action;
pub mod limits;
pub mod lru;
pub mod model;
pub mod poster;
