//! `ops` 的单测（外置，见 `AGENTS.md` 约束 18）。纯函数 → 原生 target 就能跑。

use super::*;
use crate::types::CardKind;

fn card(id: &str, x: f64, text: &str) -> Card {
    Card {
        id: id.to_string(),
        board_id: "b1".to_string(),
        kind: CardKind::Note,
        x,
        y: 0.0,
        w: Some(260.0),
        h: None,
        color: None,
        z_index: 1,
        data: serde_json::json!({ "text": text }),
        deleted_at: None,
        created_at: 1,
        updated_at: 1,
    }
}

#[test]
fn no_change_means_no_ops() {
    let a = vec![card("c1", 0.0, "same"), card("c2", 10.0, "same")];
    assert!(
        diff_ops(&a, &a.clone(), &[], &[], &Default::default()).is_empty(),
        "没变就不该发任何 op"
    );
}

#[test]
fn created_updated_trashed_are_classified() {
    let prev = vec![
        card("keep", 0.0, "same"),
        card("edit", 0.0, "old"),
        card("gone", 0.0, "bye"),
    ];
    let mut edited = card("edit", 0.0, "new");
    edited.x = 40.0;
    let cur = vec![card("keep", 0.0, "same"), edited, card("fresh", 20.0, "hi")];
    let trashed = vec![card("gone", 0.0, "bye")];

    let ops = diff_ops(&prev, &cur, &trashed, &[], &Default::default());
    // 顺序：先建、再改、最后删
    assert!(
        matches!(&ops[0], Op::Restore { id, .. } if id == "fresh"),
        "第一条应是 restore（新卡由服务端 upsert 建出来）：{ops:?}"
    );
    let upd = ops.iter().find_map(|o| match o {
        Op::Update { card_id, patch } if card_id == "edit" => Some(patch.clone()),
        _ => None,
    });
    let upd = upd.expect("edit 应有 update");
    assert_eq!(upd.x, Some(40.0), "只带真正变了的 x");
    assert_eq!(upd.y, None, "没变的不带（否则服务端会当成一次写）");
    assert_eq!(
        upd.data.as_ref().and_then(|d| d.get("text")).and_then(|v| v.as_str()),
        Some("new")
    );
    assert!(
        matches!(ops.last(), Some(Op::Trash { card_id }) if card_id == "gone"),
        "最后应是 trash"
    );
    assert_eq!(ops.len(), 3, "keep 不变 → 不产生 op：{ops:?}");
}

#[test]
fn vanished_without_trash_is_not_a_delete() {
    // "上次可见、现在不可见、又不在回收站" = 状态异常（例如跨板移走）→ **不发 trash**，免得误删
    let prev = vec![card("moved", 0.0, "x")];
    let ops = diff_ops(&prev, &[], &[], &[], &Default::default());
    assert!(ops.is_empty(), "不该猜成删除：{ops:?}");
}

#[test]
fn color_clear_and_z_index_use_camel_case_on_the_wire() {
    let prev = vec![{
        let mut c = card("c1", 0.0, "t");
        c.color = Some("black".to_string());
        c.z_index = 1;
        c
    }];
    let cur = vec![{
        let mut c = card("c1", 0.0, "t");
        c.color = None; // 清掉颜色
        c.z_index = 3;
        c
    }];
    let ops = diff_ops(&prev, &cur, &[], &[], &Default::default());
    let json = serde_json::to_string(&ops).unwrap();
    assert!(json.contains("\"op\":\"update\""), "{json}");
    assert!(json.contains("\"cardId\":\"c1\""), "wire 字段必须 camelCase：{json}");
    assert!(json.contains("\"zIndex\":3"), "{json}");
    assert!(
        json.contains("\"color\":null"),
        "null = 清空（与 merge-patch 语义一致）：{json}"
    );
    assert!(!json.contains("card_id"), "不该漏出 snake_case：{json}");
}

#[test]
fn restore_serializes_the_op_tag_and_the_fields_the_server_needs() {
    let cur = vec![card("c1", 5.0, "t")];
    let ops = diff_ops(&[], &cur, &[], &[], &Default::default());
    let json = serde_json::to_string(&ops).unwrap();
    assert!(
        json.contains("\"op\":\"restore\""),
        "新建/取回都走 restore（服务端 upsert）：{json}"
    );
    assert!(json.contains("\"kind\":\"note\""), "{json}");
    assert!(!json.contains("cardId"), "restore 用 id，不是 cardId：{json}");
    assert!(
        json.contains("\"zIndex\":1"),
        "新建的卡要带着当时的叠放顺序（漏了就会掉到 0）：{json}"
    );
}

#[test]
fn hard_delete_only_fires_for_ids_the_caller_names_and_that_stay_gone() {
    // ① 显式点名 + 上次有 + 现在不在画布上 → delete（撤销"新建/粘贴"的逆操作）
    let prev = vec![card("undone", 0.0, "x"), card("keep", 0.0, "y")];
    let ops = diff_ops(
        &prev,
        &[card("keep", 0.0, "y")],
        &[],
        &["undone".to_string()],
        &Default::default(),
    );
    assert!(
        matches!(ops.as_slice(), [Op::Delete { card_id }] if card_id == "undone"),
        "只该发一条 delete：{ops:?}"
    );
    let json = serde_json::to_string(&ops).unwrap();
    assert!(
        json.contains("\"op\":\"delete\"") && json.contains("\"cardId\":\"undone\""),
        "{json}"
    );

    // ② 没点名 → 绝不猜（"卡片不见了"也可能是跨板移走/状态不同步）
    assert!(diff_ops(&prev, &[card("keep", 0.0, "y")], &[], &[], &Default::default()).is_empty());

    // ③ 已经回到画布上（重做）→ 不删，否则会把刚重做出来的卡删掉
    let back = vec![card("undone", 0.0, "x"), card("keep", 0.0, "y")];
    assert!(
        diff_ops(&prev, &back, &[], &["undone".to_string()], &Default::default()).is_empty(),
        "回到画布上就不该硬删"
    );

    // ④ 上次就没有（还没保存过）→ 服务端根本没有这张卡，不发 delete
    assert!(diff_ops(&[], &[], &[], &["never-saved".to_string()], &Default::default()).is_empty());
}

#[test]
fn chunking_respects_the_server_cap() {
    let ops: Vec<Op> = (0..250)
        .map(|i| Op::Restore {
            id: format!("c{i}"),
            kind: CardKind::Note,
            x: 0.0,
            y: 0.0,
            w: None,
            color: None,
            z_index: None,
            data: serde_json::json!({}),
        })
        .collect();
    let parts = chunked(&ops, 100);
    assert_eq!(parts.len(), 3, "250 条按 100 切 → 3 段");
    assert_eq!(parts[0].len(), 100);
    assert_eq!(parts[2].len(), 50);
    assert!(chunked(&[], 100).is_empty(), "空输入不发请求");
    assert!(chunked(&ops, 0).is_empty(), "上限为 0 时不发（防御）");
}

#[test]
fn idempotency_key_identifies_the_attempt_not_just_the_content() {
    // **撤销之后重做会算出与第一次一模一样的 op 内容**（docs/notes/mechanisms/server-and-data.md §5）：
    // 幂等键只按内容算的话，服务端会把重做当成"重放"→ 什么都不做 → 卡再也回不来。
    let ops = vec![Op::Restore {
        id: "c1".into(),
        kind: CardKind::Note,
        x: 0.0,
        y: 0.0,
        w: None,
        color: None,
        z_index: Some(1),
        data: serde_json::json!({ "text": "t" }),
    }];
    // 同一次尝试：同键（重试 → 服务端回放，不重复应用）
    assert_eq!(idempotency_key("b1", "run-a", 0), idempotency_key("b1", "run-a", 0));
    // 另一次尝试（哪怕内容一模一样）：键必须不同
    assert_ne!(idempotency_key("b1", "run-a", 0), idempotency_key("b1", "run-b", 0));
    // 分段各用各的键；换板也不同（幂等表按端点+key 存，键里带板更稳）
    assert_ne!(idempotency_key("b1", "run-a", 0), idempotency_key("b1", "run-a", 1));
    assert_ne!(idempotency_key("b1", "run-a", 0), idempotency_key("b2", "run-a", 0));
    // 指纹：内容一样 → 一样（调用方据此沿用同一个 runId）；变了 → 变
    assert_eq!(fingerprint(&ops), fingerprint(&ops.clone()));
    let mut changed = ops.clone();
    if let Op::Restore { x, .. } = &mut changed[0] {
        *x = 10.0;
    }
    assert_ne!(fingerprint(&ops), fingerprint(&changed));
}

// ---- `rebase_cards`：远端采纳之后把用户撤销栈里的整板快照重放一遍 ----
// （不做这一步的后果 = 用户一次 ⌘Z 把 agent 刚建的卡硬删）

#[test]
fn rebase_carries_remote_additions_so_undo_cannot_hard_delete_them() {
    // 用户先在自己那笔之后建了 Y（已落库 → base），agent 又建了 Z（theirs = base + Z）；
    // 栈里那份快照还是"两者都没有"的世界（快照取在用户建 Y 之前）。
    let y = card("user-note", 0.0, "mine");
    let z = card("agent-card", 40.0, "agent's");
    let base = vec![y.clone()];
    let theirs = vec![y.clone(), z.clone()];

    let rebased = rebase_cards(&base, &theirs, &[]);
    // 撤销 = 把 cards 设成 rebased，保存路径随后 diff(theirs, rebased) → 该硬删的只有用户自己那张
    let undo_deletes: Vec<&str> = theirs
        .iter()
        .filter(|c| !rebased.iter().any(|r| r.id == c.id))
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(
        undo_deletes,
        vec!["user-note"],
        "这次 ⌘Z 只该抹掉用户自己建的那张；agent 的卡必须留在快照里（否则被硬删）"
    );
}

#[test]
fn rebase_drops_remote_soft_deletes() {
    let x = card("x", 0.0, "same");
    let rebased = rebase_cards(std::slice::from_ref(&x), &[], std::slice::from_ref(&x));
    assert!(rebased.is_empty(), "远端软删的卡不该被撤销复活：{rebased:?}");
}

#[test]
fn rebase_merges_fields_the_user_did_not_touch() {
    let base = card("x", 200.0, "old title");
    let mut theirs = base.clone();
    theirs.data = serde_json::json!({ "text": "agent title" });
    theirs.updated_at = 9;
    let mut ours = base.clone();
    ours.x = 100.0; // 用户在快照那个时点把卡从 200 挪到 100（快照记的是挪之前）

    let out = rebase_cards(&[base], &[theirs], &[ours]);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].x, 100.0, "用户自己的坐标改动留着（撤销要还原它）");
    assert_eq!(out[0].text(), "agent title", "用户没动过的正文字段吃远端新值");
    assert_eq!(out[0].updated_at, 9, "时间戳不该被一次撤销退回去");
}

#[test]
fn rebase_keeps_the_users_version_when_both_sides_changed_the_same_field() {
    let mut base = card("x", 0.0, "old");
    base.color = Some("white".into());
    let mut theirs = base.clone();
    theirs.color = Some("red".into());
    let mut ours = base.clone();
    ours.color = Some("blue".into());

    let out = rebase_cards(&[base], &[theirs], &[ours]);
    assert_eq!(
        out[0].color.as_deref(),
        Some("blue"),
        "同一字段两边都改了：撤销认用户那版"
    );
}

#[test]
fn rebase_keeps_cards_the_user_made_after_the_snapshot() {
    let made = card("mine", 0.0, "later");
    // ① 用户建它之后已落库（base/theirs 都有，远端没动过它）；② 还没落库（base 里没有）
    let saved = rebase_cards(
        std::slice::from_ref(&made),
        std::slice::from_ref(&made),
        std::slice::from_ref(&made),
    );
    let unsaved = rebase_cards(&[], &[], std::slice::from_ref(&made));
    for out in [saved, unsaved] {
        assert_eq!(out.len(), 1, "用户自己在快照之后建的卡照旧该被撤销抹掉：{out:?}");
        assert_eq!(out[0].id, "mine");
    }
}

/// **实测高度随保存一并带上，且只在真的变了时写**（`board_summary` 带 `h`，方便 agent
/// 按真实高度做整理）。
///
/// 四条口径，缺一条都会出问题：
/// 1. 量到了、且与库里不同 → 发一次 `h`；
/// 2. 量到的与库里相同（含 1px 内的抖动）→ **不发**（否则每次渲染都写一次盘）；
/// 3. **量不到就不发**，绝不用估计值覆盖库里已有的真值；
/// 4. `h` **不进 `cards[]`**（那会污染撤销快照），所以它只出现在 patch 里。
#[test]
fn measured_height_is_patched_only_when_it_really_changed() {
    // 库里那张卡：**没有实测高度**（`h = None` 是今天所有卡的真实状态）。
    let prev = vec![card("c1", 0.0, "y")];

    // 库里那张卡：没有实测高度（`h = None` 是今天所有卡的真实状态）。
    let stored = vec![card("c1", 0.0, "y")];
    let cur = stored.clone(); // 用户状态里的 `h` 永远是 None（实测值走侧表）
    let measure = |h: f64| std::collections::HashMap::from([("c1".to_string(), h)]);

    // ① 第一次量到 300（库里没有这个值）→ 发一次 update。
    let ops = diff_ops(&stored, &cur, &[], &[], &measure(300.0));
    let Some(Op::Update { patch, .. }) = ops.first() else {
        panic!("must send exactly one update: {ops:?}")
    };
    assert_eq!(patch.h, Some(300.0), "实测高度要带上");

    // ② 服务端已经有 300 了（把它当成"库里那份"）→ 再量到 300 **不发**。
    //    这一条决定"不会每次渲染都写一次盘"。
    let mut now_stored = stored.clone();
    now_stored[0].h = Some(300.0);
    assert!(
        diff_ops(&now_stored, &cur, &[], &[], &measure(300.0)).is_empty(),
        "与库里一样就不该发"
    );

    // ③ 1px 内的抖动（300.4）也算一样：布局会给出 0.x px 的噪声，为它写盘不值得。
    assert!(
        diff_ops(&now_stored, &cur, &[], &[], &measure(300.4)).is_empty(),
        "抖动不该发"
    );

    // ④ 量不到 → 不发（**不拿估计值盖真值**）。
    assert!(
        diff_ops(&prev, &cur, &[], &[], &Default::default()).is_empty(),
        "没量到就不该动 h"
    );

    // ⑤ **`h` 不在 `cards[]` 里**：新建的卡也带着 `h = None`（实测值走侧表）。
    // 这一条是上面"不污染撤销栈"的前提，`snapshot_undo` 压的就是 `cards.clone()`。
    let fresh = card("c2", 0.0, "y");
    assert_eq!(fresh.h, None, "实测高度不进 cards[]（否则会污染撤销快照）");
    let ops = diff_ops(&[], &[fresh], &[], &[], &Default::default());
    assert!(
        matches!(ops.first(), Some(Op::Restore { .. })),
        "该发一次 restore：{ops:?}"
    );
}
