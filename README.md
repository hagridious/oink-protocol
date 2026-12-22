# oink-protocol

Oink 的 wire 契约与纯函数层。

- 不依赖 I/O（`state::default_data_dir` 读进程环境变量是唯一例外）；wasm 与 native 都必须能编译。
- 边界、内容分层、模块表与版本策略见 [`docs/index.md`](docs/index.md)；wire 兼容规则见 [`docs/wire-contract.md`](docs/wire-contract.md)。
- **不是服务端**；服务端（`oinkd`）与产品后端在 `oink-core`（[ADR-0018](https://github.com/hagridious/oink-umbrella/blob/main/docs/decisions/0018-core-as-product-backend.md)），CLI 在 `oink-cli`，UI 在 `oink-canvas`。

## 命令

```bash
cargo test
cargo check --target wasm32-unknown-unknown
bash ../oink-umbrella/scripts/check-clippy.sh --native
```

## 版本

版本策略与发布流程见 [`docs/index.md`](docs/index.md)「版本」与 `oink-umbrella/docs/guides/release.md`。
