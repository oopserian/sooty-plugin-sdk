# SOOTY 插件开发指南

插件是跑在沙箱里的 WebAssembly 组件（`wasm32-wasip2`）。一个插件是一个文件夹：

```
my-plugin/
├── sooty-plugin.toml    清单：插件是谁、能做什么
├── plugin.wasm          编译好的插件
└── models/              清单里写的 ONNX 模型（只有用「本机推理」的插件有）
```

## 插件能做什么

| 能力 | 清单 | 要实现的函数 | 什么时候被调用 | 接口版本 |
| --- | --- | --- | --- | --- |
| 缩略图 | `[thumbnail]` | `generate_thumbnail` | 给清单里的格式出缩略图 | 0.1 |
| 导入钩子 | `[import_hook]` | `on_import` | 素材导入以后，每批最多 500 个 | 0.1 |
| 命令 | `[[commands]]` | `run_command` | 用户对选中的素材运行；也能放进菜单栏、右键的「导出」，换掉原文件（0.10），打开工作台把几张素材排成一张（0.13，`studio_setup`、`compose`） | 0.1 |
| 后台分析 | `[analyzer]` | `analyze` | SOOTY 空闲时把素材一个个交过来 | 0.3 |
| 详情面板 | `[[panels]]` | `render_panel` | 详情面板显示这块时，插件给数据，宿主来画 | 0.3 |
| 预览 | `[preview]` | `open_preview` 加上画的函数 | 插件说文件是什么样，缩略图和预览由宿主来画（字体还能交一份装进系统的，0.28；书按章交段落、排版归宿主，0.29；分页的文档能找字、选字，1.1） | 0.5 起，见「预览」 |
| 标签建议 | `[suggest]` | `suggest_tags` | 用户要建议标签时，给出候选 | 0.6 |
| 代码块画成图 | `[diagrams]` | `draw_diagram` | 看 Markdown 时，把清单里的语言（Mermaid 这类）的代码块画成图 | 1.1 |
| 滤镜 | `[[looks]]` | `read_look`、`look_colors` | 看图时底下那一排滤镜里多出清单里写的几种。插件只交配方，宿主来画 | 1.2 |
| 认图里的文字 | `[text-reader]` | `read_text` | 用户选了用这个插件认字时，后台把图一张张交过来 | 0.7 |
| 认网址 | `[resolver]` | `resolve` | 用户把清单里写的网址交给 SOOTY 时，插件交回网页上视频、图片的下载地址（网页是一条帖子时交回整条帖子，0.23；长文按段写，0.24；先存小份，0.25；点了「存」先看一眼，0.26；会动的照片，0.27） | 0.12 |

一个插件可以有好几种能力。不管哪种能力，都能用宿主给的功能：读素材文件、改素材、写字段、生成新文件、图上的区域、设置项、联网、系统字体、本机 AI、本机推理，见「宿主给的功能」。

## 十分钟写一个插件

下面写一个「按文件大小打标签」的命令插件。完整代码就在这个仓库的 `template/`，可以直接复制这个文件夹改。

### 1. 准备

装好 Rust（edition 2024），加上编译目标：

```bash
rustup target add wasm32-wasip2
```

新建一个 crate，`crate-type` 必须是 `cdylib`：

```toml
# Cargo.toml
[package]
name = "size-tags"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
sooty-plugin-sdk = { git = "https://github.com/oopserian/sooty-plugin-sdk", tag = "v1.3.1" }
```

SDK 版本号的前两位就是插件接口的版本：`v1.3.x` 对应清单里的 `api = "1.3"`。

### 2. 清单

```toml
# sooty-plugin.toml
id = "yourname.size-tags"
name = "按大小打标签"
version = "0.1.0"
api = "1.3"
description = "把大于 10 MB 的素材标成「大文件」"
author = "你的名字"
icon = "scales"
summary = "大文件一眼认出来"
category = "organize"

[[commands]]
id = "tag-big"
title = "标出大文件"
description = "大于 10 MB 的打上「大文件」标签"
```

### 3. 代码

```rust
// src/lib.rs
use sooty_plugin_sdk::*;

struct SizeTags;

impl Plugin for SizeTags {
    fn run_command(command: &str, assets: Vec<Asset>) -> Result<CommandResult, String> {
        if command != "tag-big" {
            return Err(unknown_command(command));
        }
        let patches: Vec<AssetPatch> = assets
            .iter()
            .filter(|a| a.size > 10 * 1024 * 1024 && !a.tags.iter().any(|t| t == "大文件"))
            .map(|a| patch(&a.id).add_tag("大文件"))
            .collect();
        let message = format!("标出了 {} 个大文件", patches.len());
        Ok(CommandResult::patches(patches, message))
    }
}

register_plugin!(SizeTags);
```

### 4. 编译和安装

```bash
cargo build --release --target wasm32-wasip2

DIR=~/Library/Application\ Support/SOOTY/plugins/yourname.size-tags
mkdir -p "$DIR"
cp sooty-plugin.toml "$DIR/"
cp target/wasm32-wasip2/release/size_tags.wasm "$DIR/plugin.wasm"
```

打开 SOOTY 设置（⌘,）的「插件」页，点「重新加载」。选中几个素材，点详情面板里名字下面那行的拼图块按钮（插件命令），菜单里就有「标出大文件」了；右键菜单的「插件」里也有。

开发时也可以用环境变量 `SOOTY_PLUGIN_DIR=/path/to/dir` 指定一个插件目录。同一个 id 的插件按这个顺序用前面的：`SOOTY_PLUGIN_DIR`、插件目录 `plugins/`、插件中心装的和随 SOOTY 附带的。

## 清单

| 键 | 说明 |
| --- | --- |
| `id` | 全局唯一，写成「作者.插件名」，不能有 `:` 和 `/` |
| `name`、`description` | 名字、说明 |
| `version` | 插件的版本，按 [semver](https://semver.org) |
| `api` | 用的接口版本，比如 `"1.3"` |
| `author` | 作者 |
| `icon` | 图标，见下面 |
| `[art]` | logo、主题色和介绍用的小画，见下面的「logo 和小画」 |
| `summary` | 一句话简介，十几个字，说它让 SOOTY 多了什么。插件中心和「已安装」的清单上一个插件只有一行，就显示这句。不写取说明的第一句 |
| `category` | 分类：`formats`（缩略图、预览）、`info`（字段、后台分析、面板）、`ai`（用模型认东西、写东西）、`organize`（打标签、转格式这类整理）、`create`（在工作台里把几张素材做成一张新图的、滤镜）。不写按能力猜，有工作台命令、带滤镜的算 `create` |
| `lang` | 清单本身用哪种语言写的，比如 `"zh-CN"`，见「多语言」 |

再加上每种能力自己的一节（`[thumbnail]`、`[[commands]]`…，见下面）和 `[i18n.<语言>]` 翻译。

### 图标

```toml
icon = "magic-wand"                # 插件的图标

[[commands]]
id = "export-workflow"
title = "导出 ComfyUI 工作流"
icon = "graph"                     # 命令自己的图标，不写就用插件的
```

写 [Phosphor](https://phosphoricons.com) 的图标名（regular 粗细），就是网站上点开图标看到的名字，小写、用 `-` 连接；实心的在名字后面加 `-fill`。不写、写错了显示拼图图标。一个插件有好几个命令时，给每个命令挑一个说明它做什么的图标。

### logo 和小画

```toml
[art]
color = "#3496EF"                         # 主题色
logo = '''<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">…</svg>'''
logo-dark = '''<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">…</svg>'''    # 深色主题用的
cover = '''<svg viewBox="0 0 240 110" xmlns="http://www.w3.org/2000/svg">…</svg>'''     # 装了以后是什么样
cover-dark = '''<svg viewBox="0 0 240 110" xmlns="http://www.w3.org/2000/svg">…</svg>'''
cover-image = "UklGR…"                    # 封面：一张图，WebP 或 PNG 的 base64
```

都可以不写。写了 `logo` 的，插件页、插件中心画它，没写的画上面的 `icon`；`cover` 现在的 SOOTY 没有地方画它，可以先不写，`cover-image` 画在插件自己那一页的顶上。这一节只是清单，不用升接口版本，不认得它的旧版 SOOTY 照旧画图标。

- **只画东西本身**：底子（中性的纸色）、圆角、右上角几圈线都由 SOOTY 画，所有插件一个样子。`logo` 透明底，`viewBox` 是 `0 0 100 100`，东西放在正中、占八成左右，四周留出线的地方；很小（24 点以下）时不画线、东西放大一点，太细的笔画会糊，少用。
- **主题色**：写成 `#RRGGBB`。角上的线用它（浅色、深色主题下各自调亮调暗），logo 里最显眼的那一处也用这个颜色，插件中心里一眼就分得开。不写的线是冰蓝的。
- **画风**：官方插件的 logo 是一块鼓鼓的软糖：没有描边，从上到下由深到亮的渐变，边上透一圈光（`<filter>` 里的 `feGaussianBlur` 能用），一个 logo 只画一样东西。你的不用照着画，但先缩到 20 点看看认不认得出。
- **小画**：`cover` 的 `viewBox` 是 `0 0 240 110`，透明底，画装了以后是什么样（前后对比、多出来的信息这类）。不要写字：画里不能有文字元素，非写不可的转成路径，挑哪种语言都看得懂的（数字、格式名）。
- **封面**：`cover-image` 是渲染图、照片这类 SVG 画不了的东西，透明底，横着放（1.7 比 1 左右），600 像素宽就够清楚。底子和东西后面的墙、脚下的台面由 SOOTY 画，浅色、深色主题用的是同一张。和小画一样不要写哪种语言的字。base64 以后不超过 64 KB，能换行。
- **深色**：`logo-dark`、`cover-dark` 给深色主题用，不写用浅色的那张。logo 里要把两样东西「切开」的描边用纸色：浅色 `#F5F7F9`、深色 `#2A2F37`。
- **SVG 里只能有形状和颜色**：不能有 `<script>`、`<image>`、`<text>`、`<style>`、`<foreignObject>`、链接，`href`、`url()` 只能指向同一张图里的 `#id`；每张不超过 64 KB。写了不让用的东西或者颜色写错了，那一样当没写。
- 改了要升插件的版本号（清单是打进插件包的）。

## 能力

### 缩略图

```toml
[thumbnail]
extensions = ["svg", "svgz"]
```

```rust
impl Plugin for MyThumb {
    fn generate_thumbnail(file: &File, ext: &str, max_size: u32) -> Result<Thumbnail, String> {
        let bytes = read_all(file)?;               // 大文件用 file.read(offset, len) 分段读
        let (w, h, rgba) = decode_and_scale(&bytes, max_size)?;   // 长边不超过 max_size
        Ok(Thumbnail::rgba(w, h, rgba, original_w, original_h))   // 原图尺寸不知道就填 0
    }
}
```

返回 RGBA8 像素（不预乘），宿主负责存盘。返回 `Err` 时这个素材显示「缩略图生成失败」。

### 导入钩子

```toml
[import_hook]
enabled = true
```

```rust
impl Plugin for MyHook {
    fn on_import(assets: Vec<Asset>) -> Result<Vec<AssetPatch>, String> {
        Ok(assets.iter().filter_map(|a| /* 需要改的才返回 */ None).collect())
    }
}
```

每批最多 500 个，只返回需要修改的素材。

原文件换了内容以后（在别的软件里改过、被插件换了原文件、撤销了换原文件），声明了字段（`[[fields]]`）的插件会对这些素材再收到一次 `on_import`，从新文件里重新读：这一次宿主只收你自己的字段（写的、删的），标签、文件夹、名字这些不收，用户导入以后自己改过的不会被盖回去。所以从文件内容里读字段的插件不用另写「重新读取」的命令。新文件里没有了的项要不要删，自己定：要删就在补丁里 `remove_extra`（导入时素材上还没有你的字段，删了也不碍事）。不想重读的（比如每读一次要联网调一次收费的服务），看交过来的素材上已经有没有你的字段，有了就跳过。

### 命令

```toml
[[commands]]
id = "orientation"
title = "按方向打标签"
description = "横图、竖图、方图"
extensions = ["jpg", "png", "webp"]   # 可省略：只处理这些格式
batch = 1                              # 可省略：选多了分批交，每批最多这么多个
```

- `run_command` 的第一个参数就是这里的 `id`。
- 详情面板里一个命令一行，只显示图标和 `title`，所以 `title` 要自己说清楚做什么：写「按方向打标签」，别只写「打标签」。
- `extensions` 不写就是什么素材都能用。写了的话，选中的素材里没有这些格式时不显示这个命令；格式混在一起时只把这些格式的交过来。不分大小写，带不带点都行。
- `batch`：一个个处理、选多了会超时或者内存不够的命令写上。宿主分批调用，结果合成一次修改；中途一批出错就停下，前面做好的留着。
- 返回的 `message` 显示成通知；不写的话宿主自己说改了几个。通知开头画这次改到的素材的小图（新生成的在前，什么都没改的画交给你的那些），`message` 里不用再写是哪几个文件。命令做的修改和生成的新素材都能撤销。

#### 放进菜单栏的命令

```toml
[[commands]]
id = "today"
title = "存下今天的必应壁纸"
tray = true
```

写了 `tray = true` 的命令放在菜单栏（Windows、Linux 是托盘）的菜单里，SOOTY 的窗口关着也能点。它不对选中的素材运行，`run_command` 拿到的素材列表是空的，适合从网上拉图这类生成新文件的命令。不能和 `extensions` 一起写。旧版 SOOTY 不认识 `tray`，会把它当成普通命令，所以插件最好不管拿到什么素材都照样做。

#### 导出命令（接口 0.8）

```toml
[[commands]]
id = "export"
title = "其他格式或尺寸"
export = true
batch = 1
extensions = ["jpg", "png", "heic"]
```

写了 `export = true` 的命令放在右键菜单的「导出」里。用户先填参数（见下面），再选一个文件夹，插件返回的新文件存进那个文件夹，不导入素材库：

- 只用 `new_files`：文件名只取最后一段，同名的宿主自动改名；`from`、`tags`、`annotation`、`extra` 不用。不用 `patches`。
- `message` 只在一个文件也没给时当成原因告诉用户。
- 一批出错，宿主记下来接着做别的批，最后告诉用户哪些没导出。
- 不能和 `tray = true` 一起写。

#### 命令参数（接口 0.8）

命令可以要用户在运行前填几项（最多 8 项），宿主弹表单，填好、查过才交给插件：

```toml
[[commands.params]]
id = "format"
name = "格式"
type = "choice"                  # 几个里挑一个，交给插件的是选项的 id
options = [{ id = "jpeg", name = "JPEG" }, { id = "png", name = "PNG" }]
default = "png"                  # 可省略，省略是第一个

[[commands.params]]
id = "size"
name = "长边"
type = "number"                  # 数字，可以空着
min = 16                         # min、max、unit、placeholder 都可省略
max = 8192
unit = "px"
placeholder = "原尺寸"

[[commands.params]]
id = "prefix"
name = "前缀"
type = "text"                    # 一行字（默认），可以空着，最多 1000 个字
```

```rust
fn run_command(command: &str, assets: Vec<Asset>) -> Result<CommandResult, String> {
    let size = arg("size").and_then(|s| s.parse::<u32>().ok());   // 空着是 None
    let format = arg("format").unwrap_or_default();                // 选项总有值
    // …
}
```

- `arg(id)` 只在 `run_command` 里有值。交过来的值宿主查过：选项一定是清单里的一个，数字在 `min`、`max` 之间，前后的空格去掉了。
- 表单打开时填的是用户上次填的（宿主记着），对不上清单了（改了范围、去掉了选项）用默认值。
- 菜单栏的命令不弹表单，用默认值跑。
- 清单写错（id 重复、默认值不在选项里）插件加载不了，日志里有原因。

接口 0.10 起参数还能这样写：

```toml
[[commands.params]]
id = "size"
name = "长边"
type = "number"
presets = [3840, 2560, 1920]     # 常用的几档（最多 5 档，要在 min、max 之间）：排成一排，前面一档是空着（名字是 placeholder），后面一档「自定」
placeholder = "原尺寸"

[[commands.params]]
id = "strip"
name = "去掉拍摄信息"
type = "toggle"                  # 一个勾，交给插件的是 "true" 或 "false"；default 可写 true，省略是不勾
hint = "位置、相机型号"          # 淡一点的一句说明：勾的跟在名字后面，别的写在控件下面；哪种参数都能写
```

- 数字的 `unit` 写 `KB` 的当文件大小：常用的几档显示成「500 KB」「1 MB」（`presets = [500, 1024]`），交给插件的还是 KB 的数。这个单位别在 `[i18n]` 里翻译。

#### 批量窗口（接口 0.10）

```toml
[[commands]]
id = "compress"
title = "压缩图片"
review = true
action = "压缩"                  # 按钮上的动作，宿主配上个数写成「压缩 12 个」；省略是「运行」
batch = 1
```

写了 `review = true` 的命令不弹表单，在一个大一点的窗口里跑：上面一行一张列着交给它的素材（小图、名字、多大，点一张看大图），下面是参数；
跑的时候每做完一批，那几行写上结果（从多大到多大、原样、没成），能停下、能关掉窗口在后台接着做；做完了点一张拖中间的线比前后，能整批撤销。

- 适合一次处理很多张、做完想看看效果的命令（压缩、换格式）。写上 `batch`，一张张的结果才出得快。
- 一张的结果宿主自己看出来：返回了 `replaced` 或者从它生成了 `new_files` 的算做好了，都没有的算原样，
  原样的原因写在 `message` 里（「已经够小了」），点开那张时显示；几张说的一样的话宿主合成一句、写上几次。
- `replace = true` 的命令在窗口里多一行「存成」：另存一份（插件给的内容导入成新素材，放在原图所在的文件夹，标签、备注跟着原图，原文件不动）
  或者替换原图。第一次是另存一份，之后记住用户上次选的。插件不用管选了哪种，照样返回 `replaced`。
  按钮上写着个数，所以超过 20 个也不再另问。
- 不能和 `export`、`tray` 一起写。

#### 估大小（接口 0.17）

```toml
[[commands]]
id = "compress"
title = "压缩图片"
review = true
estimate = true
batch = 1
```

```rust
fn estimate_command(_command: &str, assets: Vec<Asset>) -> Result<Vec<SizeEstimate>, String> {
    let quality = arg("quality");
    let mut out = vec![];
    for a in &assets {
        match guess(a, quality.as_deref())? {
            Some(size) => out.push(SizeEstimate::new(&a.id, size)),
            None => out.push(SizeEstimate::unchanged(&a.id, a.size)),   // 压不小，会原样留着
        }
    }
    Ok(out)
}
```

写了 `estimate = true` 的命令，批量窗口里填参数的时候，宿主拿窗口里现在的参数（照样用 `arg` 读）问插件「跑完以后每张大概多大」，
标题旁边写一共从多大到约多大，每一行、点开的那张也写这一张的；用户换了参数宿主再问一遍。

- 要快：用户每换一次参数就要把交来的都估一遍，一张最好只花真跑的十分之一（比如只处理一部分像素、按面积放大）。不用很准，宿主写的是「约」。
- 大小是跑完以后的文件（换上的原文件、生成的新文件）。不会动它的给 `SizeEstimate::unchanged`（大小写原来的），宿主照「原样」算；估不出来的不给。
- 分批照 `batch`，几批同时问。用户改了参数，没问的不再问，在跑的那批结果扔掉。运行时间的上限和命令一样。
- 要和 `review = true` 一起写（估的大小显示在批量窗口里）。

#### 换原文件（接口 0.10）

```toml
[[commands]]
id = "compress"
title = "压缩图片"
replace = true
batch = 1
extensions = ["jpg", "png", "webp"]
```

```rust
let data = read_asset(&a.id)?;
let smaller = compress(&data)?;
Ok(CommandResult::replaced(vec![replace_file(&a.id, smaller)], ""))
```

写了 `replace = true` 的命令能把交给它的素材的原文件换成新的（压缩、去掉拍摄信息这类）：

- 只换这次交给插件的素材，一个素材只认第一份；空的、和原来一模一样的不换；原来是图片的，换上的要还是同一种格式（看文件头，不看扩展名），不然不换、告诉用户。
- 宿主换完重读尺寸、大小、缩略图和颜色，记成一次修改。换下来的原文件临时留着，撤销时换回去；关掉 SOOTY 以后就清掉了，所以只在这之前能撤销。超过 20 个时宿主先问用户一声（在批量窗口里跑的不问，见上面）。
- 不写 `message` 时宿主自己说换了几个、一共小了多少；写了的话接在后面。没换的原因（「已经够小了」这类）写在 `message` 里。
- 不能和 `export`、`tray` 一起写。没写 `replace` 的命令返回的 `replaced` 宿主不收。
- 要几张一起跑、显示进度的写上 `batch`：宿主几批同时交给插件，一批出错接着做别的批。

#### 库外的文件

```toml
[[commands]]
id = "compress"
title = "压缩图片"
action = "压缩"
replace = true
outside = true
extensions = ["jpg", "png", "webp"]
```

写了 `outside = true` 的命令也能处理素材库外面的文件：用户在访达、桌面、别的应用里拖着文件时，SOOTY 把能用的命令列出来，文件拖到哪个上就交给哪个，不导入素材库。

- 交来的素材是宿主照文件临时包的：有 `name`、`ext`、`size`，认得的图片有 `width`、`height`，`folders` 是文件所在的那个文件夹的名字；没有标签、评分、备注、来源网址、`extra`、字段，也没有缩略图。`id` 只在这次调用里有用。
- 结果存在原文件旁边，原文件不动：`replaced` 不换原文件，另存成「原名 动作.扩展名」（动作是清单的 `action`，没写用 `title`），和原来一模一样的不存；`new_files` 用你起的名字，存在 `from` 的那个文件旁边（没写 `from` 的存在这批第一个旁边）。同名的宿主自动改名，不覆盖。`patches` 没有素材可改，不收。
- 参数用用户上次填的，没填过的用默认值，用户看了结果能改参数再跑一次。
- 不能和 `tray = true` 一起写。工作台命令（`studio = true`）不用写，本来就能。
- `outside` 只是清单里的键，哪一版接口都能写，旧版 SOOTY 不认识会忽略。

#### 工作台（接口 0.13）

```toml
[[commands]]
id = "arrange"
title = "排成一张"
studio = true
pieces = { min = 2, max = 9 }    # 可省略：最少、最多几张，省略是 1 到 20，最多 50
kinds = ["image"]                # 可省略：收哪几类素材（image、video），省略是只收图片
```

写了 `studio = true` 的命令不是点一下就跑完，而是打开一个工作台窗口：左边是大预览，右边一栏是插件给的参数，底下是导出和存进素材库。
插件把交来的几张素材排成一张画面，只给数据；解码、画、导出都是宿主的事。用户在工作台里能：

- 往窗口里拖图：落在空处是加一张，落在某一张上是换掉它；选中一张按删除去掉。张数超出 `pieces`、类别不在 `kinds` 里的宿主挡掉；
- 在预览上把一张拖到另一张上，两张换位置；散着摆的画面拖到空处就放在那儿（挨近别的图的边、画面的中线时吸一下），拖角能缩放，排好的格子拖到空处回原位；
- 双击一张调裁切，点能改的字直接改；
- 导出 PNG、JPEG（有时间轴的导出视频），或者存进素材库（能撤销）。

插件实现两个函数，用到自己画的图、三维网格的再实现两个：

```rust
use sooty_plugin_sdk::studio::*;

fn studio_setup(_command: &str, pieces: Vec<Piece>) -> Result<Setup, String> {
    Ok(setup(vec![
        param("style", tr("风格", "Style"), ParamKind::Styles(vec![choice("paper", tr("纸", "Paper")), choice("plain", tr("简洁", "Plain"))])),
        param("gap", tr("间距", "Gap"), ParamKind::Number(NumberRange { min: 0.0, max: 80.0, step: 1.0, value: 24.0 })),
        param("bg", tr("底色", "Background"), ParamKind::Color(vec![0xF4EFE6FF, 0x1E1E1EFF])),
        param("shuffle", tr("换一换", "Shuffle"), ParamKind::Seed),
    ]))
}
```

- `studio_setup`：打开时、交来的素材变了时调，给右边那一栏的参数（`Styles` 带小图的选项、`Segment` 分段按钮、`Tiles` 带简笔图标的格子（接口 0.18 起）、`Swatches` 带小样的方块（接口 0.21 起）、`Color` 色点、`Text`、`Number`、`Toggle`、`Seed` 换一换；
  三维的 `Orbit`、`Focus`、`Zoom`、`Pan`（接口 0.20 起）用户直接在预览上调（接口 0.18 起 `Orbit` 在这一栏还有一个机位球），`Shots` 几个常用镜头是一排简笔图标，见下面的「三维场景」；
  `Area`（接口 0.20 起）是一张交来的图的小图，用户在上面拖框选哪一块）、
  时间轴（`timeline`，会动的画面，见下面）和导出尺寸（`preset`，`Size::LongEdge` 长边多少、`Size::ShortEdge` 短边多少（1.3 起，很长的画面用）、`Size::Fixed` 正好多大，不给的宿主给长边 2048、4096 两种；宿主在最后补一项「自定…」，用户自己填宽、高，和 `Size::Fixed` 一样）。
  哪些选项能选（`disabled`）、推荐的颜色可以跟着素材变（比如从图里挑颜色，图用 `read_image` 读）。参数的值在 `compose` 里用 `arg` 读，
  `arg_f32`、`arg_bool`、`arg_color`、`arg_seed` 读起来方便；用户没动过的读到默认值。`when` 让一个参数只在别的参数是某个值时出现：同一个参数写几次是「是其中一个」（`.when("layout", "grid").when("layout", "rows")`），不同的参数都要满足。
  - 选项格子（`Tiles`，接口 0.18 起）：一行三格，图标在上、名字在下，给设备、机型这类一眼要看出是什么的选项用（别的选项还是 `Segment`）。
    用 `tiles(vec![tile(值, 名字, 图标), ..], 默认值)` 写，最多 12 格；图标和常用镜头的一样，是 24×24 格子里的 SVG 路径。
  - 小样方块（`Swatches`，接口 0.21 起）：一行五个小方块，每个是你画的一张小样，名字在悬浮提示里，给背景、材质这类一眼要看到样子的选项用。
    用 `swatches(vec![swatch(值, 名字, 小样), ..], 默认值, 能不能放自己的图)` 写，最多 24 个。小样是一张二维画面（`Canvas`，画成正方形的最好），
    宿主画一次就留着，不跟着别的参数变；最多 200 层，只能用你自己画的图（`Layer::image`、`Fill::Pattern`）和现成的底纹（`Layer::shader`），不能用交来的素材。
    深色界面里要换个样子的，写 `swatch(值, 名字, 浅色的).night(深色的)`（接口 1.3 起）：用户换了深浅色，宿主自己换，不会再问一遍 `studio_setup`。
    一行几格、什么比例用 `setup(..).thumbs(参数 id, 一行几格, 宽 / 高, &[])` 写（接口 1.3 起），小样就照这个比例画，高的一格看得清细节。
    能放自己的图的，最后一格是「+」：用户选一张图（或者把图拖到这一格上），这个参数读到 `OWN`（`"own"`，所以别拿它当值），
    画的时候用 `Layer::own(参数 id, 宽, 高)` 把那张图铺满框（和 `Layer::piece` 一样照 cover 裁）。三维里贴到屏幕上（`Texture::UserImage(参数 id)`）要自己算取哪一块，
    `own_aspect(参数 id)` 读到那张图的宽高比（接口 1.2 起）。
  - 刚才的值（接口 1.2 起）：只在动的时候才有的样子（折叠屏开合时糊开、动得快时的拖影），在 `Setup` 上写 `.trail(参数 id)`，
    `compose` 里用 `arg_past(参数 id)` 读那个数字参数刚才的值：最近 0.4 秒里的 24 个，头一个是六十分之一秒以前的，越往后越早；停着的是空的。
    时间轴上走着的、用户拖着滑条的都有，停手以后宿主接着重画到停稳。别自己记上一帧：导出、拖进度条时帧不是挨着要的。只有 `Number`、`Dial` 有，最多 8 个。
  - 分块（接口 0.22 起）：参数多的，用 `.group(标题)` 把一起调的几个放进一块卡片（比如「设备」「镜头」「背景」），标题照界面语言给。
    连着几个写一样标题的进同一块（中间隔着不显示的参数不算断开），名字和标题一样的参数不再写名字（卡片里只有一个主要的参数时，把它的名字写成标题）；
    没写的照老样子一个个排。卡片里的控件紧凑一点：`Tiles` 排成一排图标、名字写在底下（名字长的放不下时分几行），`Shots` 是图标带名字的按钮，`Toggle` 是一行名字带拨动开关。
    `Segment` 的选项可以写 `.color(0xRRGGBBAA)`，名字前面画一个这个颜色的小圆点（机身、外壳的颜色这类）。
  - 一换就要换掉别的参数的（换设备以后镜头、角度范围、导出尺寸都不一样），在那个参数上写 `.refresh()`（接口 0.18 起）：用户换了它，宿主再调一次 `studio_setup`，
    这时 `arg` 读得到现在每个参数的值，照着给新的一套。宿主照新给的排右边那一栏：id 和定义（种类、选项、范围、默认值）都没变的参数留着用户调过的值，
    变了的、新加的回到新的默认值，常用镜头选中着哪个就把那个镜头的参数再换一次，导出尺寸照 `preset` 的 id 留着。别的参数不用写，换了只重画。
- `compose`：把素材排成画面，返回 `Scene::Canvas`（二维）或 `Scene::Stage`（三维）。打开时、改一下参数、拖完一下、画 `Styles` 的小图（每个选项各一次，`frame.draft` 是 true）、
  导出（有时间轴的每一帧）都会调，所以只拼数据、要快。例子见 SDK 里 `studio` 模块的开头。
  - 画面的单位自己定，宿主整张等比缩放，线宽、投影、字号跟着缩放。`layers` 从下往上画；组摊平写：组排在它的子层前面，子层的 `parent` 写组的序号（`Canvas::push` 返回的）。
  - 画素材用 `Layer::piece(slot, 宽, 高)`：铺满框，用户调过的裁切宿主照着取。素材那层（或者包着它的组）写上 `slot`，预览上才能拖、能换、能调裁切。
  - 按 `pieces` 的顺序排。画面默认是排好的格子：拖一张到另一张上两张换位置，拖到空处回原位，你不用管拖开、缩放。
    散着摆的版式写 `Canvas::new(..).free(true)`：`offset_x`、`offset_y` 是用户把它拖开了多少，加在你排的位置上；`scale` 是拖角缩放了多少，
    绕你排的那一块的中心缩放；`turn` 是转了多少度（顺时针，接口 1.3 起），也绕那个中心，排在你自己的角度上面；`order` 大的画在上面。
    `free`、`scale` 是接口 0.14 起才有的，0.13 的画面一律当散着摆的。
  - 影子、伸到外面的小装饰（接口 1.3 起）：放在素材那个组里，写 `Layer::loose()`。宿主描选中的框、放把手、吸附对齐时当它不在，框才贴着素材。
  - 格子之间的缝能拖（接口 1.3 起）：排好的格子写 `Canvas::seam(seam(参数 id, 一头, 另一头, 现在的数, 拖一个单位变多少, (最小, 最大)))`，
    缝横平竖直。用户拖着它时宿主改那个值再调 `compose`，用 `arg_f32(参数 id)` 读新的数照着排；没拖过读不到，用你自己的。这个参数不用写进 `studio_setup`，
    id 里带上它是哪种版式的第几条缝，换了版式才不会串。最多 64 条，用户双击一条放回你排的。
  - 切成几张（接口 1.3 起）：`Canvas::slices(几)` 让导出从左到右切成一样宽的几张图（2 到 20），预览上画出切在哪，导出成 PDF 时一张一页。导出尺寸写整条的。
  - 点中一张时的按钮（接口 1.3 起）：给那一张换一样东西的（比如换一种边框），在 `Setup` 上写 `.piece_tool(piece_tool(键, 名字, 图标, &[值…]))`，
    它排进贴着素材的那条按钮里，点一下换成下一个值，`compose` 里用 `piece.text(键)` 读；没点过时读不到，当成头一个。图标和 `shot` 的一样是一条 SVG 路径。
    只在某种版式里有的写 `.when(参数 id, 值)`。最多 4 个。
  - 能改的字写 `TextBlock::editable(key, slot)`：`slot` 是 None 的改完用 `arg(key)` 读，有 slot 的用那张的 `piece.text(key)` 读。
  - 字由宿主排，`measure_text` 能先量出多宽多高。`family` 写字体名，几个用逗号隔开，最后写 `serif`、`sans-serif`、`monospace`。和 CSS 一样一个字一个字挑：前面的电脑上没有、或者有但没有这个字，就用后面的，所以英文字体后面接一个中文字体（`"Didot, Songti SC, serif"`），中文就不会掉到系统默认的字上；都没有的从系统字体补。用的是用户电脑上的字体。
  - 投影（`Layer::shadow`）的偏移、模糊用画布的单位，不跟着那层转，转过的东西影子也朝一个方向。
  - 糊开（`Layer::blur(半径)`，接口 0.21 起）：整层（组连着它的子层）糊开，半径用画布的单位，和 CSS 的 `blur()` 一样（是高斯模糊标准差的两倍）。
  - 现成的底纹（`Layer::shader`，接口 0.21 起）：宿主现画的几种动态背景，照开源的 [Paper Shaders](https://shaders.paper.design)（Apache-2.0）改写，
    算式、参数和它一样，插件不用带图，放多大都清楚。用 `shader(种类).colors(&[..]).param(名字, 值).time(秒)` 写，`Layer::shader(底纹, 宽, 高)` 铺满那个框。
    框当成 240 个像素高（宽照比例）的画布：网格渐变、颗粒渐变照 cover 铺满，流纹、神经纹 100 个像素一格，所以预览和放大导出看到的是同一张，
    框的比例变了画面跟着变（不是拉伸）。每种都认 `scale`（放大几倍，默认 1）、`rotation`（度）、`offset-x`、`offset-y`（按框算，往右、往上）；
    没给的参数用下面的默认值，认不得的不管，认不得的种类画成第一个颜色。会动的照 `time` 画：要动起来拿 `frame.time_ms` 换算，乘上想要的快慢。
    它们不是一圈一圈的，时间轴首尾要接得上自己想办法（比如最后一秒叠一层一圈前的样子慢慢淡进来）。颜色最多 10 个，参数最多 32 个。
    - `mesh-gradient` 网格渐变：几团颜色流动，颜色 1 到 10 个；`distortion` 0.8、`swirl` 0.1、`grain-mixer` 0、`grain-overlay` 0。
    - `static-mesh-gradient` 静态网格渐变：不看 `time`，颜色 1 到 10 个；`positions` 2、`wave-x` 1、`wave-x-shift` 0.6、`wave-y` 1、`wave-y-shift` 0.21、`mixing` 0.93、`grain-mixer` 0、`grain-overlay` 0。
      两个 `shift` 一圈是 1，要动起来让它们来回荡。
    - `warp` 流纹：颜色 1 到 10 个；`distortion` 0.25、`swirl` 0.8、`swirl-iterations` 10、`proportion` 0.45、`shape-scale` 0.1、`shape` 0（0 格子、1 条纹、2 边缘）、`softness` 1。
    - `grain-gradient` 颗粒渐变：第一个颜色是底色，后面 1 到 7 个是渐变；`intensity` 0.5、`noise` 0.25、`softness` 0.5、
      `shape` 4（1 波浪、2 圆点、3 曲线拼块、4 四角、5 涟漪、6 色团、7 球）。
    - `neuro-noise` 神经纹：三个颜色，前景、中间、底色；`brightness` 0.05、`contrast` 0.3。
  - 颜色一律是 `0xRRGGBBAA`。最多 5000 层。
- 接口 1.2 起的几种参数：
  - `dial(范围, 一档, 默认值, "{} mm")` 是带单位的滑块，`arg` 读到的还是光一个数；焦距、色温这类小的地方要细的用 `dial_by_ratio`，滑块和机位点之间都照倍数走。
  - `sun(..)` 是灯从哪个方向照过来：宿主画一个小球，拖着球上的灯改。`arg_pair` 读到两个角度，`toward` 换成方向，正好写进布光里灯的 `toward`。
  - `ParamKind::Spot` 是点一下对焦在点中的那一点上：转相机、换焦距以后还对在它上面，比 `Focus`（记的是离相机多远）好用。`arg_spot(id, 自己挑的那一点)` 读到要对焦的点，
    自己算它离相机多远（顺着相机看的方向量）写进 `lens`。
  - 渐变：`gradient_param(gradient(GradientForm::Linear, 90.0, &[0xFFFFFFFF, 0xD6DAE0FF]), &[])` 让用户自己调一段渐变，宿主画形状（纯色、一头到另一头、圆的、绕一圈、几团混在一起、透明）、
    色标条、角度和一排现成的。第二个参数给几个从素材里取的颜色，宿主拿它们再配几段。`arg_gradient(id)` 读，`gradient_shader(&渐变, 走到哪)` 换成底纹：
    放进 `Layer::shader` 当二维画面的底，或者放进三维场景的 `stage.set` 铺在后面。颜色在 OKLab 里混，中间不发灰。`GradientForm::Clear` 是透明，自己不铺底就行。
  - 电脑上的桌面壁纸：`wallpapers()` 是一种小图格子，排着用户现在的桌面、系统自带的壁纸，最后一格放自己的图。挑了哪张都和放了自己的图一样，画的时候用 `Layer::own(参数 id, 宽, 高)`；
    没挑过时是现在的桌面。插件拿不到文件名和路径。
- 三维场景（`Scene::Stage`）：长度的单位自己定，前后一致就行，y 朝上；宿主照 `frame` 的宽高画，比例跟着导出尺寸变，相机要按 `frame` 的宽高比取景。
  - 网格用键（`node.mesh`）交给宿主，宿主没有这个键时调 `studio_mesh` 要；网格的形状跟着参数变的，把参数写进键里。最多 256 个节点，`transform` 是按列存的 4×4 矩阵。
  - 屏幕写在 `surface.screen`：贴图当成发出来的光，上面盖着一层玻璃（粗糙度用 `surface.roughness`，`matte` 是磨砂屏），`rect` 选贴图的哪一块，`glow` 多亮。
    `rect` 可以超出 0–1，超出的地方是黑的（屏幕没亮）：截图和屏幕的比例不一样、要整张放进去时用（接口 0.18 起写明）。
    画素材的节点写上 `slot`，预览上点它才知道是哪张。透明的节点（`blend`）点穿过去。
  - 背景和二维画面的 `Fill` 一样，坐标按画面算（左上 0、右下 1）；`Fill::None` 是透明底，不能用 `Pattern`。`exposure` 每加 1 亮一倍。
  - 背景画面（`stage.scenery`，接口 0.21 起）：三维的东西后面铺一张二维画面（`Canvas`，宿主照 cover 铺满整个画面，不能用交来的素材，可以用 `Layer::own` 放用户自己的图），
    盖在 `backdrop` 上面；`blur` 是把它整个糊开多少（占画面高的比例，0–1），比如照景深把背景糊开。画面的透明处、景深糊开的边在线性光里叠，不发灰。
    三维的部分没变、只有背景画面变（会动的背景）时，宿主只重画背景再叠一次，所以会动的背景放这里比放进三维场景里快得多。
    环境光是宿主自带的摄影棚，`env_yaw` 绕竖轴转它：0 时主光在左前上方，正前方左右各 60 度里没有灯，屏幕上反不出灯来，截图里的黑还是黑的。
  - 贴在场景里的二维画面（`Stage::sheet`，接口 1.3 起）：把一张 `Canvas` 带进场景，贴在 `node` 的屏幕上（第一张是 `Texture::Sheet(0)`），最多 4 张，里面能用素材。
    画面没变时宿主用上次画好的，所以相机转来转去很省；相机动的时候别顺手改画面里的东西。
  - 自己布光（`stage.rig`，接口 1.2 起，要清单里 `api = "1.2"` 以上）：四周一圈从脚下到头顶渐变的墙，加最多 8 块柔光箱，换掉自带的摄影棚。全是数，每一帧都能不一样，灯跟着参数、时间动也不会慢。
    `Rig::new([0.1; 3], [0.36; 3], [0.46; 3]).light(Light::new((-1.0, 1.0, 0.3), (0.4, 0.5), [4.0, 3.8, 3.6]).edge(0.5, 0.5).close(0.4))`：
    颜色是线性的、乘好亮度；`half` 越大影子越软；`edge` 小的灯在光滑的面上反出来的边是软的；`close` 大的灯照平的面有一头亮一头暗的过渡。想要屏幕上有一道反光，照屏幕的镜面方向放一块细长的。
  - 布景（`stage.set`，接口 1.2 起）：东西站在里面的一处地方，有墙有地，宿主在显卡上现画，相机转它就转，多大的画面都清楚。写它就不用写 `backdrop`、`scenery` 了。
    写法和底纹一样：`.set(shader("cove-lights").colors(&[0xEEEDEFFF, 0xE0C4B5FF, 0xBCC6DEFF]).param("size", 90.0))`。
    - 种类：`cove` 圆棚，墙和地一整片连着；`cove-layers` 墙上一层层叠起来的纸；`cove-lights` 墙上一左一右两盏色光；`podium` 棚里一个圆台，东西站在台面上；
      `desk`、`desk-wood`、`desk-stone`、`desk-concrete` 一张桌子（素面、木头、石面、微水泥），后面是虚掉的墙；`desk-sand` 是流沙，东西站在沙里，`phase` 从 0 走到 1 沙往前淌一圈，首尾接得上。认不得的画成 `cove`。
    - 颜色：棚是「墙和地、左边的色光、右边的色光」；桌子是「桌面、墙」，再给两个就在墙上打两盏色光。
    - 东西和布景是一起算的：主光从 `floor.light` 来，地面（台面、桌面）就是 `floor.height`；没写 `floor` 时主光在左前上方，地面多高写参数 `ground`。
      画面的曝光照样管它。墙和地的颜色、亮度宿主会照到东西身上（`rig` 的 `ground`、`horizon` 不用配，写了也不看），
      影子照布景里主光、四周的光各有多亮来画（`floor` 的两个影子轻重也不看，只看整体的 `opacity`，写 1 就是真的那么深）。
      想让东西站得住：地面紧贴着东西的最低点（低 1 毫米左右，边上才有一道缝里的暗），主光放在侧后方，影子往镜头这边落；桌面配一点 `reflection`。
    - 都认的参数：`size` 场景多大（长度单位，东西有多高写它的一半左右；下面没写单位的长度都是它的几倍；没写时照对焦那里的画面高算，镜头会推拉的一定要写）、
      `far` 墙离正中多远、`soft` 身后的墙另外多糊多少（东西旁边的地照 `lens.blur` 糊，和东西一样虚实）、`key` 主光多亮、`fill` 四周的光多亮、
      `pool` 主光只罩着东西旁边一块、到几倍场景那么远就暗下去（0 是整片都照着，暗的画面用它）、`lamp` 照着后墙的那盏灯多亮、`lamp-side` 它往右偏多少、`lamp-wide` 照多宽、`phase` 慢慢动的一圈里走到哪（0–1，首尾接得上：灯左右荡、叠层慢慢变）。
    - 棚的：`corner` 墙和地之间那段弧多大（0.04 差不多是直角）、`relief` 叠层刻多深（0–2）；圆台的 `podium` 半径、`rise` 多高。
    - 桌子的：`width` 半宽、`back` 正中到后边、`front` 到前边、`turn` 转了多少（弧度）、`grain` 纹路多重（0–2）、`gloss` 清漆多亮、`unit` 1 毫米是几个长度单位（木纹照真的粗细画）；
      木头还有 `board` 一条板多宽（毫米）、`rings` 纹路多密（1 是真木头那么密）、`peaks` 几成的板是山纹（0–1）。
    - 屏幕也照亮布景的地：`rig` 的 `screens` 大于 0 时，屏幕上的图洒在旁边的地上，东西挡着的地方是暗的，图换了、屏幕转了光跟着变。
      四下很暗、屏幕当主灯的画面，`screens` 写到 10 上下，`lamp` 写 0，墙的颜色写黑。
    - 这些种类也能当底纹画（`Layer::shader`）：画成一张空的小图，放进 `swatches` 给用户挑。
    - 只要后面铺一片颜色的，用渐变：`.set(gradient_shader(&渐变, 0.0))`。它没有墙和地，铺满画面、不跟着相机转，`rig` 和影子的轻重照你自己写的，四周的墙里掺一点它的颜色。
  - 质感（`surface.feel`，接口 1.2 起）：颗粒、釉、绒光，宿主现算，不用贴图。`Feel::grain(大小, 起伏)` 是喷砂的铝、磨砂玻璃这类，大小照网格自己的长度量；
    `.coat(多实, 粗糙度)` 在上面盖一层透明的（亮面玻璃、釉），`.soft(多少)` 斜着看泛一层柔的亮（硅胶、织物）。颗粒小得看不清时并进粗糙度里，转动、推远都不闪。
  - 屏幕往一头糊下去、暗下去（`surface.haze`，接口 1.2 起）：`Haze::new(开头, 那一头, 糊多少, 暗多少)`，两头是屏幕上的点（贴图坐标，左上 (0, 0)、右下 (1, 1)），
    开头那边不变，越往那一头越重（糊匀着加，暗先慢后快）；糊按这一段长的几成写（0.1 就很糊了），暗 1 是全黑。只糊屏幕上的图，玻璃上的反光还是清楚的。折叠屏开合时用，配着「刚才的值」只在动的时候给。
  - 画面倾斜：`Camera::perspective(..).roll(弧度)`（接口 1.2 起），正的是相机顺时针歪。
  - 景深 `lens`：`focus` 是顺着相机看的方向量的距离，`blur` 是无穷远处糊成的圆的直径占画面高的比例。地面 `floor` 不画地面本身，只画落在上面的软影子，
    写了 `reflection`（接口 1.2 起，`Floor::new(..).reflection(多实, 多糊)`）再加上倒影。
  - 在预览上直接调：`Orbit` 拖着转（读到「左右,上下」两个弧度）、`Focus` 点一下对焦（读到点中的地方的距离）、`Zoom` 滚轮推近拉远（读到倍数，1 是你排好的远近）。
    这三个参数照常用 `arg` 读，自己换算成相机：宿主只管写回用户调的值。`Orbit` 的两个角度各给范围：往右拖左右的变小、往下拖上下的变大（东西跟着手转），
    转到范围的头就停，往回拖马上跟着动。范围给你真正用得上的（比如不从背面、不从地面底下看），别靠自己夹住，不然拖过头再往回要先空拖一段。
    `Orbit` 的范围和 `Zoom` 是接口 0.14 起才有的：0.13 的 `Orbit` 只给默认值，宿主让左右转一整圈、上下到头顶脚底为止，没有滚轮推近。
  - 机位球（接口 0.18 起）：`Orbit` 的两个角度是相机看的方向，左右是绕竖轴（y）转的方位角（从 +z 那边往 +x 那边转是变大），上下是仰角（相机往上抬是变大），
    相机算成 `target + (sin 左右·cos 上下, sin 上下, cos 左右·cos 上下) × 距离` 就对得上。宿主照这个在右边那一栏 `Orbit` 的位置画一个球：
    设备（宿主照你的舞台画一个简单的轮廓）在球心，相机是球面上一个点，拖它在球面上走同时改左右、上下（夹进范围）；有 `Focus` 的，看的方向上一道蓝线是对焦的地方，拖它改对焦距离；
    有 `Zoom` 的，在球上滚轮推近。0.13 到 0.17 的插件没说过角度是这个意思，不画。
    左右的范围是一整圈（`max - min` 不小于 2π，接口 0.20 起写明）时，在预览上拖过头接着转（从 `max` 绕回 `min`），在球上拖过球边转到背面。
  - 挪镜头（`Pan`，接口 0.20 起）：两个数，左右、上下，各给范围和默认值，单位是没推近时（`Zoom` 是 1）画面的高，往右、往下变大（画面里的东西跟着手走）。
    用户在预览上用触控板两指推、按住右键（或者 Shift）拖改它，没推近时拖过画面的高是 1，推近了宿主照 `Zoom` 换算（推近 2 倍时是 0.5），所以推近拉远时看的地方不跑。
    有它时推近拉远换成两指捏合、按住 Command（Ctrl）两指推和鼠标滚轮。
    照它把相机和看的那一点一起顺着画面平移，离得一样远：看的那一点那么远的地方，没推近时画面的高是 `2 × 距离 × tan(没推近的视角 / 2)`，乘上这两个数就是要挪多少。
    用 `arg_pair` 读；常用镜头里写上 `("pan", "0,0")`，点镜头时挪回正中。
  - 拖着东西改参数（`stage.handles`，接口 1.2 起，最多 8 个）：浮在东西旁边的一小根白条，指着画面时才出来，拖着它改一个 `number`、`dial` 参数，旁边写着现在的数，双击回到默认。
    `.handle("lid", 现在的角度, (1.0, 0.0, 0.0), 路)`：`路` 是参数从小到大把手各在哪（参数的数、x、y、z，2–256 处），比如屏幕上沿从合上到打开走过的弧，隔几度算一处；`along` 是白条朝哪边长，写那条边的方向。
    宿主照这条路在画面上的样子把手的位置换算成参数，东西跟着手走。被东西挡着的地方也画得出来，离东西的边留一点空，别压在屏幕上。只在预览上有，导出没有。
  - 一张图的哪一块（`Area`，接口 0.20 起）：截图放进屏幕时屏幕显示截图的哪一块这类。用 `area(slot, 框的宽高比, (左, 上, 右, 下))` 写，
    四个数按那张图的宽、高算（0 是左边、顶上，1 是右边、底下），可以超出 0–1（超出的那块是空的，比如整张放进比例不一样的屏幕时四周）。
    宿主在右边那一栏画那张图的小图，框里亮着、框外压暗：拖框挪、拉四个角照宽高比缩放，按在框外框挪过去。框最小是图的十分之一，最大到整张图正好放进框里。
    `compose` 里用 `arg_area` 读，再照现在的宽高比收拾一下（换了设备、屏幕比例变了时，宿主交回的可能还是上一个比例的框）。
    框要随便拉多宽多高（圈出截图上的一块，接口 1.2 起）用 `free_area(slot, (左, 上, 右, 下))`：宽高各拉各的，框不出图的边，点一下截图上的一张卡片、一个按钮就框住它。
    有机位（`Orbit`）时，和它在同一组里的第一个 `Area` 跟机位排在一行，别的各占一行。
    框的宽高比、默认的框变了（比如换设备时 `refresh` 给了新的），宿主把框换回新的默认值。
  - 常用镜头（`Shots`，接口 0.15 起）：右边那一栏排成一排简笔图标，悬浮提示是名字，点一下宿主把那个镜头写的几个参数一起换过去，之后照样能拖、能推近、能点着对焦。
    用 `shot(名字, 图标, &[(参数 id, 值)])` 写，最多 8 个镜头，每个最多换 8 个参数。`Orbit`、`Zoom` 和参数里没有的数（逗号隔开的几个数，没换过的当成 0）
    宿主 0.3 秒先快后慢变过去，别的马上换。参数 id 可以是参数里没有的（比如相机对着哪一点），右边那一栏不显示，`arg` 读到最后换上的值。
    图标是 SVG 路径的 `d`，画在 24×24 的格子里，只认路径命令和数字；宿主照界面的字色描 1.5 宽的圆头线、不填色，所以画轮廓，别画实心的。
    `Shots` 自己读到的是选中的第几个（从 0 数）：刚打开时是第一个，所以第一个镜头写成刚打开时的样子；用户在预览上拖过、推过就变成空的。挑几个差得开、一眼看得出不一样的：整个、推近拍一截、侧面、从上往下这类，
    每个镜头把几个相机参数都写上（不然从别的镜头换过来时留着上一个的值）。
- 会动的画面：`studio_setup` 给了时间轴（`timeline(时长毫秒, 一秒几帧)`）的，宿主在预览上一圈圈放（底下有放、停的按钮，停着时画停下的那一刻），
  导出多一种 MP4，存成图时存预览上的那一刻。每一帧调一次 `compose`，`frame.time_ms` 是第几毫秒（0 到时长，放到头接着从 0 放，所以首尾要接得上）。
  打开、关掉动画的参数写 `.refresh()`，在 `studio_setup` 里照它给不给时间轴。时间轴是接口 0.13 就有的，宿主真的放、导出视频是从支持接口 0.21 的 SOOTY 起。
- 视频（接口 0.22 起）：命令的 `kinds` 写上 `"video"`，交来的视频是一个 `Piece`，`duration_ms` 是时长、`fps` 是平均每秒几帧、`sound` 是有没有声音（`piece.is_video()` 判断是不是视频）。
  - 照时间线放：和图片一样用 `Layer::piece`，视频的第几毫秒就是时间线的第几毫秒，比视频长的地方停在最后一帧，没有时间轴时是第一帧。
    时间轴照视频给（`timeline(视频的时长, 视频的帧率取整)`，时长最多 10 分钟、帧率最多 120），首尾就是视频的首尾。
  - 自己挑哪一刻：`Layer::clip(slot, 毫秒, 宽, 高)`，截一段、循环、慢放、停在一帧这类。宿主顺着往后要的连着解，往回跳、跳得远的要从前面的关键帧解过来，
    预览时可能先给附近的一帧、解到了再换，导出时每一帧都是准的。图片当成 `Layer::piece`。背景画面（`scenery`）里不能用。
  - 声音：`setup(..).timeline(..).sound(slot, 从第几毫秒)` 让导出的 MP4 带上那张素材的声音，时间线的第 t 毫秒放它的第「从第几毫秒 + t」毫秒，一样快；
    没有声音的素材、用户在预览上关了声音的不带。预览时宿主照同一个设置放声音。
  - 用户在进度条上能拖着看哪一刻，存成图时存的就是那一刻；能截一段（拖进度条两头）只导出那段，你照常按整条时间线画，不用管。
- 机位点（接口 0.22 起）：有时间轴时，参数写 `.keyframes()` 的能动起来。用户在进度条上记几个时刻（机位点），每个点记下所有写了 `keyframes` 的参数在那一刻的值
  （常用镜头换过的、参数里没有的 id 也一起记）；播放、导出时宿主照时刻在前后两个点之间插出中间的值（先慢、再快、再慢），`compose` 里 `arg` 读到的就是这一刻的值，
  第一个点之前、最后一个点之后停在那个点上；一个点都没有时照常读用户调的值。所以写一次 `compose` 就好，不用自己算动画。
  - 能插的是数：`Number`、`Orbit`、`Focus`、`Zoom`、`Pan` 和逗号分开的几个数；`Orbit` 左右的范围是一整圈时绕近的那边。清单的 `api` 写 `"1.2"` 以上时 `Color` 也插，
    中间的颜色照人眼看着均匀的走。别的种类写了也不插，读到前面那个点记下的值。
  - 清单的 `api` 写 `"1.3"` 以上时，选项、开关、渐变、小图格子（`Segment`、`Styles`、`Tiles`、`Swatches`、`Toggle`、`Gradient`）写了 `keyframes` 的叠化过去：走到下一个点的那一截，
    宿主调两次 `compose`，一次读到前一个点的值、一次读到后一个点的，别的参数（镜头）一样，再把两幅叠在一起。给换背景、换布光这种换了镜头不变的用；换设备这种换了镜头也要跟着换的别写。
    同时写了 `refresh` 的，几个点上不一样时宿主拿每个点上的值各调一次 `studio_setup`，用户没调过的参数在哪个点上就用那一套的默认值。
  - 有两个以上的点时，用户停在哪个点上改写了 `keyframes` 的参数，就只改那个点；想整条都一样的，宿主在右边那一栏给了一个一点就切的按钮。
  - 给相机用的参数（`Orbit`、`Zoom`、`Pan`、`Focus`，相机对着哪一点这类不显示的 id）都写上，用户摆一个角度记一个点，镜头就照着走。
  - `studio_setup` 里读到的是用户调的值，不是插出来的。
  - 整条时间线多长看 `frame.total_ms`（接口 1.2 起）：用户能把它拉长，不一定和 `studio_setup` 里给的一样。从头走到尾的东西（进度条、慢慢亮起来的光）照它算。
  - 现成的运镜：`setup(..).moves(vec![camera_move(名字, 图标, vec![move_key(0.0, &[..]), move_key(1.0, &[..])])])`，宿主在右边那一栏排成一排简笔图标，
    点一下把进度条上的机位点换成它的（用户之后照样能改、能撤销）。最多 8 个，每个 2 到 16 个点，`at` 是占要导出的那一段的几成（0–1，一个比一个大；用户没截过就是整条时间线），
    每个点最多换 8 个参数，写法和常用镜头的 `values` 一样；没写到的写了 `keyframes` 的参数用用户调的值，没写 `keyframes` 的参数不能换（宿主去掉）。
    `.relative()` 的运镜里的数加在用户点下去那一刻调的值上（几个数逐个加），从用户摆好的角度起动，比如「绕半圈」写左右 0 到 π。
    `.follow()` 的（接口 1.2 起）跟着录屏里的动作走：写两个点，看全的样子和推近的样子，值里的 `{x}` `{y}` 换成动作在素材画面上的位置（0–1），用户点了宿主看一遍录屏自己排。主素材是视频时才显示。
    图标和常用镜头的一样。缓缓推近、绕半圈、慢慢升起、横着摇过这类挑几个差得开的。
  - 现成的片子（接口 1.2 起）：`setup(..).films(vec![ready_film(名字, vec![scene(毫秒, 机位点).glide(800), scene(..)])])`，几镜接起来的一整段，比如转过来、推近、停在正面。
    用户点一下整条换成它的，画的还是用户自己的素材：有几张不一样的照先后分给各镜，录屏一镜镜接着往下放；光、背景这些不动。最多 6 段，每段 1 到 12 镜，
    每镜 300 毫秒到 60 秒。机位点和运镜的一样，只写 1 个点是停着不动，几个点上都一样的值不打关键帧。接下一镜不写是直接切，
    `.dissolve(毫秒)` 叠化，`.through_black(毫秒)` 从黑里过，`.glide(毫秒)` 镜头连着走过去，最长 3 秒。
  - 右边那一栏分页（接口 1.2 起）：参数多到一屏放不下时，`setup(..).page(组名, 图标)` 一页一句，写的是参数的 `group`，
    顶上排成一排小图标，点哪个只看哪一块，不用往下滚。2 到 8 页，图标的写法和常用镜头的一样。没写进哪一页的参数跟在第一页后面。
  - 小图从哪看（接口 1.2 起）：`styles` 的小图照眼前的机位画，机型、灯这类和机位无关的看不清差别，
    写 `setup(..).thumbs(参数 id, 一行几张, 宽 / 高, &[(参数 id, 值), ..])`：画小图时先换上这几个值，比如机型从背面看、灯照着正面看。一行 2 到 5 张。
    值写空的是「选了这一格它会回到默认」，换一套灯、灯的方向跟着换的那种。
  - 开关的图标（接口 1.2 起）：分了页的，`setup(..).icon(参数 id, 图标)` 在那一行左边画一个简笔图标。
- `studio_image(key, max_size)`：画面里用到的、插件自己画的图（纸纹、颗粒这类，`Layer::image`、`Fill::Pattern`；现成的底纹宿主画，不走这里），键自己起，宿主按键缓存；预览时要得小、导出时要得大，照 `max_size` 画。
- `studio_mesh(key)`：三维场景里的网格（`node.mesh`），按键缓存。
- 从 SOOTY 外面拖进来的文件也是一个 `Piece`：`asset.id` 只在这个窗口里有效，名字是文件名，标签、评分这些是空的，`read_image` 照样能读。
- 运行时间：每次调用 15 秒。不能和 `export`、`tray`、`review`、`replace` 一起写，也不写 `[[commands.params]]`（参数由 `studio_setup` 给）。

### 后台分析（接口 0.3）

一个个慢慢算的活（BPM、清晰度这类）交给后台分析：

```toml
[analyzer]
extensions = ["jpg", "jpeg", "webp"]   # 可省略，默认所有素材
version = 1                             # 可省略，默认 1
```

```rust
impl Plugin for Sharpness {
    fn analyze(asset: Asset) -> Analysis {
        match measure(&asset) {
            Ok(score) => Analysis::Done(patch(&asset.id).field("sharpness", score)),
            Err(e) => Analysis::Skip(e),
        }
    }
}
```

- 三种结果：`Done(补丁)` 分析完了（没什么要写的给空补丁 `patch(&asset.id)`）；`Skip(原因)` 这个文件分析不了；`Retry(原因)` 暂时失败（没网、服务忙），下次启动再试。崩溃、超时算 `Skip`。
- 补丁只能改交给你的这个素材，不进「最近修改」，不能撤销。
- 分析过的宿主记着，不会重复分析。原文件变了会重新分析；改了算法就把 `version` 加一，所有素材重新分析一遍。
- 要联网的插件，用户允许联网之前不分析。

### 详情面板（接口 0.3）

```toml
[[panels]]
id = "scores"
title = "九宫格清晰度"
extensions = ["jpg", "jpeg"]        # 可省略，默认所有素材
```

```rust
fn render_panel(panel: &str, asset: Asset) -> Result<PanelContent, String> {
    match panel {
        "scores" => Ok(PanelContent::Bars(chart("").labels(["左上", "上", "右上" /* … */]).series("清晰度", scores))),
        _ => Err(unknown_panel(panel)),
    }
}
```

| 内容 | 怎么写 | 上限 |
| --- | --- | --- |
| 不显示 | `PanelContent::None` | |
| 键值表 | `PanelContent::table([("采样率", "48 kHz"), ("声道", "立体声")])` | 200 行 |
| 图片 | `PanelContent::Image(PNG、JPEG、GIF 或 WebP 文件的内容)` | 16 MB |
| 柱状图 | `PanelContent::Bars(chart("单位").labels(柱子的名字).series("名字", 数值))` | 8 组，每组 4096 个数 |
| 折线图 | `PanelContent::Lines(chart("dB").labels(["0:00", "1:30", "3:00"]).series("响度", 数值))`，`labels` 是横轴的刻度 | 同上 |

- 返回 `Err` 时面板里显示这个错误。
- 慢的计算放进后台分析，结果存进 `extra`，面板直接读出来画。宿主会缓存面板的内容，素材没改过不再调用。
- 颜色交给宿主配，颜色本身有意义时用 `colored(名字, 数值, 0xRRGGBB)`。标签、单位、图例按界面语言写（`tr(…)`）。

### 预览（接口 0.5 起）

插件只说文件是什么样，界面都由宿主来画。素材的缩略图也从预览出，不用另写 `[thumbnail]`。

```toml
[preview]
extensions = ["pdf"]
```

`open_preview` 返回下面一种，宿主再用对应的函数一块块要内容：

| 返回 | 是什么 | 还要实现 | 接口版本 |
| --- | --- | --- | --- |
| `Preview::Pages` | 分页的文档 | `render_page`（目录、找字选字、放大清楚再加 `read_document`、`read_page`、`render_page_area`、`read_page_image`，1.1） | 0.5 |
| `Preview::LongPage` | 一张很长的图切成的一段段 | `render_segment` | 0.9 |
| `Preview::Animation` | 动画 | `render_frame`（换颜色再加 `render_frame_with`，0.11） | 0.6 |
| `Preview::Sheets` | 表格 | `read_cells`（图表和图片再加 `render_sheet_object`，大表再加 `read_columns`，1.1） | 0.6 |
| `Preview::Model` | 3D 模型 | `read_meshes`、`read_texture`（第二套贴图坐标、骨头、变形再加 `read_mesh_extras`，动画再加 `read_clip`，1.1） | 0.6 |
| `Preview::Image` | 宿主不会解的图片，或者矢量图 | `render_image`（一个文件里好几张的是 `render_picture`，带颜色配置的再加 `picture_icc`，1.1） | 0.6 |
| `Preview::Font` | 字体 | `render_text`（能直接在上面打字、拽着变粗细再加 `shape_text`、`glyph_outlines`、`list_glyphs`，1.1；装到电脑上再加 `font_file`，0.28） | 0.6 |
| `Preview::Book` | 书 | `read_chapter`、`read_book_image` | 0.29 |
| `Preview::Password` | 要密码才打得开 | | 1.1 |
| `Preview::Pass` | 这个文件不归你管：宿主问下一个插件，都不管就照常处理 | | 0.5 |

几种都一样的：

- 每次调用最多 15 秒。拿到的 `File` 只在这次调用里能用。返回错误时缩略图记成失败，预览里显示这个错误。
- 文字文件用 `file.text(0)` 读（接口 1.1 起）：是 UTF-8、GB18030、Big5 还是 Shift JIS 由 SOOTY 认，用户换过编码的照他换的，交来的都是 UTF-8，没有 BOM，换行都是 `\n`。只要开头一段的写字节数，比如 `file.text(4096)`；整份最多 64 MB。用 `open_asset`、`open_related` 打开的一样能用。
- 宿主会对同一个文件连着调用很多次。解析好的文件放在 `thread_local!` 里，用 SDK 的 `fingerprint(file)` 认出是不是同一个文件。这只是缓存，宿主可能换一个实例来调，拿不到就重新解析。
- 页数、正文这些要能搜的信息不在预览里给，用后台分析写成字段。

#### 打开了算哪种格式

同一种扩展名可能装着不同的东西：`.json` 可能是 Lottie 动画，也可能只是配置。插件认得出来的，在 `[preview]` 里用 `formats` 说打开了算哪种：

```toml
[preview]
extensions = ["json", "lottie"]
formats = { json = "lottie" }
```

`open_preview` 打开了（没返回 `Preview::Pass`）的 `.json` 就算 `.lottie` 那一种：筛选的格式里和 `.lottie` 是一行，格子上写 LOTTIE，搜「格式:lottie」能搜到，类别也照 `.lottie` 算。交还的照旧是 JSON。

- 左边是要认的扩展名，右边是算成哪种，两边都要写在 `extensions` 里、不能一样。
- 只是清单里的键，和接口版本无关；旧版 SOOTY 不认识，照常加载、照扩展名算。

#### 分页的文档

```rust
impl Plugin for MyPdf {
    fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
        let doc = open(file)?;
        Ok(Preview::Pages(doc.pages().map(|p| page(p.width, p.height)).collect()))
    }

    // 画第 index 页（从 0 开始），长边不超过 max_size
    fn render_page(file: &File, _ext: &str, index: u32, max_size: u32) -> Result<Image, String> {
        let (w, h, rgba) = open(file)?.render(index, max_size)?;
        Ok(Image::rgba(w, h, rgba))
    }
}
```

- 每页的大小（`page(宽, 高)`）单位随你，预览里 100% 时一个单位显示成一个逻辑像素。至少 1 页，最多 10 万页。
- `render_page` 画出来的长边最好正好是 `max_size`。底色自己画（PDF 是白纸）。

##### 目录、找字选字、放大（接口 1.1）

只写 `render_page` 的文档是一页页的图。再写下面几个（各写各的，不写的那样功能没有），用户就能看目录、找字、选字复制、点链接、把里面的图存成素材，放得很大也清楚：

```rust
// 目录、页码，打开以后宿主在后台要一次
fn read_document(file: &File, _ext: &str) -> Result<Document, String> {
    let doc = open(file)?;
    let toc = doc.outline().map(|o| PageTocEntry { title: o.title, depth: o.depth, place: PagePlace { page: o.page, y: o.y } }).collect();
    Ok(Document { toc, labels: doc.page_labels(), rtl: false })
}

// 第 index 页上的字、链接、图，用到的字体和颜色
fn read_page(file: &File, _ext: &str, index: u32) -> Result<PageContent, String> {
    let mut content = page_content();
    for run in open(file)?.page(index)?.text_runs() {
        // 每个字沿着基线从哪到哪，离这一段的起点多远
        content.push(&run.text, run.glyphs.iter().map(|g| [g.x, g.x + g.advance]), page_run(run.x, run.baseline, run.font_size));
    }
    Ok(content)
}

// 只画第 index 页的 area 那一块，这一块的长边画成 max_size 个像素
fn render_page_area(file: &File, _ext: &str, index: u32, area: PageArea, max_size: u32) -> Result<Image, String> {
    let scale = max_size as f32 / area.width.max(area.height);
    let (w, h, rgba) = open(file)?.render_part(index, area.x, area.y, area.width, area.height, scale)?;
    Ok(Image::rgba(w, h, rgba))
}
```

- 位置、大小都用页的单位（和 `page(宽, 高)` 一样），原点在页的左上角。
- 字照画的先后一段段给就行：不用补空格、换行，不用管分栏，也不用把行尾断开的词接好，宿主照每个字的位置连成一行行、一段段。文档自己知道哪里换段、哪里是表格的一格的（Word、幻灯片），
  写在 `PageRun` 的 `after` 里，更准。扫描件认过字的那一层照样给，`hidden` 写 true。
- 找字时宿主把整份文档一页页连着要 `read_page`，所以要快，别为了取字把整页画一遍。
- 用到的颜色一种一项（`PageColor`）：`share` 是大约占页面的多少。专色把它的名字（PANTONE 289 C 这种）写在 `name` 里，`color` 写照十成印出来的样子，别的颜色 `name` 留空。
- 图的 `id` 自己起，宿主原样交回 `read_page_image`；同一张图用了几次的写一样的。文件里存着的是 JPEG、PNG、WebP 就原样给，别的解成像素给。
  `max_size` 是 0 的是用户要把它存成素材：文件里存着什么就原样给什么（GIF、TIFF、HEIC、AVIF、SVG、PDF 也行），没有现成的才给原图那么大的像素。
- 放大以后宿主一块块要看得见的地方，几块拼起来不能有缝：同样的倍数下，同一处画出来要一样。不写 `render_page_area` 的整页地要，放得很大会糊。

#### 长页（接口 0.9）

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let Some(p) = open(file)? else { return Ok(Preview::Pass) };
    Ok(Preview::LongPage(p.strips.iter().map(|s| page(p.width, s.height)).collect()))
}

// 第 segment 段（从 0 开始）
fn render_segment(file: &File, _ext: &str, segment: u32, _max_size: u32) -> Result<TextureData, String> {
    let p = open(file)?.ok_or("不是这种文件")?;
    Ok(TextureData::Encoded(p.jpeg(segment)?))
}
```

- 各段从上到下首尾相接，要一样宽。至少 1 段，最多 10 万段。
- `render_segment` 两种给法：`TextureData::Encoded` 是 JPEG、PNG、WebP 文件的内容（最多 64 MB），宿主来解、来缩；`TextureData::Rgba` 是自己解好的像素，长边不超过 `max_size`。

#### 动画（接口 0.6）

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let a = open(file)?;
    if a.frames.len() < 2 {
        return Ok(Preview::Pass);   // 不会动的交还给 SOOTY，当图片显示
    }
    Ok(Preview::Animation(animation(a.width, a.height, a.delays()).loops(a.loops)))
}

// 第 frame 帧（从 0 开始）叠好以后的整张画面
fn render_frame(file: &File, _ext: &str, frame: u32, max_size: u32) -> Result<Image, String> {
    let (w, h, rgba) = open(file)?.compose(frame, max_size)?;
    Ok(Image::rgba(w, h, rgba))
}
```

- `animation(宽, 高, 每帧毫秒)`：边长 1–16384，1 到 10 万帧。`.loops(n)` 一共播几遍（默认 0，一直循环），`.poster(i)` 缩略图用哪一帧（默认第 1 帧）。
- 每帧毫秒照文件里的给，浏览器的那些习惯（不到 10 毫秒的按 100 毫秒算这类）插件自己照着做。
- `render_frame` 给叠好的整张画面，不是这一帧自己那一小块。比 `max_size` 大就缩小到长边正好是它。宿主多半按顺序一帧帧地要，越快越好。

#### 矢量动画、换颜色（接口 0.11）

Lottie 这种用形状画的动画，再告诉宿主三件事：

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let a = open(file)?;
    Ok(Preview::Animation(
        animation(a.width, a.height, a.delays())
            .scalable()            // 放多大都清楚
            .independent()         // 哪一帧都能直接画
            .colors(a.colors()),   // 能换的颜色，0xRRGGBB
    ))
}

// 用户换过颜色时宿主调它；options.colors 里每一对是（old 原来的颜色，new 换成的颜色）
fn render_frame_with(file: &File, _ext: &str, frame: u32, max_size: u32, options: FrameOptions) -> Result<Image, String> {
    let (w, h, rgba) = open(file)?.recolor(&options.colors).compose(frame, max_size)?;
    Ok(Image::rgba(w, h, rgba))
}
```

- `.scalable()`：宽、高只是比例和 100% 时的大小。宿主按屏幕上显示的大小要图，`max_size` 可以比宽、高大，这时放大到长边正好是 `max_size`，不要先画小再放大。缩略图也按缩略图的大小画。
- `.independent()`：画哪一帧都不用先画前面的帧（GIF 这种一帧叠一帧的不算）。宿主会跳着要、几帧同时要（交给几个实例）。
- `.colors(…)`：画面里用到的颜色，按在画面里占得多少排（占得多的在前，宿主可能只列出前面几种），最多 64 种，宿主去掉重复的、只看低 24 位。列了颜色，用户才能换。
- `render_frame_with`：只在用户换过颜色时调。同一种颜色在填充、描边、渐变里的都要换，透明度不变。`options` 以后可能加别的调整，没认得的照原样画。默认实现：没有要换的照 `render_frame` 画，有就报错。

#### 表格（接口 0.6）

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let book = open(file)?;
    Ok(Preview::Sheets(book.sheets().map(|s| sheet(&s.name, s.rows, s.columns).widths(s.widths()).freeze(1, 0)).collect()))
}

// 第 sheet 个工作表里 range 那一块，一行一个列表
fn read_cells(file: &File, _ext: &str, sheet: u32, range: CellRange) -> Result<Vec<Vec<Cell>>, String> {
    let book = open(file)?;
    Ok(book.rows(sheet, range).map(|row| row.map(|v| match v {
        Value::Text(s) => Cell::text(s),
        Value::Number(n, fmt) => Cell::number(fmt.format(n)).formula(v.formula()),
        Value::Empty => Cell::empty(),
    }).collect()).collect())
}
```

- 最多 1000 个工作表，每个最多 1048576 行、16384 列。行数、列数到最后一个有内容的格子。隐藏的工作表不用给。
- 列宽的单位是字符（和 Excel 里看到的一样，默认 8.43）。合并的格子最多 10000 块。
- 单元格的 `text` 是显示的样子，数字、日期照文件里的格式写好（「12.5%」「2024年5月1日」）。`kind` 决定对齐方式和放不下时怎么办，`formula` 是公式，`style()` 是粗体、颜色、底色、对齐这些。
- 宿主一次最多要 4096 格。返回的每一行从 `range.column` 那一列开始，行尾的空格子可以不给。
- 接口 1.1 起能写得更像原来的样子：`Sheet` 的 `row_heights`、`hidden_rows`、`hidden_columns`、`no_grid`，`CellStyle` 的 `wrap`、`vertical_align`、`indent`、`font_size`、`borders`（带斜线）、
  `rotation`（字转多少度）、`shrink`（写不下就缩小），`Cell` 的 `bar`、`icon`（条件格式的数据条、图标）、`link`、`note`（批注）、`runs`（一格里几个字标红这类）。
  条件格式改的字色、底色写进 `style`。
- `Cell` 的 `number`（接口 1.1 起）是没按格式写之前的数，用户选中几格时宿主拿它算合计、平均。
- 图表、图片（接口 1.1 起）列在 `Sheet` 的 `objects` 里，用 `sheet_object(种类, 行, 列, 宽, 高)` 建：左上角在哪一格、多大，`link` 是点了去哪（和 `Cell` 的一样写）。
  宿主用 `render_sheet_object(file, ext, 第几个工作表, 第几个, max_size)` 要图，没画到的地方透明。
- 能排序、筛选的几块（接口 1.1 起）用 `.table(cells(行, 列, 几行, 几列))` 告诉宿主：第一行是表头，下面都是数据，合计、备注这些别算进来。
  一块都不写的，宿主照冻结的行猜：冻结的最后一行是表头，下面都是数据。
- 整张表里找字、排序、筛选、算合计时，宿主用 `read_columns`（接口 1.1 起）成列地读，一次最多 100 万格。不写的照 `read_cells` 一块块拼，格子多的表自己写一个快得多：
  每列一个 `column_data()`，一格格 `push(显示的字, 数)`；日期、逻辑值、错误用 `push_cell(显示的字, 数, 类型)`。后面全是空的几行、几列能不给，
  中间隔着的空格子用 `pad(第几格)` 一次补上。
- 文件太大只读了前面一截的（接口 1.1 起），`rows` 写读了的，`truncated` 写 `true`：宿主会告诉用户只看得到前多少行。

#### 3D 模型（接口 0.6）

```toml
[preview]
extensions = ["gltf", "glb"]
related = ["bin", "png", "jpg", "jpeg"]   # 用 open_related 打开的旁边的文件
```

```rust
impl Plugin for MyModel {
    fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
        let m = parse(file)?;
        let meshes = m.meshes.iter().map(|x| mesh_info(&x.name, Topology::Triangles, x.vertices, x.indices).material(x.material)).collect();
        let mut model = model(meshes).unit(1.0);
        for mat in &m.materials {
            model = model.material(material(&mat.name).color(mat.r, mat.g, mat.b, 1.0).metallic_roughness(mat.metal, mat.rough));
        }
        for node in &m.nodes {
            model = model.instance(node.mesh, node.world_matrix);
        }
        Ok(Preview::Model(model))
    }

    // 从第 first 个网格起的 count 个网格
    fn read_meshes(file: &File, _ext: &str, first: u32, count: u32) -> Result<Vec<Mesh>, String> {
        let m = parse(file)?;
        Ok(m.meshes[first as usize..][..count as usize].iter().map(|x| mesh(x.positions.clone()).normals(x.normals.clone()).indices(x.indices.clone())).collect())
    }

    fn read_texture(file: &File, _ext: &str, texture: u32, _max_size: u32) -> Result<TextureData, String> {
        let m = parse(file)?;
        Ok(TextureData::Encoded(read_all(&open_related(&m.textures[texture as usize].uri)?)?))
    }
}
```

- 坐标照 glTF：右手系，+Y 朝上，三角形逆时针的一面是正面。Z 朝上的格式插件转好再给。`unit` 是一个单位多少米，不知道就别设。
- `.up(…)` 说文件里原来哪边朝上（接口 1.1 起）：转过来的是 `UpAxis::Z`，格式里没写、照原样给的是 `UpAxis::Unknown`，不写当本来就是 Y 朝上。宿主看着像是躺着的，照它扶起来。
- 网格（`mesh_info`）是一种材质的一块，`Topology::Triangles`、`Lines` 或 `Points`；索引数是 0 就按顶点顺序连。一个模型最多 10 万个网格、50 万处摆放、1 万个材质、1 万张贴图。
- 摆放（`.instance(网格, 4×4 矩阵)`）的矩阵按列存，节点一层层的变换乘好再给。一处都不放的话每个网格原样放一份。
- 材质是 glTF 的金属度、粗糙度那一套，别的格式换算好。颜色是线性的，手上是 sRGB 的先用 `srgb_to_linear` 换。`material(名字)` 的默认值是白色、不是金属、粗糙度 0.5。
- `read_meshes` 按顺序给正好 `count` 个网格，顶点数、索引数要和 `open_preview` 说的一样。法线、贴图坐标、顶点颜色、切线都可以不给。一个网格超过 100 万个顶点或者 300 万个索引的，切成几块。整个模型最多画 2000 万个顶点、6000 万个索引。
- `read_texture`：PNG、JPEG、WebP 原样给（`TextureData::Encoded`，最多 64 MB），别的格式解成像素给（`TextureData::Rgba`，长边不超过 `max_size`）。读不出来只是这张不贴。
- `open_related("textures/wood.png")` 打开模型旁边的文件：路径相对模型文件，用 `/` 分隔，不能有 `..`，扩展名要列在 `related` 里。找不到返回错误，缺的贴图不贴就行。

##### 更多材质、几个款式（接口 1.1）

材质能再加几样，和 glTF 的扩展一一对应，没有的不写：

```rust
material("车漆").color(0.6, 0.02, 0.02, 1.0).clearcoat(clearcoat(1.0, 0.05));
material("丝绒").color(0.1, 0.02, 0.05, 1.0).sheen(sheen([0.8, 0.2, 0.4], 0.5));
material("果冻").ior(1.4).transmission(transmission(1.0)).volume(volume(0.02).attenuation(0.05, [1.0, 0.3, 0.2]));
```

- `specular` 反光多强、什么颜色，`clearcoat` 清漆，`sheen` 绒，`transmission` 透光（和半透明不一样，再透也照样反光），`volume` 有厚度的，`ior` 折射率，`dispersion` 色散，`iridescence` 虹彩，`anisotropy` 拉丝金属，`diffuse_transmission` 光从背面透过来。每样的贴图直接填结构里的字段。
- 贴图能用第二套坐标：`texture_ref(n).uv_set(1)`，网格上写 `.second_uvs()`，坐标在 `read_mesh_extras` 里给。
- 一个文件里带着几个款式（几种颜色、几种料子）的：`model(…).variant("红")` 一款加一个，网格上用 `.variant(第几款, 换成第几个材质)` 说哪款时换成什么，没说的照旧用自己的材质。预览底下多出几颗圆点让用户点着换。最多 1000 款。

##### 会动的模型（接口 1.1）

节点一层套一层，动画动的是节点的平移、旋转、缩放、变形。网格挂在节点上，也能跟着一副骨架动：

```rust
// open_preview 里：先加上一层的节点，再加下一层的
let mut m = model(meshes);
for n in &f.nodes {
    m = m.node(model_node(&n.name, n.parent).place(n.translation, n.rotation, n.scale));
}
m = m.instance_on(0, f.nodes[2].world_matrix, 2);   // 第 0 个网格挂在第 2 个节点上
m = m.skin(vec![3, 4, 5], f.inverse_bind.clone()).skinned_instance(1, 6, 0);   // 第 1 个网格跟着第 0 副骨架动
for c in &f.clips {
    m = m.clip(&c.name, c.seconds);
}

// 第 clip 段怎么动，用户放到它才来要
fn read_clip(file: &File, _ext: &str, clip: u32) -> Result<Vec<ModelTrack>, String> {
    let c = &parse(file)?.clips[clip as usize];
    Ok(c.tracks.iter().map(|t| model_track(t.node, TrackPath::Rotation, t.times.clone(), t.values.clone())).collect())
}

// 从第 first 个网格起的 count 个：骨头、变形、第二套贴图坐标
fn read_mesh_extras(file: &File, _ext: &str, first: u32, count: u32) -> Result<Vec<MeshExtras>, String> {
    let f = parse(file)?;
    Ok(f.meshes[first as usize..][..count as usize].iter().map(|x| MeshExtras { positions: x.bind_positions.clone(), joints: x.joints.clone(), weights: x.weights.clone(), ..mesh_extras() }).collect())
}
```

- `read_meshes` 给的是没放动画时摆好的样子，只画静止的就够；跟着骨头动的、带变形的，`read_mesh_extras` 里再给摆姿势之前的位置、法线、切线，个数一样。
- 网格上写 `.joints(n)`：每个顶点跟着几根骨头（最多 16 根），`.morphs(n)`：有几个变形（最多 1024 个）。用不上的都不写，宿主就不来要。
- 时刻从小到大，第 0 秒是动画的开头，文件里晚一点才开始的往前挪。两个时刻之间默认匀速过去，`.interpolation(…)` 换成不过渡或者三次样条（每个时刻给三份值：进来的切线、值、出去的切线）。
- 最多 50 万个节点、1 万副骨架、1 万段动画。有动画的打开就放第一段，底下多一条进度。名字空着的宿主按第几段起名。
- 节点的名字也是零件的名字：不会动的模型，用户能点一件拖出去存成新素材。

#### 图片（接口 0.6）

宿主自己不会解的图片格式（PSD 这类）：

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let img = open(file)?;
    Ok(Preview::Image(image_info(img.width, img.height)))
}

// area 那一块（None 是整张图）缩到长边不超过 max_size
fn render_image(file: &File, _ext: &str, area: Option<ImageArea>, max_size: u32) -> Result<Image, String> {
    let img = open(file)?;
    let a = area.unwrap_or(ImageArea { x: 0, y: 0, width: img.width, height: img.height });
    let a = a.clip(img.width, img.height).ok_or("要的那一块在图外面")?;
    let (w, h, rgba) = img.draw(a, max_size)?;
    Ok(Image::rgba(w, h, rgba))
}
```

- `image_info(宽, 高)` 是原图的像素，1–300000。
- `area` 是原图上的一块（像素，原点在左上角），可能伸出原图，用 `clip` 裁掉。只缩小不放大。RGBA 不预乘。
- 放大以后宿主只要看得见的那一块。文件很大时只读要的那一块盖住的部分，插件只有 512 MB 内存。
- 图带着 ICC 颜色配置的（接口 1.1），像素照原样给，配置从 `picture_icc` 原样交出来，换成屏幕、缩略图要的颜色由宿主来做。不写的当 sRGB：

  ```rust
  fn picture_icc(file: &File, _ext: &str, _picture: u32) -> Result<Vec<u8>, String> {
      Ok(open(file)?.icc)      // 没带的是空的
  }
  ```

  只收 RGB 和灰度的配置（灰度的三个数给一样的）。CMYK、16 位的大色域这类，自己换成 sRGB 或者 Display P3 再给，用 `image_info(宽, 高).profile("CMYK")` 写上原来那份叫什么，详情面板上给用户看的是它。
- 文件没下载完、中间坏了一段的（接口 1.1）：读得出来的照常画，没有的地方留透明，`open_preview` 返回 `image_info(宽, 高).truncated()`，宿主会在旁边说一声。

一个文件里有好几张图的（图标的各种尺寸、一层层分开存的，接口 1.1），用 `image_pictures` 按给人看的顺序列出来，宿主排成一列让用户挑：

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let list = open(file)?.sizes.iter().map(|s| picture(format!("{} × {}", s.width, s.height), s.width, s.height)).collect();
    Ok(Preview::Image(image_pictures(list, 0)))      // 先看第 0 张，缩略图也是它
}

// 和 render_image 一样，多一个第几张（从 0 开始）
fn render_picture(file: &File, _ext: &str, picture: u32, area: Option<ImageArea>, max_size: u32) -> Result<Image, String> {
    open(file)?.sizes.get(picture as usize).ok_or("没有这一张")?.draw(area, max_size)
}
```

- 最多 4096 张。给了好几张的宿主只调 `render_picture`，不调 `render_image`；`picture_icc` 每张各问一次。

#### 矢量图（接口 0.9）

照上面「图片」写，再在 `[preview]` 里用 `scalable` 列出哪些格式是矢量图：

```toml
[preview]
extensions = ["svg", "svgz"]
scalable = ["svg", "svgz"]
```

- `open_preview` 返回图自己写的尺寸（四舍五入到整数）。
- `render_image` 要把那一块放大（或缩小）到长边正好 `max_size`，宿主按显示的大小来要，放多大都不糊。
- 画不好的文件返回 `Preview::Pass`。

#### 字体（接口 0.6）

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let f = parse(file)?;
    let face = font_face(&f.family, &f.style)
        .weight(f.weight, f.italic)
        .glyphs(f.num_glyphs)
        .coverage(f.char_ranges())                       // [(0x20, 0x7e), (0x4e00, 0x9fff)…]
        .axis(font_axis("wght", "Weight", 100.0, 400.0, 900.0))
        .instance("Bold", vec![700.0])
        .feature("ss01", "Single-storey a")
        .sample("The quick brown fox jumps over the lazy dog")
        .specimen("Aa");
    Ok(Preview::Font(vec![face]))   // .ttc 里有几款就给几款
}

// 一段段字画成图，和 runs 一一对应
fn render_text(file: &File, _ext: &str, runs: Vec<TextRun>) -> Result<Vec<TextImage>, String> {
    let f = parse(file)?;
    runs.iter().map(|run| f.draw(run)).collect()
}
```

- `TextRun` 是要画的一段字：第几款、文字（`\n` 换行）、字号（1 em 多少像素）、可变轴的值、特性（0 关、1 开）、语言、颜色、一行最宽多少像素（0 是只在 `\n` 处换行）。一次最多 1024 段。
- `TextImage` 是透明底的 RGBA 和排版框：框宽是最宽的一行，框高是行数乘行高，`baseline` 是第一行的基线离框顶多远，框的左上角在图里的 `(x, y)`。伸出框的笔画也画进图里。`missing` 是画成缺字符号的字有几个。
- `coverage` 是能显示的字的范围。`sample` 至少一段，`specimen` 是缩略图上的几个字（中文字体写「永」这类）。
- `features` 只列用户能开关的，排版离不开的不用列。

#### 字形和轮廓（接口 1.1）

`render_text` 交回去的是画好的图。再实现下面几个，宿主拿到的就是字形和轮廓，自己折行、自己画：用户能直接在预览里打字、拽着字变粗变细，
看每个特性换掉了哪几个字，把字形拿去当矢量图用。没写的字体照常预览，只是没有这些。

```rust
// 一行行字排好：每个字用哪个字形、占多宽，和 runs 一一对应
fn shape_text(file: &File, _ext: &str, runs: Vec<ShapeRun>) -> Result<Vec<ShapedText>, String> {
    let f = parse(file)?;
    runs.iter().map(|run| f.shape(run)).collect()
}

// 可变轴调到 variations 时这几个字形的轮廓，和 glyphs 一一对应
fn glyph_outlines(file: &File, _ext: &str, face: u32, variations: Vec<(String, f32)>, glyphs: Vec<u32>) -> Result<Vec<GlyphOutline>, String> {
    let f = parse(file)?.at(face, &variations);
    Ok(glyphs.iter().map(|g| {
        let mut o = glyph_outline();
        for s in f.strokes(*g) {
            o.push(s.verb, &s.points);      // 0 挪到、1 直线、2 二次曲线、3 三次曲线、4 收口
        }
        o.advance(f.width(*g))
    }).collect())
}

// 没有码位的字形，每个特性挑一小段它会改的字当样子
fn list_glyphs(file: &File, _ext: &str, face: u32) -> Result<FontGlyphs, String> {
    let f = parse(file)?;
    Ok(FontGlyphs { extras: f.unmapped(face), examples: f.feature_examples(face) })
}
```

- 长度都以 em 为单位（字号多大就是 1）。轮廓的原点在基线上、最左边，y 往上，里外照非零规则算，`advance` 是横着排时占多宽。表情这类彩色字形加 `.colored()`，宿主改用 `render_text` 画它。
- `ShapedText` 是一簇簇的，照字的先后，合起来正好是整行。一个字一簇，连字、带附加符号的几个字合成一簇，宿主只在两簇之间断行。`level` 是双向文字的层级（UAX #9），谁排在左边由宿主照它算。
- `vertical` 是竖着排：汉字、假名立着，`upright` 写 true，用竖排的标点和字形，起点在顶边正中；拉丁字母、数字照横排排好，宿主整段转过来摆。
- 字体里没有的字，`missing` 写 true，宿主借这台电脑上别的字体画。
- 用户拽着字变粗细时，每一帧都要问 `shape_text` 和 `glyph_outlines` 各一次，一行字各不到 1 毫秒才跟得上手。解析好的字体留着，见上面「几种都一样的」。
- `list_glyphs` 翻到字符表、换样子的时候才要，慢一点不要紧。
- 建 `FontFace` 时加上 `.metrics(1 em 几个单位, 上到哪, 下到哪)`、`.heights(大写多高, 小写 x 多高)`：宿主照它把字放在正中、算多大放得下。没写照常见的估。
- 中日韩字体再加 `.language("ja")`：给哪种语言做的（`zh-Hans`、`zh-Hant`、`ja`、`ko`）。宿主照它挑排版的文章、挑哪些算常用字；没写就看它写得出哪种。

#### 装到电脑上（接口 0.28）

用户在 SOOTY 里点字体的「安装」，SOOTY 把它装进这台电脑（只装给当前用户，不用管理员密码），别的软件马上能用。
文件本来就是 TrueType、OpenType、字体集（`ttf`、`otf`、`ttc`、`otc`）的，SOOTY 直接装原文件，插件什么都不用写。
别的格式要实现 `font_file`，交回转好的整个文件：

```rust
// WOFF2 这类网页字体：解压成普通的 TrueType / OpenType
fn font_file(file: &File, _ext: &str) -> Result<Vec<u8>, String> {
    decompress(&read_all(file)?)
}
```

- 交回的要是 TrueType、OpenType 或字体集，里面的字体和 `open_preview` 给的一款款对得上；不是的 SOOTY 不装。最多 256 MB、2 分钟。
- 装没装、装的是不是旧版，SOOTY 照字段里的 PostScript 名和版本比（清单里字段的 `role`，见「字段」），所以要能装的字体插件，后台分析要写这两个字段。

#### 书（接口 0.29）

EPUB、MOBI 这类正文能重新排的书，插件只拆结构，排版、翻页、目录、找字、脚注、记住读到哪、插图墙都是宿主做的：字号、字体、纸的颜色由用户挑，每本书都一样好读。

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let b = parse(file)?;
    let mut book = book(&b.title, b.spine.iter().map(|c| book_chapter(&c.title, c.words)).collect());
    book.authors = b.authors.clone();
    book.language = b.language.clone();                          // "zh-Hans"、"en"、"ja"
    book.toc = b.toc.iter().map(|t| BookTocEntry { title: t.title.clone(), depth: t.depth, place: book_place(t.chapter, &t.anchor) }).collect();
    book.images = b.figures();                                    // 插图墙用，图标、花边不用给
    book.cover = b.cover_path.clone();                            // 没有封面留空，宿主排一张字的
    Ok(Preview::Book(book))
}

// 第 chapter 章的正文，一段一个
fn read_chapter(file: &File, _ext: &str, chapter: u32) -> Result<Vec<BookBlock>, String> {
    let b = parse(file)?;
    Ok(b.chapter(chapter)?.paragraphs().map(|p| book_block(BookBlockKind::Paragraph, vec![book_span(p)])).collect())
}

// 书里的一张图：JPEG、PNG、WebP、GIF 原样给
fn read_book_image(file: &File, _ext: &str, src: &str, _max_size: u32) -> Result<TextureData, String> {
    Ok(TextureData::Encoded(parse(file)?.entry(src)?))
}
```

- 一章是书本身拆成的一段（EPUB 的一个 spine 文件），不一定和目录一一对应。`words` 是大约多少字（中日韩一个字算一个，别的一个词算一个），宿主没读到那一章时照它估长短、算读到了全书的哪儿。
- `BookBlock` 只说一段是什么：普通段落、标题（1–6）、引文、列表的一项（带记号）、原样排的（代码、诗）、分隔线、图、表格的一行、脚注的正文。字里的粗体、斜体、上下标这些用 `BookStyle`，链接分书里的一处（`place`）、脚注（`note`，宿主浮出来不跳）、网址（`web`）。书里的 CSS、字体、颜色不用给。
- 链接、目录指着的地方写成 `book_place(第几章, 锚点)`，锚点是那一段 `anchors` 里的一个（HTML 的 id）。
- 漫画、固定版式这类一页一张图的书不给 `chapters`，给 `pages`（每页一张图），宿主照 `rtl` 往左或往右一页页翻。
- 加了 DRM、读不了正文的书别报错：把读得到的书名、作者和封面照常给，`locked` 设成 true，`chapters`、`pages` 空着。宿主照样做缩略图、写字段，预览里画一把锁、让用户用默认应用打开。只有正文真的加了密才算锁着：只混淆了字体、只加密了几张图的照常给正文。
- 一章最多 2 万段、200 万个字，书最多 10 万章、10 万张插图，多出来的宿主截掉。
- 书名、作者、正文这些要能搜的照样用后台分析写成字段。

#### 要密码的文件（接口 1.1）

加了密的文件，`open_preview` 返回 `needs_password(false)`。宿主让用户填，再从头调一遍，这时 `password()` 读得到：

```rust
fn open_preview(file: &File, _ext: &str) -> Result<Preview, String> {
    let password = password();
    match unlock(file, password.as_deref().unwrap_or_default()) {
        Ok(doc) => Ok(Preview::Pages(doc.pages().map(|p| page(p.width, p.height)).collect())),
        Err(Locked) => Ok(needs_password(password.is_some())),       // true：填过了，但不对
    }
}
```

- 后面的 `render_page`、`read_page` 这些也用 `password()` 读，实例换了一个时照它重新打开。
- 空密码就打得开的（只限制了打印、复制的 PDF）直接打开，别问。
- 密码只记在内存里，关掉 SOOTY 就忘。要密码的文件缩略图是文件的图标，填了密码也不留下里面的样子。

### 标签建议（接口 0.6）

```toml
[suggest]
extensions = ["jpg", "jpeg", "png", "webp"]   # 可省略，默认所有素材
```

```rust
impl Plugin for MyTagger {
    fn suggest_tags(assets: Vec<Asset>, known_tags: Vec<String>) -> Result<SuggestResult, String> {
        let mut out = vec![];
        for a in &assets {
            let scores = image_text_scores(&a.id, &known_tags)?;
            let tags = known_tags.iter().zip(scores)
                .filter(|(_, s)| *s >= 0.5)
                .map(|(t, s)| suggestion(t, s).reason(tr("图里像是有", "Looks like it's in the picture")))
                .collect();
            out.push((a.id.clone(), tags));
        }
        Ok(SuggestResult::new(out))
    }
}
```

- 每次最多交来 16 个素材。插件不改素材，只给建议，用户点了才加上。
- `known_tags` 是库里用得最多的标签（最多 300 个）。尽量用这些写法：库里有「猫」就别建议「猫咪」。
- 每个建议有 `score`（0–1 的把握，说不出就填 0.5）和 `reason`（按界面语言写，可以留空）。标签名本身不跟着界面语言变。
- 宿主会整理：空的、超过 64 个字的、带换行的不要，只差大小写的换成库里已有的写法，每个素材最多 30 个。
- 有几个素材做不了，用 `SuggestResult::new(…).message("…")` 说一句；整批都做不了才返回错误。
- 不联网的插件，宿主可能提前调用一次预热，所以 `suggest_tags` 不要有别的副作用。

### 认图里的文字（接口 0.7）

用户在设置里选了用你的插件认图里的文字，后台就把图一张张交过来，认出来的字能搜。

```toml
[text-reader]
extensions = ["jpg", "jpeg", "png", "webp", "heic", "tiff"]   # 不能是空的
version = 1          # 认法变了就加 1，可省略
```

```rust
impl Plugin for MyReader {
    fn read_text(asset: Asset) -> Result<Vec<TextLine>, String> {
        let img = read_image(&asset.id, 2048)?;   // 转正过、缩好的 RGBA
        recognize(&img)                           // 一般用本机推理
    }
}
```

- 一行一个 `TextLine`：`text`、`score`（0–1）、`x`、`y`、`w`、`h`（占图宽、高的比例，原点在左上角）。从上到下、从左到右排好。
- 认不出字返回空列表，不是错误。最多 2000 行，一行最多 1000 个字。

### 认网址（接口 0.12，小图和清晰度 0.14，挑中了再认 0.16，网页变量和「在浏览器里存」0.19，帖子和「存」按钮 0.23，长文 0.24，先存小份 0.25，先看一眼 0.26，会动的照片 0.27）

用户把网页的网址交给 SOOTY 时，对得上清单 `[resolver]` 的插件认出网页上的视频、图片，交回下载地址。下载、合成、导入都由宿主做，插件不碰文件。

```toml
[resolver]
urls = ["example.com/watch/*", "*.example.com/v/*"]

[network]                                       # 认网址的插件一定要有
hosts = ["example.com", "*.example-cdn.com"]    # 网页和文件的域名都要列上
reason = "问 example 要视频的下载地址"
```

```rust
impl Plugin for MyResolver {
    fn resolve(page: WebPage) -> Result<Resolved, String> {
        let html = match page.html {
            Some(h) => h,                                       // 从浏览器里存的，带着用户看到的网页
            None => http_get(&page.url, &[])?.text(),           // 粘贴网址时自己要
        };
        let Some(video) = find_video(&html) else { return Ok(Resolved::Pass) };
        let file = download(&video.url).header("Referer", &page.url).size(video.bytes);
        Ok(Resolved::Media(vec![
            web_media(&video.title, "mp4", MediaSource::File(file)).tag("example").field("author", &video.author),
        ]))
    }
}
```

- `urls` 一条写成「域名/路径」，不写 `https://`。域名能写 `*.` 开头（只认子域名）；路径里 `*` 是任意几个字，能跨 `/`；写了 `?` 的连查询串一起比，没写的只比路径。域名不分大小写，路径分。最多 64 条。
- 几个插件认同一个网址时按加载顺序问，返回 `Resolved::Pass` 的问下一个。
- `page.html` 是用户在浏览器里看到的网页（登录后才看得到的也在里面），从浏览器里存的才有。先从它里面找，找不到再用 `http_get` 自己要。
- 一个素材一个 `web_media(名字, 格式, 文件)`：名字不带扩展名；格式是存成的扩展名（`mp4`、`jpg`）。一个网页最多 100 个，按网页上的顺序给。
  图片的格式从地址里看不出来的先写一个（`jpg`）：接口 0.26 起宿主下好照文件头认（JPEG、PNG、GIF、WebP、HEIC、AVIF、BMP、TIFF），和写的不一样就存成认出来的。
- 文件用 `download(地址)` 建，地址要 https，域名要在 `[network]` 里，不然整个结果不收。下载要带的请求头写在 `.header(…)` 里（`Referer`、`User-Agent`、`Cookie`），`Host`、`Range` 这类宿主自己管。知道大小就写 `.size(…)`，进度条准一些。
- 画面、声音分开放的写 `MediaSource::split(画面, 声音)`，格式写 `mp4`，宿主两个都下载完、不重新编码合成一个。
- 素材的来源网址默认是交来的网址，短链接这类用 `.url(…)` 写成网页本来的网址。标签、备注、字段照「生成新文件」那样写。
- 地址多半会过期，宿主拿到就下。下到一半断了宿主接着下，插件不用管。
- 接口 0.14 起能给小图和几种清晰度，存之前给用户看一眼、挑一挑：
  - `.cover(download(地址))` 是视频的封面、图片的缩略图。不用原图，长边 1000 像素以内就够；图片不给的，宿主用图片本身。
  - `.variant(名字, 格式, 文件)` 从好到差一个个加，名字给用户看，越短越好（「1080P」「4K」）。第一种要和 `web_media` 里给的一样，用户没挑时存它；只有一种的不用加，最多 12 种。

```rust
web_media(&title, "mp4", MediaSource::split(v1080.clone(), audio.clone()))
    .cover(download(&cover_url))
    .variant("1080P", "mp4", MediaSource::split(v1080, audio.clone()))
    .variant("720P", "mp4", MediaSource::split(v720, audio))
```

- 接口 0.16 起，同一页上列着、要再认一次才知道下载地址的（分集、合集里别的几集），可以先只给网址：`web_media(名字, "", MediaSource::Page(网址))`，格式写空的，能加 `.cover(…)`。
  宿主把它们和别的素材列在一起、默认不勾；用户勾上了，宿主拿这个网址再交给你的 `resolve` 认一次（`page.html` 是 `None`），存认出来的素材。
  网址要对得上清单 `[resolver]`，不对的整个结果不收；名字、来源网址、小图以外的（标签、字段、清晰度）不用写，存的是再认出来的那份。
  一页上的几十集都要一个个去问下载地址的，用它省掉用户没勾的那些；再认的时候别再交回 `Page`。

```rust
let mut list = vec![this_episode];                         // 打开的这一集照常给下载地址
for ep in other_episodes {
    list.push(web_media(&ep.title, "", MediaSource::Page(ep.url)).cover(download(&ep.cover)));
}
Ok(Resolved::Media(list))
```

- 接口 0.19 起，内容是网页打开以后才用脚本要来的（HTML 里只有一个空架子），在清单里写上要网页里的哪几个变量，用户从浏览器扩展存这一页时，宿主把它们此刻的值一起交来：

```toml
[resolver]
urls = ["example.com/post/*"]
globals = ["__STATE__.post.detail"]             # 网页上的 window.__STATE__.post.detail
```

```rust
if let Some(json) = page.global("__STATE__.post.detail") {  // JSON 文字
    return from_state(json);
}
```

  - 一条写成「变量.键.键」，最多 8 段，一个清单最多 8 条。浏览器自己的东西（`document`、`window`、`localStorage`、`navigator` 这些）不给。
  - 值是 JSON：函数这类写不成 JSON 的去掉，绕回自己的那一处写成 `null`。网页上没有的那一条不给，加起来最多 32 MB。
  - 和 `page.html` 一样只有从浏览器里存的才有，粘贴网址、再认一次时是空的。
- 接口 0.19 起，没有浏览器里的网页就认不出来的（要登录才看得到、内容靠脚本要来的），`page.html` 又是空的时，返回 `Resolved::Browser(为什么)`：
  宿主告诉用户为什么，请他在浏览器里打开这一页、用扩展存，界面上给「在浏览器打开」「装扩展」。为什么写一句（照 `SOOTY_LOCALE` 翻好，最多 200 字），怎么办宿主会说。
  已经是从浏览器里存的（`page.html` 不空）还认不出来时别用它，宿主当失败，返回错误说是哪里不对（比如要先登录）。

```rust
let Some(html) = page.html else {
    return Ok(Resolved::Browser(tr("要登录后在网页里才看得到", "You need to sign in to see it on the web").into()));
};
```

#### 帖子（接口 0.23 起）

网页是一条帖子、一个视频页、一篇笔记这类有作者、有正文的东西时，交回 `Resolved::Post`，不用 `Resolved::Media`。SOOTY 把它存成一条帖子：
作者、头像、正文、发的时间、数都存在帖子里，素材库里一条帖子一格，预览单独画；图和视频照旧一个个下载、导入，跟着这条帖子走
（加进文件夹、加标签、删掉都一起）。只有字的帖子也能存。

```rust
let who = author(&p.name).handle(&p.handle).url(&p.profile).avatar(download(&p.avatar_url));
let text = vec![
    TextSpan::plain("今天拍的 "),
    TextSpan::tag("#街拍", "https://example.com/tags/街拍"),
    TextSpan::plain("\n"),
    TextSpan::link("example.com/a…", "https://example.com/a-long-link"),
];
let post = web_post(who)
    .url(&p.permalink)                                  // 这条帖子固定的网址，同一条再存认得出来
    .site(tr("示例", "Example"))
    .text(text)
    .published(&p.created_at)                           // ISO 8601，带时区
    .stat("reply", p.replies)
    .stat("like", p.likes)
    .media(web_media(&p.title, "jpg", MediaSource::File(download(&p.photo))));
Ok(Resolved::Post(post))
```

- `author(名字)` 建作者：`.handle(账号)` 不带 @，`.url(主页)`，`.avatar(download(…))` 是头像，SOOTY 下载、缩小后存进帖子里。
- 正文是一串 `TextSpan`，连起来就是整段字：`plain` 普通的字，`link(显示的字, 网址)` 链接，`mention(显示的字, 主页)` @ 了谁，`tag(显示的字, 话题页)` 话题。
  显示的字照网页上的写（缩短过的链接就写缩短的），换行写 `\n`。最多 2000 段、加起来 10 万个字。网址要 http 或 https，不是的 SOOTY 去掉。
- `.published(…)` 是 ISO 8601、带时区的时间（`2026-01-02T03:04:05Z`、`2026-01-02T11:04:05+08:00`），写不对的当不知道。
- `.stat(键, 数)` 加一个数，最多 16 个。SOOTY 认 `reply`（回复、评论）、`repost`（转发）、`quote`（引用）、`like`（点赞）、`save`（收藏）、
  `view`（看过、播放）、`share`（分享）、`coin`（投币）、`danmaku`（弹幕），别的不显示。
- `.media(…)` 一个个加图和视频，写法和上面的 `web_media` 一样，不能用 `MediaSource::Page`。`.title(…)` 是标题（短帖子不写），
  `.tag(…)` 是加在帖子上的标签，`.field(…)` 是插件的字段（存在帖子上）。
- 引用的另一条帖子（带评论的转发这类）：`.quote(web_quote(网址, 作者).text(…).media(…))`，和帖子的图、视频加起来最多 100 个；它的图、视频不存成素材，SOOTY 只拿第一张（视频取封面）缩小放进帖子里。
- 帖子的网址要是网站上这条帖子固定的地址（不带跟踪参数、不是短链接）：同一条帖子再存，SOOTY 照它认出存过了。

#### 长文（接口 0.24 起）

文章、长笔记这类有小标题、文中有图的，按段写：`.block(…)` 一段段加，SOOTY 照段排整篇（大标题、段落、引用、列表、文中的图）。

```rust
let post = web_post(who)
    .url(&a.permalink)
    .title(&a.title)
    .media(web_media("封面", "jpg", MediaSource::File(download(&a.cover))))     // 第 0 个
    .media(web_media("图 1", "png", MediaSource::File(download(&a.figure))))   // 第 1 个
    .block(WebBlock::media(0, vec![]))                                        // 封面放在最前面
    .block(web_block(BlockKind::Paragraph, vec![TextSpan::plain("开头一段，"), TextSpan::strong("要紧的"), TextSpan::plain("几个字加粗。")]))
    .block(web_block(BlockKind::Heading, vec![TextSpan::plain("小标题")]))
    .block(WebBlock::media(1, vec![TextSpan::plain("图下面的说明")]))
    .block(web_block(BlockKind::Bullet, vec![TextSpan::plain("列表的一项")]))
    .block(WebBlock::divider());
```

- 段的种类：`Paragraph` 普通的一段，`Heading`、`Subheading` 大小两级标题，`Quote` 引用，`Bullet`、`Numbered` 列表的一项（连着的带编号的几项从 1 数起），
  `Code` 代码（空格、换行原样留着），`Media` 文中的图和视频，`Divider` 分隔线。每段的字和正文一样是一串 `TextSpan`，还能用 `strong`（加粗）、`emphasis`（斜体）。
- 文中的图和视频先用 `.media(…)` 加进帖子，`WebBlock::media(第几个, 说明)` 写它放在哪；没放进哪一段的照旧存，只是不排在文中。
- 最多 3000 段、字加起来 30 万个。写了段的帖子，`.text(…)` 只当摘要用（库里的卡片、详情面板上），不写 SOOTY 取开头几段。

#### 先存小份（接口 0.25 起）

原图、原视频大，一张张下完再存，用户点了要等好几秒。网站上同一张图有小尺寸的、同一个视频有低清晰度的，就另给一份小的：

```rust
web_media(&title, "jpg", MediaSource::File(download(&photo.original)))
    .draft(download(&photo.small))                 // 同一张图，长边几百像素
```

- 宿主先下小份存进素材库，用户马上能看到；再在后台下原来那份，原地换上去：还是同一个素材，标签、文件夹、放在帖子里的位置都不变，格子不跳。
- 小份要是一个完整的文件，格式和 `web_media` 写的一样，宽高比例和原来的一样（宿主拿它先占好位置）。比例不一样的、和原来差不多大的不要给。
- 视频给清晰度最低的那一档就行，图片给长边几百像素的（够做缩略图）。
- 后台没下下来的先留着小份，用户能重下：宿主拿素材的网页再交给你的 `resolve` 认一次（`page.html` 是 `None`），照第几个素材取原来的那份。所以同一页再认，素材的顺序要一样。
- 用户在存之前挑了别的清晰度（`.variant(…)`）的不用小份；`MediaSource::Page` 的不能给。

#### 帖子上的「存」按钮（接口 0.23 起）

清单里写上网页上的帖子长什么样，SOOTY 的浏览器扩展就在每条帖子上放一个「存」按钮，点了把那条帖子的网址交给你的 `resolve`。
网站改版了只要更新插件里这几行，不用等扩展更新。

```toml
[[resolver.buttons]]
pages = ["example.com/*"]                       # 在哪些网页上放，写法和 urls 一样
post = "article.post"                           # 一条帖子的外框
place = ".post-actions > .bookmark"             # 按钮放在帖子里这个元素的前面，和它同一层；写成 "beside: …" 的放在它旁边
link = "a.permalink"                            # 可省略：帖子里指向这条帖子的链接，扩展取它的 href 当帖子的网址
link-url = "/p/{data-id}/"                      # 可省略：link 那个元素不是链接、编号写在它的属性上的，照它拼出帖子的网址
fetch = true                                    # 可省略：点了按钮，扩展先用用户的登录要来 link 那一页，交成 page.html
fetch-url = "/api/posts/{id}"                   # 可省略：要的不是那一页，是同一个网站的这个地址
fetch-headers = { X-App-Id = "web" }            # 可省略：要 fetch-url 时带的请求头
```

- `post`、`place`、`link` 都是 CSS 选择器，扩展只拿它们找元素，不当样式用：不能有花括号、分号和 `<`，最长 300 个字。最多 8 条，一条的 `pages` 最多 16 个。
- 帖子里找不到 `place` 的不放按钮；`link` 不写的用网页本身的网址（一页只有一条帖子的网站）。按钮的颜色、图标大小跟着 `place` 里的图标走，不比 `place` 高（那一排不会被撑高）。
- `place` 写成 `"beside: .post-actions > .bookmark"`（前面加 `beside:`）的，扩展看那一排是怎么排的，自己在这个元素旁边找地方：一个挨一个的占一样大的一格，
  竖着一列的多占一格，推到最右边的贴在它左边，一排放不下的挂在它底下。网站自己的几格不动，哪里都放不下的不放。操作栏不是简单一排的网站用它。
  旧版的扩展不认识这种写法，不放按钮。
- 点按钮时交来的 `page.url` 是那条帖子的网址，`page.html` 是 `None`；`globals` 只在帖子就是打开着的这一页时才有，别的时候自己去要。
- 列表上只有封面、帖子那一页要登录才看得到的网站写 `fetch = true`（要有 `link`）：点了按钮，扩展在网页里用用户自己的登录要来链接那一页
  （和用户点开它一样，点一次要一次，只要和网页同一个网站的），HTML 交成 `page.html`。要不到、太大、太慢的还是 `None`；
  要来的可能是登录页，读不出帖子时说清楚要先登录。旧版 SOOTY 不认识这个键，照旧交 `None`。
- 帖子的内容不在那一页上、是网页的脚本另外问来的，写 `fetch-url`：同一个网站里的路径（`/` 开头），`{id}` 换成帖子网址的最后一段。要来的 JSON 照样交成 `page.html`，
  自己认是网页还是 JSON。`fetch-headers` 最多 4 个，名字要 `X-` 开头。
- `link-url` 里的 `{名字}` 是 `link` 那个元素的属性。有的网站网址里的编号是 64 进制的（`A-Z a-z 0-9 - _`），网页、接口上写的是同一个数的十进制：
  `{data-id:64}` 换成 64 进制，`{id:10}` 换成十进制。`link` 找到的有 `href` 就用 `href`，没有才照 `link-url` 拼。填不上的那条不放按钮。
- `link-url`、`fetch-url`、`fetch-headers` 和 `fetch` 一样只是清单里的键，和接口版本无关，旧版 SOOTY 不认识的当没写。

#### 先看一眼（接口 0.26 起）

点了「存」再问网站要整条帖子，少说也要一两秒。按钮所在的这条帖子网页上已经有了：先从它的 HTML 里读出看得到的交回来，
SOOTY 马上存一条帖子，再照常调 `resolve` 补全。

```rust
fn glance(page: WebPage) -> Result<Option<WebPost>, String> {
    let Some(p) = page.html.as_deref().and_then(read_post) else { return Ok(None) };   // 这一条帖子的 HTML
    let mut post = web_post(author(&p.name).handle(&p.handle).avatar(download(&p.avatar)))
        .url(&page.url)
        .text(p.text)
        .published(&p.time);
    for img in p.images {
        post = post.media(
            web_media(&img.name, "jpg", MediaSource::File(download(&img.original)))
                .draft(download(&img.small))
                .size(img.width, img.height),                                       // 网页上写着的原图宽高
        );
    }
    for v in p.videos {
        post = post.media(web_media(&v.name, "mp4", MediaSource::Page(page.url.clone())).cover(download(&v.poster)).size(v.width, v.height));
    }
    Ok(Some(post))
}
```

- 只有点了帖子上的按钮才调：`page.html` 是这一条帖子的 HTML（不是整页），`globals` 是空的。不能联网，最多 2 秒。
  加载好了的 `<img>`、`<video>` 带着 `data-sooty-width`、`data-sooty-height`（网页上读到的原始像素），网页上没写宽高的照它。
- 读不全没关系，看不全的正文、读不出来的数、引用的那条都不用写，`resolve` 交回的为准。读不出来、不是帖子的返回 `Ok(None)`，SOOTY 照常只调 `resolve`。
- 图照 `.size(宽, 高)`（原来那份的像素，不知道写 0）先占好位置，接着照地址下（有 `.draft(…)` 的先下小份）。
  同一张图 `glance` 和 `resolve` 交回的下载地址要一样（查询串可以不同），SOOTY 照它对上，下过的不再下。
- 视频这时多半拿不到地址：`source` 写 `MediaSource::Page(帖子的网址)`，`.cover(…)` 写网页上的封面，SOOTY 先放封面，照第几个视频和 `resolve` 交回的对上。
- 会动的照片的那段视频（`.live(…)`，见下一节）这里不用给，给了也不下。

#### 会动的照片（接口 0.27 起）

网页上的一张图是实况照片、动态照片这类一张图带一小段视频的，在图上另给那段视频：

```rust
web_media(&title, "jpg", MediaSource::File(download(&photo.original)))
    .live(download(&photo.motion))                 // 那一小段视频，mp4 或 mov
```

- SOOTY 把图和这段视频存成一个素材：图还是这个素材（缩略图、宽高、查重都照图），视频跟着它。
- 只有图片（`ext` 是 jpg、png、webp、heic、avif 这些）能给，视频和别的格式给了也不用。和 `.draft(…)` 一起给没关系，换上原图以后视频还跟着。
- 视频下不下来、不是视频、太长（超过 30 秒）、太大的 SOOTY 不要，图照样存。
- 同一张图存过、那时还没有这段视频的，再存一次 SOOTY 会补上（帖子也一样：存过的帖子再点「存」，补上它的图缺的视频）。

### 代码块画成图（接口 1.1）

Markdown 里用代码块写的图（Mermaid 这类），插件画成一份 SVG，宿主放在原来的地方：

```toml
[diagrams]
languages = ["mermaid"]        # 代码块开头写的语言，小写
```

```rust
fn draw_diagram(request: DiagramRequest) -> Result<Diagram, String> {
    let colors = Colors { ink: request.ink, paper: request.paper, accent: request.accent };
    let d = draw(&request.source, request.width, &request.font_family, request.font_size, colors).map_err(|e| e.for_people())?;
    Ok(Diagram { svg: d.svg, width: d.width, height: d.height })
}
```

- 颜色、字体照 `request` 给的用，画出来才和正文是一套；换了深浅色宿主重画一遍。
- SVG 里的字写成 `<text>`，不要用 `<foreignObject>`、`<script>`，不能引用外面的文件，最多 8 MB。比 `request.width` 宽的宿主整个缩小。
- 源码写错了返回错误，说第几行、哪里不对，宿主显示源码和这句话。每次最多 5 秒。

### 滤镜（接口 1.2）

看图时给照片上的滤镜。一个插件是一包，里面放一套互相搭得上的几种，名字写在清单里，先后就是那一排里的先后，最多 64 种：

```toml
[[looks]]
id = "dusk"
name = "傍晚"
description = "偏暖，影子发紫"     # 是什么样，一句短的，停在它上面时出来，可省略

[[looks]]
id = "night"
name = "夜路"

[i18n.en]
name = "Evening Looks"

[i18n.en.looks]                # 按滤镜 id：name、description
dusk = { name = "Dusk", description = "Warm, with violet shadows" }
night.name = "Night Road"
```

插件只交配方，画是宿主的事：小图、放大了看、存成新图、拖出去走的是同一步，放大多少颗粒都长在照片上，插件不用管图有多大：

```rust
fn read_look(look: String) -> Result<LookRecipe, String> {
    match look.as_str() {
        "dusk" => Ok(film_look().grain(8.0)),
        "night" => Ok(film_look().grain(11.0).halation(2.6).bloom(0.3)),
        _ => Err(format!("没有 {look}")),
    }
}

fn look_colors(look: String) -> Result<Vec<u8>, String> {
    let warm = if look == "night" { 0.86 } else { 1.12 };
    Ok(color_table(33, |[r, g, b]| [r * warm, g, b / warm]))
}
```

- `film_look()` 是胶片：颜色照 `look_colors` 给的表，再加上光晕（灯边那一圈）、柔光、颗粒、暗角，不写的没有。颗粒、光晕多大都照 36 毫米宽的底片算。黑白片写 `.black_white(3.0)`，表里也给灰的。
- 颜色表是一边 n 格的立方体（2–65，33 就够细），每格红、绿、蓝各一个字节，红的走得最快，和 `.cube` 文件的排法一样，里外都是 sRGB。`color_table(n, 函数)` 照函数算一张；已经有 `.cube` 的，把数乘 255 存成字节、用 `include_bytes!` 带进来。没有表（返回空的）颜色照旧。
- 几种特别的画法用 `look_like(…)`，不用给颜色表，也没有别的数：`cyanotype` 蓝晒、`wet-plate` 湿版、`halftone` 四色印刷的网点、`riso` 孔版、`copier` 复印、`vhs` 录像带。
- 用户调的是浓淡、曝光、颗粒、光晕、暗角，都由宿主来做。配方里的数是「浓淡拉满、别的没动过」时的样子。
- 用户给照片上了一种，配方就跟着照片存进素材库：插件卸了、换了新版，照片还是当时的样子。改了一种的配方只管以后上的。
- 每个函数最多 5 秒，头一次用到时各问一次。

## 宿主给的功能

### 读素材文件和缩略图

```rust
let bytes = read_asset(&a.id)?;          // 整个原文件
let file = open_asset(&a.id)?;           // 或者拿句柄分段读：file.read(offset, len)
let thumb = asset_thumbnail(&a.id)?;     // 缩略图（JPEG 或 PNG，长边不超过 480）
let img = read_image(&a.id, 2048)?;      // 解好的图（接口 0.7），见「本机推理」
let turn = asset_turn(&a.id);            // 在库里转过的方向（接口 1.1），没转过是 1
```

只能打开这一次交给插件的素材，同时最多开 64 个，单次最多读 16 MB。大文件只按位置读要的部分。

用户转了一张方向写不回文件的图（HEIC、WebP、GIF、相机 RAW 这些），原文件不动，SOOTY 看的时候再照记着的方向转一下。
`read_image`、`asset_thumbnail` 给的已经是转好的；自己读原文件来解的（转格式、压缩这类），照文件里的 EXIF 方向转正以后，
再照 `asset_turn` 转一下（1–8，和 EXIF 的 Orientation 一个写法），做出来的才和用户看到的一样。问过它的，SOOTY 当你交回来的文件已经转好了；
没问的，从它生成的图（写了 `from`、没裁过）由 SOOTY 替你转。

### 视频、音频里有什么（接口 1.1）

编码、帧率、码率、色彩、声道，字幕、章节、标签，不用自己拆封装，问 SOOTY 就行：

```rust
match read_media_info(&asset.id) {
    Ok(Some(info)) => {
        let fps = info.video.as_ref().and_then(|v| v.fps);
        let model = info.tag("com.apple.quicktime.model");   // 文件自己写着的标签，名字小写
        …
    }
    Ok(None) => …     // 不是视频、音频，或者坏得打不开，再问也一样
    Err(e) => …       // 现在问不了，后台分析里返回 Analysis::Retry(e)，下次启动再来
}
```

| 字段 | 说明 |
| --- | --- |
| `container`、`duration_ms`、`bit_rate` | 封装（`mp4`、`mov`、`matroska`、`mpegts`、`mp3`……）、时长、整个文件平均每秒多少比特 |
| `video` | 放的那条画面，只有声音的是 `None`。`codec`、`profile`、`fourcc`，显示时的 `width`、`height`（转过、拉过的），存着的 `stored_width`、`stored_height` 和 `rotation`，`fps`、`bit_rate`、`bit_depth`、`chroma`、`alpha`、`interlaced`，颜色的 `primaries`、`transfer`、`matrix`、`full_range`、`hdr`（`pq`、`hlg`、`dolby-vision`），`timecode` |
| `audio` | 几条声音，没挑过时放的那条排最前：`codec`、`profile`、`fourcc`、`sample_rate`、`channels`、`layout`（`stereo`、`5.1`）、`bit_depth`（无损的才有）、`bit_rate`、`language`、`title` |
| `subtitles`、`chapters` | 文件里带着的字幕（`picture` 是一张张图，不是字）、章节 |
| `tags` | 文件自己写着的标签，最多 64 个 |

- 只能问这一次交给插件的素材。常见的几十种封装、编码都认，和 SOOTY 能放的一样多；一般几毫秒到几十毫秒，几十 GB 的文件也只读开头和结尾。
- 各种名字都是小写的英文（`h264`、`hevc`、`aac`、`bt709`），没见过的照样给，别当错误。文件里没写的是 `None`，别替它猜。
- `bit_rate` 说的是平均，说不准的（MPEG-TS、大多数 MKV 的一条轨）是 `None`。

### 读素材、改素材

插件拿到的素材（`Asset`）是只读的：

| 字段 | 说明 |
| --- | --- |
| `id` | 素材 id |
| `name`、`ext` | 名称、小写扩展名（不带点） |
| `size`、`width`、`height` | 文件大小（字节）、图片尺寸（不知道是 0） |
| `tags`、`folders` | 标签、所在文件夹的名字 |
| `rating`、`annotation`、`url` | 评分 0–5、备注、来源网址 |
| `source_path` | 导入时的原始路径，只是一个字符串，打不开 |
| `imported_at` | 导入时间（Unix 毫秒） |
| `extra` | 本插件之前写的键值数据 |
| `fields` | 所有插件的字段，键是「插件 id:字段 id」（接口 0.2） |
| `regions` | 图上的区域（接口 0.4） |

改素材就返回补丁，没写的不变：

```rust
patch(&a.id)
    .add_tag("风景")
    .remove_tag("待整理")
    .rating(4)
    .annotation("备注")
    .field("iso", 1600)                   // 写自己声明的字段（接口 0.2）
    .extra("dominant-color", "#3a6ea5")   // 自己的数据，别的插件看不到
    .remove_extra("old-key")              // 删掉自己写过的数据或字段（接口 0.2）
    .set_region(region(0.1, 0.2, 0.3, 0.3).tag("猫"))   // 图上的区域（接口 0.4）
```

只能改交给插件的素材。写进素材库的标签、字段值、备注是用户的数据，不要跟着界面语言变。

### 字段（接口 0.2）

插件算出来的信息写成字段，宿主就认识了：详情面板里显示，搜索框里能用「字段名:值」搜，能排序、筛选，本地接口也能读到。

```toml
[[fields]]
id = "iso"
name = "ISO"            # 显示和搜索用的名字
type = "number"         # text（默认）、number、date、duration、geo
unit = ""               # 数字后面的单位，比如 mm

[[fields]]
id = "negative"
name = "反向提示词"
fulltext = false        # 不进普通搜索（默认进）

[[fields]]
id = "seed"
name = "种子"
type = "number"
sort = false            # 不列进排序（数字、日期、时长默认列，文字默认不列）

[[fields]]
id = "lens_serial"
name = "镜头序列号"
rare = true             # 不常用：筛选里收进「更多」（默认不收）

[[fields]]
id = "author"
name = "作者"
avatar = true           # 值是作者名字：筛选里在名字前面画作者的头像，头像取自存下的帖子（只对 text）
```

有几个字段 SOOTY 要拿来做事，用 `role` 标出来（都是 text）：

```toml
[[fields]]
id = "postscript"
name = "PostScript 名"
role = "font-names"     # 字体文件里每款字体的 PostScript 名，逗号隔开：认这台电脑上装没装
```

| `role` | 值 | SOOTY 拿它做什么 |
| --- | --- | --- |
| `font-names` | 字体文件里每款字体的 PostScript 名，逗号隔开 | 字体的「安装」按钮、`有:已安装` 认这台电脑上装没装 |
| `font-families` | 字体文件里每款字体的家族名，逗号隔开，中文名、英文名都写上 | 文档里写的常是家族名（宋体、Calibri），照它认素材库里有没有这款 |
| `font-version` | 字体的版本，字体里写的原样（`Version 2.003`） | 电脑上装着旧版时按钮是「更新」，装着新版时不覆盖 |
| `font-license` | 许可的原文 | 指着「非商用」小签时显示 |
| `font-personal` | 许可写着只能个人用、不能商用时写上（随便写什么），能商用的留空 | 「安装」旁边标「非商用」，不拦着装 |
| `fonts-used` | 设计稿（PSD 这类）用到的字体的 PostScript 名，逗号隔开 | 详情面板里标出这台电脑上有没有、素材库里有的能直接装；打开设计稿前把素材库里有的装上 |

```rust
patch(&a.id).field("iso", 1600).field("taken", "2024-05-01 10:22:33").field_geo("gps", 30.2741, 120.1551)
```

| 类型 | 值的写法 | 能怎么搜 |
| --- | --- | --- |
| `text` | 任意文字 | 包含，不分大小写 |
| `number` | `1600`、`2.8` | 比大小、范围（`ISO:>800`、`焦距:24..70`） |
| `date` | `2024-05-01 10:22:33` 或 `2024-05-01`，也认 EXIF 的写法和 RFC 3339。写的是当地时间（`+08:00` 这种偏移不管）；结尾带 `Z` 的是 UTC 的时刻（`2024-05-01 02:22:33Z`），按用户电脑的当地时间显示、搜索，适合网上内容的发布时间 | 和导入时间一样（`拍摄时间:2024-05`、`拍摄时间:7d`） |
| `duration` | 秒数 `12.5`，也认 `1:23` | 比长短（`前奏:<8s`） |
| `geo` | `纬度,经度`：`30.2741,120.1551` | 按距离（`位置:30.27,120.15,5km`），不能排序 |

- 字段名、字段 id 别和内置的重名，比如 `文字`、`ocr`、`格式`、`类型`、`format`、`type`、`颜色`、`color`，重名的搜不到。字段 id 起成好懂的英文词，英文界面的用户用它搜。
- 值写得不对也照存，按文字还能搜到。
- 别的插件能用 `a.field("插件 id:字段 id")` 读到。停用插件后值还在。
- 几个插件的字段名字一样、类型也一样时（比如两个都叫 BPM 的数字），筛选里并成一项，哪个对上都算，和搜索「BPM:120」一样。
- `rare`、`avatar`、`role` 不用升接口版本，不认得的 SOOTY 跳过它们。

### 生成新文件

命令可以返回新文件，宿主导入成新素材：

```rust
let f = new_file("夜景.png", png_bytes)
    .from(&a.id)                     // 放进原图所在的文件夹，摆在原图旁边
    .tags(a.tags.iter().cloned())
    .field("note", "…");
Ok(CommandResult::files(vec![f], "转好了 1 个 PNG"))
```

文件名要带扩展名，一次最多 500 个。`from` 只能是这次交给插件的素材，不写的放在素材库最外层。要同时改素材和生成文件，直接构造 `CommandResult { patches, message, new_files, replaced: vec![] }`。

### 图上的区域（接口 0.4）

素材可以有几块「区域」：图上框出来的一块，带自己的标签和备注。用户能在预览里框，插件也能读、能写：

```rust
const ID: &str = "my.faces";                         // 和清单里的 id 一样

fn analyze(asset: Asset) -> Analysis {
    let faces = match detect(&asset) {
        Ok(f) => f,
        Err(e) => return Analysis::Skip(e),
    };
    let mut p = patch(&asset.id);
    for r in asset.regions_by(ID) {                  // 自己上次写的、用户没改过的：换掉
        p = p.remove_region(&r.id);
    }
    for f in faces {
        p = p.set_region(region(f.x, f.y, f.w, f.h).tag("人脸"));
    }
    Analysis::Done(p)
}
```

- `x`、`y`、`w`、`h` 是占图片宽、高的比例（0–1，原点在左上角）。要像素用 `r.pixels(宽, 高)`。一个素材最多 500 个区域。
- `region(…)` 新建的区域 id 是空的，宿主来生成。`set_region` 一个已有的 id 是整个换掉它，`remove_region(id)` 删掉。
- `by` 是最后改这个区域的是谁：`""` 是用户，别的是插件 id。重新识别时用 `asset.regions_by(你的 id)` 只换掉自己写的，用户改过的留着。
- 区域的标签也算素材的标签，能搜到。

### 设置项

```toml
[[settings]]
id = "endpoint"
name = "接口地址"
placeholder = "http://localhost:11434/v1"
description = "兼容 OpenAI 的接口"

[[settings]]
id = "api-key"
name = "API Key"
secret = true            # 输入框里不明文显示
```

用户在设置的「插件」页里填，插件用 `setting("api-key")` 读，没填是 `None`。只能读自己声明的。值存在用户这台电脑上，不进素材库。

### 联网

默认没有网络。要联网就在清单里列出域名并说明原因：

```toml
[network]
hosts = ["api.example.com", "*.example.org", "localhost"]
reason = "把选中图片的缩略图发给模型接口，拿回描述"
```

```rust
let res = http_post_json(&url, &[("authorization", &format!("Bearer {key}"))], &json)?;
if !res.ok() {
    return Err(format!("接口返回 {}：{}", res.status, res.text()));
}
```

- 用户在「插件」页里打开「允许」后才能联网。新版多了域名，要用户重新允许。
- 只能访问列出的域名。`*.example.org` 匹配子域名，不含 example.org 本身；不能只写 `*`。
- 外网要用 https，本机地址（localhost、127.0.0.1）可以用 http。
- 单个响应最多 64 MB，单个请求 60 秒超时。还有 `http_get` 和 `http_fetch(HttpRequest { method, url, headers, body })`。

### 记一小段字（接口 0.25）

网站给的临时令牌这类，每次调用都去要一遍很慢；放在全局变量里也存不住（宿主同时开好几个实例、闲了就丢）。交给宿主记着：

```rust
let token = match recall("token") {
    Some(t) => t,
    None => {
        let t = ask_for_token()?;
        remember("token", &t, 3 * 3600)?;          // 记 3 小时
        t
    }
};
// 网站说令牌不对了：忘掉、重要一个
forget("token");
```

- 同一个插件的所有实例共用，别的插件看不到。只在内存里：关掉 SOOTY、插件更新、停用都会忘，要留下来的数据写进素材的 `extra`。
- 过了给的秒数就忘（最多 1 天）。键最长 64 字节，值最长 4096 字节；一个插件最多记 64 条，再记忘掉最早记的。
- 用户的密钥这类填在设置里（`[[settings]]`），别存在这里。

### 借系统里的字体（接口 1.1）

文档里写着要「宋体」、文件却没带这款字体时，问宿主借一款：

```rust
let mut request = font_request("SimSun", &all_the_text);     // 字体名照文件里写的，后面是要用它写的字
request.language = "zh-Hans".into();                         // 知道就写：同一个汉字各地的写法不一样
if let Some(font) = find_system_font(&request) {
    renderer.add_font(&font.data);                           // 一份 TrueType 或 OpenType 文件
}
```

- 有同名的就给同名的（`exact` 是 true）；没有的，宿主照样子（`serif`、`monospace`、`weight`、`italic`）、语言和要写的字挑一款像的，字宽可能不一样。
- 中日韩的字体很大，交回来的只有 `text` 里那些字，所以先把整份文档要用它写的字收齐再来要，一次最多 20000 个。交回来的那款里没有的字，拿剩下的再要一次。
- 这台电脑上一个字都写不出来的返回 `None`。

### 画彩色的表情（接口 1.1）

表情的字体有几百兆，里面是一张张图、一层层颜色，借来也不好画。所以跟宿主要画好的，贴在字的位置上：

```rust
if let Some(e) = draw_emoji("👩‍🚀", 64) {                    // 照 64 像素的字号画，要画多大就要多大的
    paste(&e.image, pen_x + e.x, baseline + e.y);           // 图的左上角在落笔的点右边、下面多少像素，y 一般是负的
    pen_x += e.advance;                                     // 下一个字从这里开始
}
```

- 样子和用户平时在这台电脑上看到的一样。没有这个表情、只有黑白样子的返回 `None`，照普通的字画。
- 好几个字符连成一个的（肤色、旗子、一家人、键帽 1️⃣）整个传进来，别拆开；系统里没有连好的那个时，画成挨着的几个。
- 图是透明底，颜色没有乘过不透明度，四周空着至少一个像素。字号最大 512。

### 解文件里放的照片（接口 1.1）

文档里放着手机拍的 HEIC 这种插件自己解不了的照片时，把那张图的内容交给宿主解：

```rust
let photo = decode_image(&heic, 2048)?;                     // 长边最多 2048 个像素，0 是原来那么大（最大 8192）
```

- 看内容认格式：JPEG、PNG、TIFF、WebP、BMP、GIF（第一帧）、HEIC、AVIF。JPEG、PNG 这些自己解更快。
- 方向已经转正，颜色已经换成 sRGB，只缩小不放大。一次最多 64 MB。
- 认不出来、坏了的，用户给这个文件填过密码的，返回错误。文件里多半还存着一张小图，拿它顶上。

### 本机 AI（接口 0.6）

用 SOOTY「AI 搜索」的模型给素材打分，在用户电脑上算，不联网，清单里不用写什么：

| 函数 | 说明 |
| --- | --- |
| `image_text_scores(id, &texts)` | 素材的图和每段文字有多相符，0–1，0.5 以上算「图里多半有」 |
| `similar_assets(id, limit)` | 库里和这个素材最像的素材（最多 100 个），只给相似度和它们的标签 |

- 只能问这次交给插件的素材。中文、英文都行，英文一般更准；写成 `a photo of a cat` 这种短句比单个词稳。
- 一次最多 4096 段文字，每段只看前 200 个字。
- 用户没开 AI 搜索时返回错误，错误是给人看的，原样返回就行。

### 本机推理（接口 0.7）

插件可以自己带 ONNX 模型，宿主在插件外面用 ONNX Runtime 跑，能用上显卡和神经网络引擎，插件不用带推理库。

```toml
[[models]]
id = "det"                    # 插件里用这个 id 加载
file = "models/det.onnx"      # 只能是 models/ 里的 .onnx
sha256 = "9f2c…"              # 文件的 SHA256，加载前宿主对一遍
device = "auto"               # auto（默认）或者 cpu：交给加速会出错的模型写 cpu
```

```rust
thread_local! {
    static DET: RefCell<Option<OnnxModel>> = RefCell::new(None);
}

let prob = DET.with_borrow_mut(|m| {
    if m.is_none() {
        *m = Some(load_model("det")?);
    }
    let out = m.as_ref().unwrap().call(vec![("x", Tensor::f32(&[1, 3, h, w], input))], &["prob"])?;
    out.into_iter().next().unwrap().into_f32()
})?;
```

| 函数 | 说明 |
| --- | --- |
| `load_model(id)` | 加载清单里写的模型，句柄留在 `thread_local!` 里接着用 |
| `model.inputs()`、`model.outputs()` | 输入、输出的名字、类型、形状（不定长的维是 -1） |
| `model.call(inputs, &outputs)` | 跑一次，按名字给齐输入，结果按 `outputs` 的顺序 |
| `read_image(id, max_size)` | 素材解好的图：按 EXIF 转正，长边缩到不超过 `max_size`（0 是 8192）。JPEG、PNG、TIFF、WebP、BMP、GIF、HEIC、相机 RAW 都行 |

- 张量是 `Tensor { shape, data }`，行优先。类型有 f32、f16、i64、i32、u8、i8。输入、输出各最多 6400 万个数。
- 只能用 ONNX Runtime 1.31 自带的算子。输出越小越快：比如认字模型在最后加一个 ArgMax，只把最可能的类拿回来。
- 加载、跑的时间都算在这次调用的超时里，第一次加载要编译，会慢一些。

## 多语言

SOOTY 的界面有 10 种语言：`zh-CN`、`zh-TW`、`en`、`ja`、`ko`、`de`、`fr`、`es`、`pt-BR`、`ru`。

### 清单里的文字

在清单最后加 `[i18n.<语言>]`，按 id 覆盖。没写的照用清单本身的文字：

```toml
[i18n.en]
name = "Size Tags"
description = "Tags items over 10 MB with “大文件”"
summary = "Spot large files at a glance"

[i18n.en.commands.tag-big]          # 按命令 id：title、description、action（0.10）
title = "Tag Large Files"

[i18n.en.fields]                    # 按字段 id，只有 name
iso.name = "ISO"

[i18n.en.settings.api-key]          # 按设置项 id：name、description、placeholder
name = "API key"

[i18n.en.network]
reason = "Sends thumbnails to the model API to get descriptions"

[i18n.en.panels]                    # 按面板 id，只有 title
scores.title = "Sharpness by Area"

[i18n.en.commands.export.params.size]          # 命令参数：name、placeholder、unit、hint（0.10）
name = "Long edge"

[i18n.en.commands.export.params.format]        # 选项按 id
options = { jpeg = "JPEG", png = "PNG" }
```

- 清单里写上 `lang` 说明本身是哪种语言。没有当前界面语言的翻译时，有英文用英文，没有用原文。所以至少要有英文：中文写的清单加 `[i18n.en]`，英文写的加 `[i18n.zh-CN]`。
- 翻译里的 id 要是清单里声明过的，写错了插件加载不了。
- 字段名的翻译只用来显示，搜索时的字段名始终是清单本身写的。

### 运行时的提示

宿主把界面语言放进环境变量 `SOOTY_LOCALE`，SDK 里有几个小工具：

```rust
let msg = tr(format!("标出了 {n} 个大文件"), format!("Tagged {}", plural(n, "large file", "large files")));
if is_chinese() { … } else { … }
Err(unknown_command(command))         // 「未知命令 xxx」/「Unknown command xxx」
locale()                              // Some("zh-CN")、Some("ja")……
```

- 只翻译给用户看的：`message` 和返回的错误。
- `tr`、`is_chinese()` 只分中文、英文；要给别的语言单独写，按 `locale()` 分。

## 沙箱和限制

| 项目 | 规则 |
| --- | --- |
| 文件 | 没有文件系统，只能读交给插件的素材文件、缩略图和解好的图；3D 模型的预览还能打开 `related` 里的文件 |
| 网络 | 默认没有，见「联网」 |
| 环境变量、子进程 | 只有 `SOOTY_LOCALE`，没有子进程 |
| 改素材 | 只能改交给插件的素材 |
| 内存 | 每个实例 512 MB |
| 运行时间 | 代码块画成图、滤镜的配方 5 秒，缩略图、面板、预览、工作台的每次调用 15 秒，导入钩子 30 秒，命令、认网址 60 秒，后台分析、标签建议、认文字每次 2 分钟；联网的插件面板 60 秒，导入钩子 2 分钟，命令、后台分析、标签建议 5 分钟 |
| 崩溃 | 只影响这一次调用。插件按 panic=abort 编译，一处 panic 这次调用就整个失败，读文件的代码不要 panic |
| 日志 | `info("…")`、`warn("…")`、`log(LogLevel::Debug, "…")` 写到 SOOTY 的日志里 |

宿主会同时开好几个实例，实例闲置一会儿就丢掉，所以全局变量只能当缓存。几次调用之间要共用的一小段字（临时令牌这类）用 `remember`、`recall`（接口 0.25，见「记一小段字」），要留下来的数据写进素材的 `extra`。

## 编译设置

插件在热路径上（缩略图、预览）的话，这两样常常能快几倍：

- 依赖也按速度编：`[profile.release.package."*"] opt-level = 3`。
- 开 WebAssembly 的 SIMD：`RUSTFLAGS="-C target-feature=+simd128"`。

有的库开了反而时快时慢，开之前先量，也比一比画出来的东西有没有变。

## 用别的语言写

接口定义在 [`wit/sooty-plugin.wit`](wit/sooty-plugin.wit)（`sooty:plugin@1.3.0`），能编译成 WASI 0.2 组件的语言都可以：

- Go：TinyGo + `wit-bindgen-go`
- C/C++：`wit-bindgen c` + wasi-sdk
- JavaScript：`jco componentize`
- Python：`componentize-py`

组件要实现 `world plugin`：导出 `init`、`generate-thumbnail`、`on-import`、`run-command`、`estimate-command`、`analyze`、`render-panel`、`open-preview`、`render-page`、`render-frame`、`render-frame-with`、`suggest-tags`、`read-cells`、`read-meshes`、`read-texture`、`render-image`、`render-picture`、`picture-icc`、`render-text`、`font-file`、`read-text`、`render-segment`、`read-chapter`、`read-book-image`、`resolve`、`glance`、`studio-setup`、`compose`、`studio-mesh`、`studio-image`、`read-document`、`read-page`、`render-page-area`、`read-page-image`、`render-sheet-object`、`read-columns`、`draw-diagram`、`read-mesh-extras`、`read-clip`、`shape-text`、`glyph-outlines`、`list-glyphs`、`read-look`、`look-colors` 44 个函数（用不到的返回错误；`analyze` 返回 `skip`，`open-preview`、`resolve` 返回 `pass`，`glance` 返回没有），导入 `host` 接口。

### 用 C 写的库

Rust 插件里也能用 C 写的库：在 `build.rs` 里用 `cc` 编，或者用自带源码的 `-sys` crate。要装 [wasi-sdk](https://github.com/WebAssembly/wasi-sdk/releases)（25 以上），解压后设：

```bash
CC_wasm32_wasip2=$WASI_SDK_PATH/bin/clang
AR_wasm32_wasip2=$WASI_SDK_PATH/bin/llvm-ar
CFLAGS_wasm32_wasip2=--sysroot=$WASI_SDK_PATH/share/wasi-sysroot
```

只能用 C 标准库里的内存、字符串、数学这些函数，没有文件、线程、信号，库里的多线程这类功能编译时关掉。

## 版本和兼容

- **1.0 起只加不改**。照 1.0 编的插件在以后每个支持 1.x 的 SOOTY 里照常能用，不用重新编译。出过的字段、函数不删、不改名、不改类型、不改意思；会多出来的只有新字段、新函数、插件能交回来的新种类。你没写的新字段按零值算（数是 0、开关是关、字和列表是空的、可以没有的就没有），零值和没有这个字段时一个意思。
- 清单里的 `api` 写你用的那一版 SDK 的版本。比用户的 SOOTY 支持的新，用户那边会提示先更新 SOOTY；用不到新东西就不用追着升。
- 1.0 和 0.29 的内容一样。0.1 到 0.29 的插件也照常能加载，不用重新编译，只是用不了后来的功能（每个功能要哪一版见上面各节，写着 0.x 的 1.0 都有）。
- 1.1 比 1.0 多了看图要的：图自己的颜色配置（`picture_icc`）、一个文件里好几张图（`image_pictures`、`render_picture`）、不完整的文件（`truncated()`）、素材在库里转过的方向（`asset_turn`）；看 3D 要的：清漆、绒、玻璃这些材质，第二套贴图坐标，款式（`variant`），原来哪边朝上（`up`），节点、骨架、变形和动画（`read_mesh_extras`、`read_clip`）；字体的字形和轮廓（`shape_text`、`glyph_outlines`、`list_glyphs`）、字体多高、给哪种语言做的（`.metrics(…)`、`.heights(…)`、`.language(…)`）；问视频、音频里有什么（`read_media_info`）。写全了 `ImageInfo`、`Model`、`MeshInfo`、`Instance`、`Material`、`TextureRef`、`FontFace` 的要补上新字段，用 `image_info(…)`、`model(…)`、`mesh_info(…)`、`.instance(…)`、`material(…)`、`texture_ref(…)`、`font_face(…)` 写的不用管。
- 1.1 还多了读文字文件的 `file.text(…)`（编码不用自己认），和看文档要的：目录和页码（`read_document`）、页上的字和链接（`read_page`）、里面的图（`read_page_image`）、只画一块（`render_page_area`），要密码的文件（`Preview::Password`、`password()`），
  借系统里的字体（`find_system_font`）、画彩色的表情（`draw_emoji`）、解文件里放的照片（`decode_image`），表格的行高、框线、条件格式、图表和图片（`render_sheet_object`）、成列地读（`read_columns`），代码块画成图（`[diagrams]`、`draw_diagram`）。
  写全了 `Sheet`、`Cell`、`CellStyle` 的要补上新字段，用 `sheet(…)`、`Cell::text(…)`、`style()` 写的不用管。
- 1.2 比 1.1 多了工作台要的：三维场景的布光（`Stage` 的 `rig`）、倒影（`Floor` 的 `reflection`）、画面倾斜（`Camera` 的 `roll`）、质感（`Surface` 的 `feel`）、屏幕往一头糊下去（`haze`），整条时间线多长（`Frame` 的 `total_ms`），颜色在机位点之间渐变，
  几种参数：带单位的滑块（`Dial`）、灯的方向（`Sun`）、对焦在一点上（`Spot`）、一段渐变（`Gradient`），电脑上的桌面壁纸（`wallpapers`），布景（`Stage` 的 `set`），预览上能拖的把手（`handles`），现成的片子（`Setup` 的 `films`），跟着录屏里的动作走的运镜（`CameraMove` 的 `follow`），右边那一栏分页（`pages`）、小图从哪看（`thumbs`）、开关的图标（`icons`），数字参数刚才的值（`trails`）。
- 1.2 还多了滤镜（`[[looks]]`、`read_look`、`look_colors`）。
- 1.3 比 1.2 多了工作台小图格子的两样：深色界面里换一张（`swatch(…).night(…)`），一行几格、什么比例（`setup(…).thumbs(…)` 也管 `Swatches` 的参数）；写了 `.keyframes()` 的选项、开关、渐变在两个机位点之间叠化过去。写全了 `Swatch` 的要补上 `night: None`，用 `swatch(…)` 写的不用管。
- 1.3 还多了摆图要的：素材能转（`Piece` 的 `turn`）、不算进框里的影子和装饰（`Layer` 的 `loose`）、能拖的缝（`seam(…)`）、导出切成几张（`Canvas` 的 `slices`）、点中一张时的按钮（`piece_tool(…)`）、照短边算的尺寸（`Size::ShortEdge`）、把二维画面贴进三维场景（`Stage::sheet`、`Texture::Sheet`），一个命令能有 48 个参数。
- 从 0.x 升到 1.x：清单改成 `api = "1.3"`，用新的 SDK 重新编译，代码不用改，新函数都有默认实现。只有直接写全结构的地方要补上后来加的字段，用 SDK 给的函数写的不用管，以后再加字段也不用改：`CommandResult::patches(…)`、`files(…)`、`animation(…)`、`Layer::new(…)`、`param(…)`、`setup(…)`、`choice(…)`、`Stage::new(…)`、`Camera::perspective(…)`、`Floor::new(…)`、`Surface::new(…)`。写全了的，要补的是：`CommandResult` 的 `new_files`（0.2 起）、`replaced`（0.10 起）；`AssetPatch` 的 `set_regions`、`remove_regions`（0.4 起）；`Animation` 的 `scalable`、`independent`、`colors`（0.11 起）；`Stage` 的 `scenery: None`、`Layer` 的 `blur: 0.0`（0.21 起）；`Param` 的 `keyframes: false`、`group: None`，`Setup` 的 `moves: vec![]`，`Timeline` 的 `sound: None`，`OptionItem` 的 `color: None`（0.22 起）；`Stage` 的 `rig: None`、`set: None`、`handles: vec![]`、`Floor` 的 `reflection: None`、`Camera` 的 `roll: 0.0`、`Surface` 的 `feel: None`、`haze: None`、`CameraMove` 的 `follow: false`、`Setup` 的 `films`、`pages`、`thumbs`、`icons`、`trails`（都是 `vec![]`，1.2 起）；`Layer` 的 `loose: false`、`Canvas` 的 `seams: vec![]`、`slices: 0`、`Stage` 的 `sheets: vec![]`、`Setup` 的 `piece_tools: vec![]`（1.3 起）。
- 图标、简介、分类、`[i18n]`、命令的 `extensions`、`batch`、`tray`、`outside`、`[preview]` 的 `formats` 只是清单里的键，和接口版本无关，哪一版的插件都能写，旧版 SOOTY 不认识的会忽略。命令的 `replace` 例外：要 `api = "0.10"` 以上；`studio`、`pieces`、`kinds` 也是，要 `api = "0.13"` 以上；`estimate` 要 `api = "0.17"` 以上；`[resolver]` 的 `globals` 要 `api = "0.19"` 以上；`[[resolver.buttons]]` 要 `api = "0.23"` 以上；`[[looks]]` 要 `api = "1.2"` 以上。

## 打包发布

发给别人用时打成插件包：扩展名 `.sootyplugin`，其实是个 zip。

```bash
cd "$DIR" && zip -X ../yourname.size-tags-0.1.0.sootyplugin sooty-plugin.toml plugin.wasm
```

- 清单和 `plugin.wasm` 放在最外层，或者一起放在同一个文件夹里（在访达里右键压缩插件文件夹就是这样）。带模型的把 `models/` 放在旁边，SHA256 要和清单里的一样。别的文件不管。
- 包不超过 256 MB，`plugin.wasm` 不超过 64 MB，一个模型不超过 256 MB、加起来不超过 512 MB。压缩方式用 deflate 或者不压缩。

用户在设置的「插件」页点「从文件安装」，或者把包拖进 SOOTY 的窗口。装之前宿主会列出插件能做什么、要连哪些网站，用户点「安装」才装上。

插件中心现在只有官方插件，你的插件打成插件包自己发。

## 许可证

插件接口定义（`wit/`）、SDK（`src/`）、插件模板（`template/`）和这份指南按 MIT 许可开放（见 [`LICENSE`](LICENSE)）。你写的插件归你，开源、闭源、收费都行，用什么许可证由你定。
