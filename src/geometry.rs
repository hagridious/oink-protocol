//! Shared spatial constants for card placement, copy/paste and extension defaults.

/// 落点吸附的网格步长（世界坐标 px）：前端拖拽 / 粘贴 / 方向键与服务端 agent 落点共用。
pub const GRID: f64 = 10.0;

/// 复制/粘贴副本的落点偏移（世界 px）：两个网格，保证副本仍在 10px 网格上。
pub const COPY_OFFSET: f64 = GRID * 2.0;

/// 卡片默认宽（除 group 外所有带盒子的卡：note / image / link / file / draw / table）。
///
/// **统一 300**。group 走 `types::GROUP_DEFAULT_W`；draw 的宽 = 笔迹裁剪包围盒。侧栏创建工具、
/// 服务端 agent 落点、导入/粘贴与渲染兜底都引这些常量，另写数值会让同一类卡出现两种宽度。
pub const DEFAULT_CARD_W: f64 = 300.0;
