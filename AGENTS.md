# AGENTS.md - oink-protocol

## 角色

Oink 的 wire 契约与纯函数库。客户端（CLI、canvas UI、MCP）与服务端（oinkd）共用这一份定义。

## 边界

- **不依赖 I/O**：没有数据库、HTTP 框架、文件系统、Leptos/Tauri；wasm 与 native 都必须能编译。`state::default_data_dir` 读进程环境变量属于数据目录契约的例外。
- 放跨端 wire DTO、常量、错误码、事件名，以及跨端不变量/纯逻辑（`ops`/`tidy` 参数、`theme`/`palette`、`table`、`rich`、`ext` 纯模型等）；单端 UI 组件/交互/布局 helper 留 owner 仓；编码跨端数据语义的纯函数即使当前仅一端调用也留本仓。
- **跨端 wire 形状只在本仓定义**：消费方 import，不另写同名本地 struct；只单端使用的内部 DTO 留 owner 仓，并在契约里写明。
- **不抄其他仓的资产快照**：CSS、布局/主题配置、整份 fixtures 等不复制进本仓；跨仓一致性由 owner 仓的测试/闸门读本仓纯函数校验。`tests/fixtures/` 只放本仓自有的最小测试输入。
- 扩展规范/权限/runtime 归 `oink-extensions`；本仓只放共享纯模型（`ext::*`）、`oink.ext/1` 数据信封的纯形状校验（`types::kinds`）与 `/api/extensions` API 投影（`types::extensions`），不放 manifest/schema 策略校验、签名、安装策略或 canvas 运行时。
- 改 wire 形状 = 契约变更；只加不减，旧字段/旧枚举值保留；已退役类型经数据迁移后移除（如 retired todo/document/line）。
- 不放服务端策略（持久化、迁移、权限、manifest 校验）和 UI 组件渲染；`theme` / `palette` 的 token、CSS 值与 class 名是共享展示契约（服务端导出 SVG/主题也要用），不是渲染实现。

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
- 开发阶段固定 `0.1.0`，不加版本、不推 tag；发布窗口再统一抬版本（core / cli / canvas 当前是本地 path 依赖）。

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
