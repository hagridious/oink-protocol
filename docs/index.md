# oink-protocol 文档

## 是什么

Oink 的 wire 契约与纯函数层。`oinkd`、`oink` CLI、`oink-canvas` 都依赖它，保证同一个字段只有一种拼写。

## 模块

| 模块 | 内容 |
|---|---|
| `types` | Board / Card / Group / Collection / Item / Placement / Asset / Contact / Annotation / Search / Settings / 事件等 DTO |
| `ops` | 客户端保存用的 op 类型、`GRID`、`MAX_OPS`、幂等指纹 |
| `theme` / `theme_color` | 主题文件形状、内置种子、颜色数学 |
| `ext` | `oink.ext/1` 的共享模型：abi、action、limits、model、poster |
| `mime` / `base64` / `url_encoding` / `text_span` | 跨端唯一实现的小工具 |
| `bilibili` / `map_embed` / `draw` / `palette` | 纯识别、几何、色板 |

## 消费者

- `oink-core`：服务端 JSON 形状、事件、op 校验。
- `oink-cli`：请求/响应类型。
- `oink-canvas`：UI 与 host 的共享类型。

## 版本

当前 `0.1.1`。core / canvas 暂时用本地 path 依赖；最终整改后锁 git tag `protocol-v0.1.1`。新增字段按 semver minor，破坏性变更走 major。
