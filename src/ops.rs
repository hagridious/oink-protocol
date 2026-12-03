//! **卡片差异 → ops**（机制 `docs/notes/mechanisms/server-and-data.md §5`，规格 `docs/features/25`）。
//!
//! 本模块只算"与上次保存相比发生了什么"：输入 = 上次保存的可见卡、现在的可见卡、现在在回收站里的卡；
//! 输出 = 一批 op。**保存链路的防抖、分段、幂等键与 `If-Match` 不在这里**，见 §5。

use serde::Serialize;

use crate::types::Card;

/// **一批 op 的硬上限**（wire 契约的一部分，两端都要认）：客户端按它切段
/// （[`chunked`]），服务端（`server::agent::ops`）按它拒绝超限批次。
/// 放在这里是因为**前端 target 编译不到 `server` 模块**，常量必须有唯一一份。
pub const MAX_OPS: usize = 100;

/// **落点吸附的网格步长**（世界坐标 px）：前端拖拽 / 粘贴 / 方向键的落点量化
/// （`store::geom` 从这里再导出成 `store::GRID`）与服务端 agent 落点
/// （`server::agent::ops`）共用同一个值。
///
/// 放在这里的理由同 [`MAX_OPS`]：**前端 target 编译不到 `server`、服务端 target 编译不到
/// `store`**（后者依赖 wasm/web-sys），常量必须有唯一一份且两个 target 都看得见，
/// 否则改一处就掉队，表现为"agent 放的卡与手工拖的卡差半格"。
pub const GRID: f64 = 10.0;

/// **复制/粘贴副本的落点偏移**（世界 px）：两个网格，保证副本仍在 10px 网格上。
/// 客户端 Duplicate/Paste、服务端子树深复制与 `.oink` 导入共用这一份，避免再出现 24px。
pub const COPY_OFFSET: f64 = GRID * 2.0;

/// 一条 op 的 **wire 形状**（与 `server::agent::ops::Op` 的 serde 口径一致：
/// `{"op":"update","cardId":…,"patch":{"zIndex":…}}`）。
///
/// 客户端只发这四个动作：`restore` / `update` / `trash` / `delete`。
/// **不发 `create`**：客户端只有"画布上有、上次保存没有"这一个判断，分不清"新卡"与"撤销软删取回的卡"
/// （后者服务端那行还在，`create` 会 409），这条判断由服务端的 `restore` 兜（`docs/notes/mechanisms/server-and-data.md §5`）。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    /// **让这张卡存在且可见**（服务端 upsert）：新卡会建出来，撤销软删取回的卡会被取回。
    Restore {
        id: String,
        kind: crate::types::CardKind,
        x: f64,
        y: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        w: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        #[serde(rename = "zIndex", skip_serializing_if = "Option::is_none")]
        z_index: Option<i64>,
        data: serde_json::Value,
    },
    Update {
        #[serde(rename = "cardId")]
        card_id: String,
        patch: Patch,
    },
    Trash {
        #[serde(rename = "cardId")]
        card_id: String,
    },
    /// **硬删**（不可恢复）：只由"撤销一次新建/粘贴"显式点名发出。
    Delete {
        #[serde(rename = "cardId")]
        card_id: String,
    },
    /// 新建分组容器。
    GroupCreate {
        #[serde(rename = "groupId")]
        group_id: String,
        x: f64,
        y: f64,
        w: f64,
        z: f64,
        title: String,
        members: Vec<crate::types::GroupMember>,
    },
    /// 分组局部改（呈现/几何/成员）；成员字段只在拖入/排序时出现。
    GroupUpdate {
        #[serde(rename = "groupId")]
        group_id: String,
        patch: GroupPatch,
    },
    GroupTrash {
        #[serde(rename = "groupId")]
        group_id: String,
    },
    GroupDelete {
        #[serde(rename = "groupId")]
        group_id: String,
    },
}

/// `group_update` 的客户端补丁：只序列化真正改了的字段。
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collapsed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_title: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(rename = "boardId", skip_serializing_if = "Option::is_none")]
    pub board_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<crate::types::GroupMember>>,
}

/// `update` 的补丁：**只序列化真正改了的字段**（`skip_serializing_if`），所以"没改"不会变成"改成 null"。
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Patch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<f64>,
    /// **实测高度**（浏览器 `ResizeObserver` 量的那个数）。
    ///
    /// **它不在 `cards[]` 里**：`h` 只活在 `store.card_h_meas` 这张侧表里，
    /// 保存时才注入这条 patch。为什么这么做，[`crate::store::undo::snapshot_undo`] 压的是
    /// `cards.clone()` 的**整板快照**，若把实测高度写进 `cards[]`，**每次布局变化都会进撤销栈**
    /// （`ResizeObserver` 连续触发能灌满 100 步），用户按 ⌘Z 会拿到"高度变了、内容没变"的空步骤。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<f64>,
    /// 与 `server::agent::ops::CardPatch` 同形：省略 = 不动；`null` = 清空；字符串 = 设值。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z_index: Option<i64>,
    /// **换板**（camelCase `boardId`）：跨板移动那张卡时用（服务端同一条 UPDATE 里改 `board_id`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_id: Option<String>,
}

impl Patch {
    /// 这个补丁有没有实际内容（空补丁不该发出去，既浪费一次写，也会无谓地 bump `rev`）。
    pub fn is_empty(&self) -> bool {
        self.data.is_none()
            && self.x.is_none()
            && self.y.is_none()
            && self.w.is_none()
            // **`h` 也算**：漏了它，"只有高度变了"的 patch 会被判成空、
            // op 根本发不出去（实测高度回写正是这条路径）。
            && self.h.is_none()
            && self.color.is_none()
            && self.z_index.is_none()
            && self.board_id.is_none()
    }
}

/// **id → 下标**索引（同 id 取**首次出现**，与 `iter().find()` 同语义）。
///
/// 独立函数而不是 `diff_ops` 里的闭包：闭包写不出"返回值借用入参"的那个生命周期
/// （`|v: &[Card]| -> HashMap<&str, usize>` 会被编译器拒绝：lifetime may not live long enough）。
fn id_index(cards: &[Card]) -> std::collections::HashMap<&str, usize> {
    let mut index = std::collections::HashMap::with_capacity(cards.len());
    for (i, c) in cards.iter().enumerate() {
        index.entry(c.id.as_str()).or_insert(i);
    }
    index
}

/// **算出"从上一次保存到现在"的一批 op**（顺序：先建、再改、再软删、最后硬删）。
///
/// - `prev`：上次保存时的**可见**卡片；
/// - `cur`：现在的**可见**卡片；
/// - `cur_trashed`：现在在**回收站**里的卡片（用来区分"软删"与"这张卡被移走了/数据坏了"）；
/// - `hard_deletes`：调用方**显式点名**要硬删的卡片 id（撤销新建/粘贴）。只会对"**在 `prev` 里、
///   且现在不在 `cur` 里**"的 id 发 `delete`，**已经回到画布上的（重做）不发**，免得把刚重做出来的卡删掉。
/// - `measured_h`：**浏览器实测的卡片高度**（`store.card_h_meas`）。那一份是"量出来的事实"，
///   不属于 `Card` 这份用户状态（见 [`Patch::h`]：进 `cards[]` 就会污染撤销栈），所以从外面传进来，
///   在这条 diff 里只参与**比较**，与库里那份不同才发一次 patch，**量不到就不写**
///   （绝不用估计值覆盖服务端已有的真值）。
pub fn diff_ops(
    prev: &[Card],
    cur: &[Card],
    cur_trashed: &[Card],
    hard_deletes: &[String],
    measured_h: &std::collections::HashMap<String, f64>,
) -> Vec<Op> {
    let mut ops = Vec::new();

    // **先建 id 索引表**（O(N+M)，键借用入参、不克隆）：下面四段问的都是"这个 id 在那一边有没有 /
    // 是哪一个"，逐条 `iter().any()` / `iter().find()` 是 O(N·M)，千卡板上每次自动保存都要做
    // 百万次字符串比较。取**首次出现**的下标（与 `iter().find()` 同语义）。
    let prev_at = id_index(prev);
    let cur_at = id_index(cur);
    let trashed: std::collections::HashSet<&str> = cur_trashed.iter().map(|c| c.id.as_str()).collect();

    // ① 建/取回：现在有、上次没有（服务端 `restore` 负责分清"新卡"与"从回收站取回的卡"）
    for c in cur {
        if !prev_at.contains_key(c.id.as_str()) {
            ops.push(Op::Restore {
                id: c.id.clone(),
                kind: c.kind,
                x: c.x,
                y: c.y,
                w: c.w,
                color: c.color.clone(),
                z_index: Some(c.z_index),
                data: c.data.clone(),
            });
        }
    }

    // ② 改：两边都有，但几何/颜色/叠放/内容不同
    for c in cur {
        let Some(&at) = prev_at.get(c.id.as_str()) else {
            continue;
        };
        let p = &prev[at];
        let patch = Patch {
            data: (p.data != c.data).then(|| c.data.clone()),
            x: (p.x != c.x).then_some(c.x),
            y: (p.y != c.y).then_some(c.y),
            w: (p.w != c.w).then_some(c.w).flatten(),
            // 实测高度：库里那份与量到的不同才发（量不到 → `None` → 这一项不写）。
            // `1.0` 的容差：布局抖动会给出 0.x px 的噪声，为它写一次盘不值得。
            h: measured_h
                .get(c.id.as_str())
                .filter(|m| p.h.is_none_or(|old| (old - **m).abs() > 1.0))
                .copied(),
            color: (p.color != c.color).then(|| c.color.clone()),
            z_index: (p.z_index != c.z_index).then_some(c.z_index),
            board_id: None,
        };
        if !patch.is_empty() {
            ops.push(Op::Update {
                card_id: c.id.clone(),
                patch,
            });
        }
    }

    // ③ 删：上次可见、现在不可见、且确实在回收站里（否则可能是"跨板移走"这类状态，不在这里处理）
    for p in prev {
        if !cur_at.contains_key(p.id.as_str()) && trashed.contains(p.id.as_str()) {
            ops.push(Op::Trash { card_id: p.id.clone() });
        }
    }

    // ④ 硬删：调用方显式点名的那些（**只删"确实已经不在画布上"的**，回到画布了就是重做，不该删）
    for id in hard_deletes {
        if prev_at.contains_key(id.as_str()) && !cur_at.contains_key(id.as_str()) {
            ops.push(Op::Delete { card_id: id.clone() });
        }
    }

    ops
}

/// 把一批 op 按服务端的单次上限切段（`MAX_OPS` = 100；整理画布这类操作一次能改几百张）。
/// 空输入 → 空结果（调用方据此不发请求）。
pub fn chunked(ops: &[Op], max: usize) -> Vec<Vec<Op>> {
    if ops.is_empty() || max == 0 {
        return Vec::new();
    }
    ops.chunks(max).map(|c| c.to_vec()).collect()
}

/// 一批 op 的**幂等键**：`(板, 这一次保存尝试的 runId, 段号)`。
///
/// **键必须标识"这一次尝试"，不能只按内容算**：一次保存失败后重试会重新算 diff，内容一样 →
/// 同一个键 → 服务端回放首次响应（这正是要的，否则同一批 op 会被应用两遍）；但**"撤销之后又重做"
/// 会算出与第一次一模一样的内容**（同一张卡、同样的字段），只按内容算键就会把它当成重放，
/// 服务端**什么都不做**：那张卡再也回不来，而客户端以为已经存住了（见 `docs/notes/mechanisms/server-and-data.md §5`
/// 与 `docs/guides/acceptance.md`）。所以 `runId` 在**同一次尝试的重试之间保持不变**，
/// 内容一变、或上一次尝试已收尾，就换一个新的（`store.save_attempt`）。
pub fn idempotency_key(board_id: &str, run_id: &str, chunk_index: usize) -> String {
    format!("cli-{board_id}-{run_id}-{chunk_index}")
}

/// **把用户撤销栈里的一份"整板卡片快照"重放到远端新版本之上**（三方合并）。
///
/// 三个入参的口径：`base` = **采纳远端那版之前**的服务端版本（`store.last_saved`）、
/// `theirs` = 刚采纳进来的新版本、`ours` = 栈里待改写的那份快照。
///
/// **为什么非有它不可**（见 `docs/notes/mcp.md §5.4`）：用户侧撤销栈存的是
/// **整板快照**（`UndoOp::Cards`），而 agent 的改动按产品口径**不进撤销栈**（`features/25`「两套历史」）。
/// 两者叠加，栈里那些快照就停在"agent 动手之前"的世界：用户下一次 `⌘Z` 会把 agent 这期间建的卡
/// 算成"这次撤销要抹掉的新增" → `Store::pending_hard_deletes` → 发 `delete` **硬删**
/// （连回收站都不进）。所以采纳远端改动时，必须把**远端增量重放到每一份快照上**：
///
/// - 远端**新增**的卡 → 补进快照（撤销之后它仍然在）；
/// - 远端**软删**的卡 → 从快照里去掉（撤销不会把它复活）；
/// - 两边都有的卡 → **逐字段三方合并**：快照那版等于旧远端值（说明用户没动这个字段）→ 取远端新值；
///   否则保留快照值（那是用户自己的改动，正是这次撤销要还原的东西）；
/// - 快照里"新版本没有、旧版本也没有"的卡（用户在快照之后自己建的）→ 原样留着，撤销照旧抹掉它。
///
/// 顺序沿用 `ours` 的顺序；远端新增的卡追加在后面（真实叠放由 `zIndex` 决定，与列表顺序无关）。
pub fn rebase_cards(base: &[Card], theirs: &[Card], ours: &[Card]) -> Vec<Card> {
    // **先建 id 索引**：本函数每次采纳远端改动时会对撤销 + 重做栈里的每一份快照各跑一次
    // （最多 200 份 × 整板卡片），逐条 `iter().find()` 是 O(N·M)；与 `diff_ops` 同一条理由，
    // 用的也是同一份 `id_index`（取首次出现，与 `iter().find()` 同语义）。
    let base_at = id_index(base);
    let theirs_at = id_index(theirs);
    let mut out: Vec<Card> = Vec::with_capacity(ours.len());
    let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::with_capacity(ours.len());
    for o in ours {
        seen.insert(o.id.as_str());
        let Some(&bi) = base_at.get(o.id.as_str()) else {
            out.push(o.clone());
            continue;
        };
        // 远端软删的卡（旧版本有、新版本没有）不该留在快照里
        if let Some(&ti) = theirs_at.get(o.id.as_str()) {
            out.push(merge_card(&base[bi], &theirs[ti], o));
        }
    }
    for t in theirs {
        // 远端新增 = 新版本有、旧版本没有；已经在 `ours` 里的就不再补
        if !base_at.contains_key(t.id.as_str()) && !seen.contains(t.id.as_str()) {
            out.push(t.clone());
        }
    }
    out
}

/// 三方合并里的**逐字段**规则（`base` = 旧远端值、`theirs` = 新远端值、`ours` = 用户快照值）：
/// 用户没动过这个字段（`ours == base`）→ 吃远端新值；否则保留用户那版。
fn merge_field<T: PartialEq + Clone>(base: &T, theirs: &T, ours: &T) -> T {
    if ours == base { theirs.clone() } else { ours.clone() }
}

/// 一张卡的三方合并（字段级规则见 [`merge_field`]）。`updated_at` 取两者较新的那个
/// （它只是元数据，但没必要让一次撤销把时间戳退回去）。
fn merge_card(base: &Card, theirs: &Card, ours: &Card) -> Card {
    Card {
        id: ours.id.clone(),
        board_id: merge_field(&base.board_id, &theirs.board_id, &ours.board_id),
        kind: merge_field(&base.kind, &theirs.kind, &ours.kind),
        x: merge_field(&base.x, &theirs.x, &ours.x),
        y: merge_field(&base.y, &theirs.y, &ours.y),
        w: merge_field(&base.w, &theirs.w, &ours.w),
        h: merge_field(&base.h, &theirs.h, &ours.h),
        color: merge_field(&base.color, &theirs.color, &ours.color),
        z_index: merge_field(&base.z_index, &theirs.z_index, &ours.z_index),
        data: merge_field(&base.data, &theirs.data, &ours.data),
        deleted_at: merge_field(&base.deleted_at, &theirs.deleted_at, &ours.deleted_at),
        created_at: ours.created_at,
        updated_at: ours.updated_at.max(theirs.updated_at),
    }
}

/// 一批 op 的**指纹**（长度 + FNV-1a 64 位）：只用来判断"这次要发的还是不是同一批"，
/// 从而决定能否沿用同一个 `runId`（见 [`idempotency_key`]）。**不做安全用途**。
pub fn fingerprint(ops: &[Op]) -> (u64, usize) {
    let json = serde_json::to_string(ops).unwrap_or_default();
    (fnv1a64(json.as_bytes()), json.len())
}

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
