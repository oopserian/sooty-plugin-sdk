# SOOTY 插件 SDK

给 [SOOTY](https://sooty.app)（本地优先的素材管理器）写插件用的东西都在这里。插件是跑在沙箱里的 WebAssembly 组件，能给新格式出缩略图和预览、导入时打标签、加右键命令、在后台分析素材、往详情面板里加一块。

| 目录 | 是什么 |
| --- | --- |
| [`PLUGINS.md`](PLUGINS.md) | 开发指南：清单怎么写、每种能力怎么用、沙箱的限制、怎么打包发布 |
| [`wit/`](wit/) | 插件接口 `sooty:plugin@1.3.0`，1.0 以前的在 `wit/v0.1/` 到 `wit/v0.29/` |
| [`src/`](src/) | Rust SDK（crate `sooty-plugin-sdk`） |
| [`template/`](template/) | 插件模板：给大于 10 MB 的素材打上「大文件」标签 |

从 `template/` 开始：复制出去，把 `Cargo.toml` 里的 SDK 换成 git 依赖，再照 [`PLUGINS.md`](PLUGINS.md) 的「十分钟写一个插件」编译、安装。

```toml
[dependencies]
sooty-plugin-sdk = { git = "https://github.com/oopserian/sooty-plugin-sdk", tag = "v1.3.0" }
```

SDK 版本号的前两位就是插件接口的版本：`v1.3.x` 对应清单里的 `api = "1.3"`。接口从 1.0 起只加不改：照 1.0 编的插件在以后每个 1.x 里照常能用。

## 许可证

MIT（见 [`LICENSE`](LICENSE)）。你写的插件归你，开源、闭源、收费都行。

## English

Everything needed to write plugins for [SOOTY](https://sooty.app), a local-first asset manager: the WIT interface (`sooty:plugin@1.3.0`), the Rust SDK (`sooty-plugin-sdk`), a starter template and the guide (`PLUGINS.md`, in Chinese). Plugins are sandboxed WebAssembly components built for `wasm32-wasip2`. MIT licensed.
