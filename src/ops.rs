//! **ops 的跨端共享算术**：一批 op 的硬上限、落点网格、复制偏移与 FNV-1a 指纹。
//!
//! 完整的「卡片差异 → ops」实现（`Op` / `Patch` / `diff_ops` / `rebase_cards` …）依赖画布视图模型
//! `Card` / `GroupMember`，住 `oink-canvas`（`ui/src/ops.rs`）。core 不持有视图模型，但写核心
//! （`server::agent::ops`、`server::store::ops`、`server::duplicate`、`server::share`）与画布
//! **必须逐字一致**地用这几个常量/算术，所以唯一实现留在这里——两个 target 都编译得到，
//! 改一处不会出现"agent 放的卡与手工拖的卡差半格"。

/// **一批 op 的硬上限**（wire 契约的一部分，两端都要认）：客户端按它切段
/// （`canvas::ops::chunked`），服务端（`server::agent::ops`）按它拒绝超限批次。
pub const MAX_OPS: usize = 100;

/// **落点吸附的网格步长**（世界坐标 px）：前端拖拽 / 粘贴 / 方向键的落点量化
/// 与服务端 agent 落点（`server::agent::ops`）共用同一个值。
pub const GRID: f64 = 10.0;

/// **复制/粘贴副本的落点偏移**（世界 px）：两个网格，保证副本仍在 10px 网格上。
/// 客户端 Duplicate/Paste、服务端子树深复制与 `.oink` 导入共用这一份，避免再出现 24px。
pub const COPY_OFFSET: f64 = GRID * 2.0;

/// FNV-1a 64 位（纯函数、无依赖；**服务端也用它算 `/ops` 的幂等指纹**，见 `routes::card`）。
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests;

