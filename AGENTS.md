# AGENTS.md - oink-protocol

## 角色

Oink 的 wire 契约与纯函数库。客户端（CLI、canvas UI、MCP）与服务端（oinkd）共用这一份定义。

## 边界

- 纯共享层：不依赖 I/O / DB / HTTP 框架 / Leptos / Tauri；wasm 与 native 都必须能编译（`state::default_data_dir` 读进程环境变量是唯一例外）。边界、内容分层与外部规范 owner 见 [`docs/index.md`](docs/index.md)。
- **跨端 wire 形状只在本仓定义**：消费方 import，不另写同名本地 struct；改 wire 形状 = 契约变更，只加不减（规则见 [`docs/wire-contract.md`](docs/wire-contract.md)）。不放服务端策略与 UI 渲染；`theme` / `palette` 的 token、CSS 值与 class 名是共享展示契约，不是渲染实现。
- `tests/fixtures/` 只放本仓自有最小测试输入；不抄其他仓的 CSS、布局/主题配置或整份 fixtures，跨仓一致性由 owner 仓的测试/闸门校验本仓纯函数。

## 命令

```bash
cargo test
cargo check --target wasm32-unknown-unknown
bash ../oink-umbrella/scripts/check-clippy.sh --native
```

格式以 umbrella 的 `rustfmt.toml` 为准（上面的脚本会传 `--config-path`）；直接 `cargo fmt --check` 会用默认宽度而误报。

## 文档

- `docs/index.md`：模块范围、消费者、版本策略。
- `docs/wire-contract.md`：wire 兼容规则。
- `README.md`：仓库定位与命令。

## 纪律

- 单文件 ≤2000 行；同一件事只留一份实现。
- 测试 fixtures 放在 `tests/fixtures/`，不依赖其他仓库。
- 开发阶段固定 `0.1.0`，不加版本、不推 tag；发布窗口随实现链统一抬版本，实现仓之间走 path 依赖、不发布 crates.io（见 release.md）。

## 仓库地图

- 上游：无。
- 下游：`oink-core`、`oink-cli`、`oink-canvas`。
- 契约：wire DTO/事件/错误码/op 类型、MCP 协议常量与头值编码、令牌形状、数据目录与端点名；owner 是本仓。
- 总览：[oink-umbrella/docs/ecosystem.md](https://github.com/hagridious/oink-umbrella/blob/main/docs/ecosystem.md)。

## 跨仓入口

本文件只写本仓边界；跨仓事实不复述。需要产品规格、原则、契约归属、跨仓闸门或历史时，按 [`oink-umbrella/AGENTS.md`](https://github.com/hagridious/oink-umbrella/blob/main/AGENTS.md) 的「从子仓开工」与「去哪找什么」回查（本地 `../oink-umbrella/AGENTS.md`）。

## 记忆

- 搜索：`oink-memory search "<query>" --scope oink-protocol`。
- scope 用 `oink-protocol/src/<path>`；决定/坑/被否方案写 memory，当前契约写本仓 docs。

## 闸门

```bash
node scripts/check-docs.mjs
node scripts/check-boundaries.mjs
```

## 边界闸门

`scripts/check-boundaries` 检查无 I/O/DB/HTTP/Leptos/Tauri 依赖；本地必跑，CI 的 `gates` 任务也会跑。
