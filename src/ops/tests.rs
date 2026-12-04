//! `ops` 的共享算术单测（完整 diff/rebase 的测试在画布仓 `ui/src/ops/tests.rs`）。
//!
//! 这几个常量/哈希是**服务端与客户端共用的同一份实现**，值变了就是 wire 行为变化（网格/分段），
//! 所以这里把取值与 FNV-1a 的已知向量钉住。

use super::*;

#[test]
fn shared_constants_are_the_wire_values() {
    assert_eq!(MAX_OPS, 100, "服务端按这个数拒绝超限批次，客户端按它切段");
    assert_eq!(GRID, 10.0, "拖拽/粘贴/agent 落点共用同一网格");
    assert_eq!(COPY_OFFSET, GRID * 2.0, "副本偏移 = 两个网格");
}

#[test]
fn fnv1a64_matches_known_vectors() {
    // FNV-1a 64 的公开已知向量（offset basis 与 prime 都没动过）。
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
}
