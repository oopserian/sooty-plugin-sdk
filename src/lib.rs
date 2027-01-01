// SOOTY · Copyright (c) 2026 Erian (oopserian) · MIT 许可证，见 LICENSE
//! SOOTY 插件 SDK（插件接口 1.1）。
//!
//! 一个插件就是一个编译到 `wasm32-wasip2` 的 Rust cdylib，加一个 `sooty-plugin.toml` 清单。
//! 实现 [`Plugin`] 里你需要的方法（其余用默认实现），再调用 [`register_plugin!`]：
//!
//! ```ignore
//! use sooty_plugin_sdk::*;
//!
//! struct MyPlugin;
//!
//! impl Plugin for MyPlugin {
//!     fn on_import(assets: Vec<Asset>) -> Result<Vec<AssetPatch>, String> {
//!         Ok(assets.iter().map(|a| patch(&a.id).add_tag("新导入")).collect())
//!     }
//! }
//!
//! register_plugin!(MyPlugin);
//! ```
//!
//! 编译：`cargo build --release --target wasm32-wasip2`，把生成的 `.wasm` 改名为 `plugin.wasm`，
//! 和清单一起放进 SOOTY 的插件目录。清单里写 `api = "1.1"`。
//!
//! 界面语言：清单里的名字、说明用 `[i18n.<语言>]` 翻译（见 PLUGINS.md）；
//! 插件返回给用户看的提示按 [`is_chinese`]、[`tr`] 写。写进素材库的标签、字段值是用户的数据，别跟着界面语言变。

extern crate self as sooty_plugin_sdk;

#[doc(hidden)]
pub use wit_bindgen as __wit_bindgen;

#[doc(hidden)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit/sooty-plugin.wit",
        world: "plugin",
        pub_export_macro: true,
        export_macro_name: "__export_sooty_plugin",
        default_bindings_module: "sooty_plugin_sdk::bindings",
        runtime_path: "sooty_plugin_sdk::__wit_bindgen::rt",
    });
}

pub use bindings::sooty::plugin::types::{
    Align, AlphaMode, Animation, Anisotropy, AssetSuggestions, Book, BookAlign, BookBlock, BookBlockKind, BookChapter, BookImage, BookLink, BookPlace,
    BookSpan, BookStyle, BookTableRow, BookTocEntry, BorderStyle, Cell, CellBar, CellBorder, CellBorders, CellIcon, CellKind, CellRange, CellRun,
    CellStyle, Chart, Clearcoat, ColorSwap, ColumnData, Diagram, DiagramRequest, DiffuseTransmission, Document, Emoji, FontAxis, FontFace,
    FontFeature, FontGlyph, FontGlyphs, FontInstance, FontRequest, FrameOptions, GlyphOutline, HttpRequest, HttpResponse, Image, ImageArea, ImageInfo,
    Instance, Interpolation, Iridescence, LineRange, LogLevel, LookRecipe, Material, MediaAudio, MediaChapter, MediaInfo, MediaSubtitle, MediaVideo, Mesh,
    MeshExtras, MeshInfo, Model, ModelClip, ModelNode, ModelSkin, ModelTrack, Morph, NewFile, Page, PageArea, PageColor, PageContent, PageFont,
    PageImage, PageLink, PagePlace, PageRun, PageTarget, PageTocEntry, PasswordRequest, Picture, Preview, Region, ReplacedFile, RowHeight, Series,
    ShapedCluster, ShapedGlyph, ShapedText, ShapeRun, Sheen, Sheet, SheetObject, SheetObjectKind, SimilarAsset, SizeEstimate, Specular, SuggestResult,
    SystemFont, TagSuggestion, Tensor, TensorData, TensorInfo, TensorType, TextBreak, TextImage, TextLine, TextRun, TextureData, TextureInfo,
    TextureRef, Topology, TrackPath, Transmission, UpAxis, VerticalAlign, Volume, Wrap,
};
pub use bindings::sooty::plugin::web_types::{
    BlockKind, Download, MediaSource, PageGlobal, Resolved, SpanKind, SplitStreams, TextSpan, WebAuthor, WebBlock, WebMedia, WebPage, WebPost, WebQuote, WebStat,
    WebVariant,
};
/// 本机推理的模型句柄（[`load_model`] 拿）。叫 OnnxModel 是为了和 3D 模型的 [`Model`] 分开
pub use bindings::sooty::plugin::host::Model as OnnxModel;
pub use bindings::{Analysis, Asset, AssetPatch, CommandResult, File, Guest, PanelContent, Thumbnail};

/// 插件要实现的接口。每个方法对应清单里的一种能力，没声明的能力不会被调用。
pub trait Plugin {
    /// 加载后调用一次
    fn init() -> Result<(), String> {
        Ok(())
    }

    /// 能力 `[thumbnail]`：给清单里声明的扩展名生成缩略图。长边不要超过 `max_size`
    fn generate_thumbnail(_file: &File, _ext: &str, _max_size: u32) -> Result<Thumbnail, String> {
        Err(tr("这个插件不生成缩略图", "This plugin doesn't generate thumbnails").into())
    }

    /// 能力 `[import_hook]`：素材导入后调用（每批最多 500 个），返回要做的修改。
    /// 声明了字段的插件，原文件换了内容以后还会再调一次，从新文件里重新读：这一次宿主只收它自己的字段
    fn on_import(_assets: Vec<Asset>) -> Result<Vec<AssetPatch>, String> {
        Ok(vec![])
    }

    /// 能力 `[[commands]]`：用户对选中的素材运行清单里声明的命令。清单里写了 `batch` 的，选得多时宿主分批调，
    /// 每次最多交这么多个；声明了 `[[commands.params]]` 的，用户运行前填的值用 [`arg`] 读（接口 0.8 起）。
    /// 导出命令（清单里 `export = true`，接口 0.8 起）生成的文件（[`new_file`]）存到用户选的文件夹，不导入素材库，补丁不用；
    /// 一个文件也没给时 `message` 当成原因告诉用户
    fn run_command(command: &str, _assets: Vec<Asset>) -> Result<CommandResult, String> {
        Err(unknown_command(command))
    }

    /// 能力 `[[commands]]`（接口 0.17 起，清单里命令写了 `estimate = true`）：估一估跑完以后每个素材大概多大（[`SizeEstimate`]）。
    /// 用户在运行前的窗口里填参数时宿主来问，参数照样用 [`arg`] 读（读到的是窗口里现在的值），换了参数再问一遍，
    /// 显示成「约 … 」。要比 [`Plugin::run_command`] 快得多，不用很准：比如只处理一部分像素、按面积放大。
    /// 分批和 `run_command` 一样；没给的素材当成估不出来
    fn estimate_command(command: &str, _assets: Vec<Asset>) -> Result<Vec<SizeEstimate>, String> {
        Err(unknown_command(command))
    }

    /// 能力 `[analyzer]`（接口 0.3 起）：SOOTY 空闲时把素材一个个交给插件分析，结果用补丁写回（一般写清单里声明的字段）。
    /// 分析过的宿主会记下来，原文件变了、清单里的 `version` 变了才再分析。每个素材最多 2 分钟
    fn analyze(_asset: Asset) -> Analysis {
        Analysis::Skip(tr("这个插件没有后台分析", "This plugin doesn't analyze items").into())
    }

    /// 能力 `[[panels]]`（接口 0.3 起）：详情面板显示清单里声明的面板时调用，返回要显示的内容。最多 15 秒
    fn render_panel(panel: &str, _asset: Asset) -> Result<PanelContent, String> {
        Err(unknown_panel(panel))
    }

    /// 能力 `[preview]`（接口 0.5 起）：清单里声明的格式的文件怎么预览。插件只给数据，预览和缩略图都由宿主画；
    /// 分页的文档返回每页的大小（[`Preview::Pages`]），宿主再用 [`render_page`](Plugin::render_page) 一页页要图；
    /// 动画（接口 0.6 起）返回画面大小和每帧多长（[`Preview::Animation`]，用 [`animation`] 建），宿主再用
    /// [`render_frame`](Plugin::render_frame) 一帧帧要图，自己负责播放；
    /// 表格（接口 0.6 起）返回有哪些工作表（[`Preview::Sheets`]，用 [`sheet`] 构造），宿主再用
    /// [`read_cells`](Plugin::read_cells) 一块块读单元格；
    /// 图片（接口 0.6 起，PSD 这类宿主自己不会解的格式）返回原图多大（[`Preview::Image`]，用 [`image_info`] 建），宿主再用
    /// [`render_image`](Plugin::render_image) 按显示的大小要图；一个文件里有好几张图的（接口 1.1 起）用 [`image_pictures`] 建，
    /// 宿主用 [`render_picture`](Plugin::render_picture) 要图；
    /// 字体（接口 0.6 起）返回文件里有哪几款字体（[`Preview::Font`]，用 [`font_face`] 构造），宿主再用
    /// [`render_text`](Plugin::render_text) 要画好的字；
    /// 长页（接口 0.9 起，存下来的网页这类）返回一张很长的图从上到下切成的段（[`Preview::LongPage`]，每段用 [`page`] 建，宽都一样），
    /// 宿主再用 [`render_segment`](Plugin::render_segment) 按段要图；
    /// 书（接口 0.29 起，EPUB 这类）返回书名、目录、有几章和插图（[`Preview::Book`]，用 [`book`] 建），宿主再用
    /// [`read_chapter`](Plugin::read_chapter) 按章要段落、自己排版，用 [`read_book_image`](Plugin::read_book_image) 要书里的图。
    /// 这个文件不归你管就返回 [`Preview::Pass`]。最多 15 秒
    fn open_preview(_file: &File, _ext: &str) -> Result<Preview, String> {
        Ok(Preview::Pass)
    }

    /// 能力 `[preview]`（接口 0.5 起）：把分页文档的第 `page` 页（从 0 开始）画成图，长边不超过 `max_size`，底色自己画。
    /// 同一个文件会一页页连着要：解析好的文档可以留在 `thread_local!` 里，用 [`fingerprint`] 认出是不是同一个文件。最多 15 秒
    fn render_page(_file: &File, _ext: &str, _page: u32, _max_size: u32) -> Result<Image, String> {
        Err(tr("这个插件不预览文件", "This plugin doesn't preview files").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：分页文档的目录、页码（[`Document`]），打开以后宿主在后台要一次。没有就照默认的给空的。最多 15 秒
    fn read_document(_file: &File, _ext: &str) -> Result<Document, String> {
        Ok(Document { toc: Vec::new(), labels: Vec::new(), rtl: false })
    }

    /// 能力 `[preview]`（接口 1.1 起）：分页文档第 `page` 页（从 0 开始）上的字、链接、图，用到的字体和颜色（[`PageContent`]，
    /// 用 [`page_content`] 建）。字按画的先后一段段给，不用补空格、换行，也不用管分栏，宿主照位置连。找字、选字、复制、点链接都靠它。
    /// 在整份里找字时几百页连着要，所以要快。最多 15 秒
    fn read_page(_file: &File, _ext: &str, _page: u32) -> Result<PageContent, String> {
        Ok(page_content())
    }

    /// 能力 `[preview]`（接口 1.1 起）：只画第 `page` 页的一块，这一块的长边画成 `max_size` 个像素，别的和
    /// [`render_page`](Plugin::render_page) 一样。放大以后宿主一块块要看得见的地方。默认报错，宿主就改用 `render_page` 整页地要，
    /// 放得很大会糊。最多 15 秒
    fn render_page_area(_file: &File, _ext: &str, _page: u32, _area: PageArea, _max_size: u32) -> Result<Image, String> {
        Err(tr("这个插件不单独画一块", "This plugin doesn't draw parts of a page").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：页上的一张图（[`PageImage::id`]）。文件里存着的是 JPEG、PNG、WebP 就原样给
    /// （[`TextureData::Encoded`]），`max_size` 不用管；别的解成像素给（[`TextureData::Rgba`]），长边不超过 `max_size`。
    /// `max_size` 是 0 的是用户要把它存成素材：文件里存着什么就原样给什么（GIF、TIFF、HEIC、AVIF、SVG、PDF 也行），
    /// 没有现成的才给原图那么大的像素。最多 15 秒
    fn read_page_image(_file: &File, _ext: &str, _id: &str, _max_size: u32) -> Result<TextureData, String> {
        Err(tr("这个插件不取文档里的图", "This plugin doesn't extract images").into())
    }

    /// 能力 `[preview]`（接口 0.9 起）：长页的第 `segment` 段（从 0 开始）的图。存着的是 JPEG、PNG、WebP 就原样给
    /// （[`TextureData::Encoded`]），宿主来解、来缩，`max_size` 不用管；别的解成像素给（[`TextureData::Rgba`]），长边不要比 `max_size` 大。
    /// 同一个文件会一段段连着要：读好的索引留在 `thread_local!` 里，用 [`fingerprint`] 认出是不是同一个文件。最多 15 秒
    fn render_segment(_file: &File, _ext: &str, _segment: u32, _max_size: u32) -> Result<TextureData, String> {
        Err(tr("这个插件不预览长页", "This plugin doesn't preview long pages").into())
    }

    /// 能力 `[preview]`（接口 0.29 起）：书的第 `chapter` 章（从 0 开始）的正文，一段一个（[`BookBlock`]，用 [`book_block`] 建）。
    /// 只给结构和字，字体、字号、颜色、边距由用户挑，书里的 CSS 不用管。同一个文件会一章章连着要：
    /// 解析好的书留在 `thread_local!` 里，用 [`fingerprint`] 认出是不是同一个文件。最多 15 秒
    fn read_chapter(_file: &File, _ext: &str, _chapter: u32) -> Result<Vec<BookBlock>, String> {
        Err(tr("这个插件不预览书", "This plugin doesn't preview books").into())
    }

    /// 能力 `[preview]`（接口 0.29 起）：书里的一张图（[`BookImage::src`]、[`Book::cover`]）。JPEG、PNG、WebP、GIF 原样给
    /// （[`TextureData::Encoded`]），宿主来解、来缩；SVG 这类画成像素给（[`TextureData::Rgba`]），长边不要比 `max_size` 大。最多 15 秒
    fn read_book_image(_file: &File, _ext: &str, _src: &str, _max_size: u32) -> Result<TextureData, String> {
        Err(tr("这个插件不预览书", "This plugin doesn't preview books").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：把浮在格子上面的第 `object` 样东西（[`Sheet::objects`]，从 0 开始）画成图，长边不超过 `max_size`，
    /// 没画到的地方透明。图片存着的是 JPEG、PNG、WebP 就原样给（[`TextureData::Encoded`]）。最多 15 秒
    fn render_sheet_object(_file: &File, _ext: &str, _sheet: u32, _object: u32, _max_size: u32) -> Result<TextureData, String> {
        Err(tr("这个插件不画图表和图片", "This plugin doesn't draw charts or pictures").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：成列地读一大块格子的字和数，一列一个（[`ColumnData`]，用 [`column_data`] 建），不带样式。
    /// 后面全是空的几行、几列能不给。整张表里找字、排序、筛选、算合计时用，一次最多 100 万格。
    /// 默认照 [`read_cells`](Plugin::read_cells) 一块块读出来再拼，格子多的表自己写一个快得多。最多 15 秒
    fn read_columns(file: &File, ext: &str, sheet: u32, range: CellRange) -> Result<Vec<ColumnData>, String> {
        let mut out: Vec<ColumnData> = (0..range.columns).map(|_| column_data()).collect();
        // read-cells 一次最多 4096 格
        let rows = (4096 / range.columns.clamp(1, 4096)).max(1);
        let columns = range.columns.min(4096);
        for column in (0..range.columns).step_by(columns.max(1) as usize) {
            for row in (0..range.rows).step_by(rows as usize) {
                let part = CellRange {
                    row: range.row + row,
                    column: range.column + column,
                    rows: rows.min(range.rows - row),
                    columns: columns.min(range.columns - column),
                };
                let cells = Self::read_cells(file, ext, sheet, part)?;
                for (r, line) in cells.iter().take(part.rows as usize).enumerate() {
                    for (c, cell) in line.iter().take(part.columns as usize).enumerate().filter(|(_, c)| !c.text.is_empty()) {
                        let out = &mut out[column as usize + c];
                        out.pad(row as usize + r);
                        out.push_cell(&cell.text, cell.number, cell.kind);
                    }
                }
            }
        }
        Ok(out)
    }

    /// 能力 `[diagrams]`（接口 1.1 起）：把 Markdown 里清单声明了的语言的代码块画成图（一份 SVG）。源码写错了返回错误，
    /// 按界面语言写、说第几行，宿主显示源码和这句话。最多 5 秒
    fn draw_diagram(request: DiagramRequest) -> Result<Diagram, String> {
        Err(tr(format!("画不了 {}", request.language), format!("Can't draw {}", request.language)))
    }

    /// 能力 `[[looks]]`（接口 1.2 起）：清单里的这一种滤镜（`look` 是它的 id）怎么画，用 [`film_look`]、[`look_like`] 构造。
    /// 只交配方，画是宿主的事。头一次用到时问一次。最多 5 秒
    ///
    /// ```ignore
    /// Ok(film_look().grain(8.5).halation(0.07))
    /// ```
    fn read_look(look: &str) -> Result<LookRecipe, String> {
        Err(tr(format!("没有「{look}」这种滤镜"), format!("There's no look called {look}")))
    }

    /// 能力 `[[looks]]`（接口 1.2 起）：这一种滤镜的颜色表，用 [`color_table`] 算。不换颜色的给空的（默认就是）。最多 5 秒
    fn look_colors(_look: &str) -> Result<Vec<u8>, String> {
        Ok(vec![])
    }

    /// 能力 `[preview]`（接口 0.6 起）：把动画的第 `frame` 帧（从 0 开始）画成一整张图：前面的帧按格式的规则叠好以后，
    /// 这一帧显示出来的样子，没画到的地方透明，长边不超过 `max_size`。宿主多半从头往后一帧帧要，拖进度条时会跳着要；
    /// 解码器和叠好的画面可以留在 `thread_local!` 里，用 [`fingerprint`] 认出是不是同一个文件。最多 15 秒
    fn render_frame(_file: &File, _ext: &str, _frame: u32, _max_size: u32) -> Result<Image, String> {
        Err(tr("这个插件不预览动画", "This plugin doesn't preview animations").into())
    }

    /// 能力 `[preview]`（接口 0.11 起）：和 [`render_frame`](Plugin::render_frame) 一样，按 `options` 里用户做的调整画（现在只有
    /// 换颜色：把 [`Animation::colors`] 里的 `old` 换成 `new`，渐变、描边里的同一种颜色一起换）。宿主只在用户调整过时调它。
    /// 默认没调整时照 `render_frame` 画，有调整时报错（没列颜色的插件宿主也不会让用户换）。最多 15 秒
    fn render_frame_with(file: &File, ext: &str, frame: u32, max_size: u32, options: FrameOptions) -> Result<Image, String> {
        if options.colors.is_empty() {
            return Self::render_frame(file, ext, frame, max_size);
        }
        Err(tr("这个插件不能换颜色", "This plugin can't change colors").into())
    }

    /// 能力 `[suggest]`（接口 0.6 起）：给交来的素材建议标签（每次最多 16 个）。只给建议，不改素材，用户挑中的才加上。
    /// `known_tags` 是素材库里用得最多的标签（从多到少），尽量用里面的写法。可以打开素材的文件和缩略图，
    /// 用本机 AI（[`image_text_scores`]、[`similar_assets`]）。最多 2 分钟（要联网的插件 5 分钟）
    fn suggest_tags(_assets: Vec<Asset>, _known_tags: Vec<String>) -> Result<SuggestResult, String> {
        Err(tr("这个插件不建议标签", "This plugin doesn't suggest tags").into())
    }

    /// 能力 `[preview]`（接口 0.6 起）：读表格第 `sheet` 个工作表（按 [`open_preview`](Plugin::open_preview) 给的顺序）里
    /// `range` 那一块单元格，一行一个列表（用 [`Cell::text`]、[`Cell::number`] 这些构造）。行尾的空格子、最后几行全空的可以不给。
    /// 宿主一次最多要 4096 格，同一个文件会一块块连着要：解析好的表格留在 `thread_local!` 里，用 [`fingerprint`] 认出来。最多 15 秒
    fn read_cells(_file: &File, _ext: &str, _sheet: u32, _range: CellRange) -> Result<Vec<Vec<Cell>>, String> {
        Err(tr("这个插件不预览表格", "This plugin doesn't preview spreadsheets").into())
    }

    /// 能力 `[preview]`（接口 0.6 起）：3D 模型从第 `first` 个网格（按 [`open_preview`](Plugin::open_preview) 给的
    /// [`Preview::Model`] 里的顺序）起的 `count` 个网格的数据（用 [`mesh`] 构造），正好 `count` 个。
    /// 宿主按顶点数分批要，一批最多 100 万个顶点；同一个文件会连着要，解析好的模型留在 `thread_local!` 里，用 [`fingerprint`] 认出来。最多 15 秒
    fn read_meshes(_file: &File, _ext: &str, _first: u32, _count: u32) -> Result<Vec<Mesh>, String> {
        Err(tr("这个插件不预览 3D 模型", "This plugin doesn't preview 3D models").into())
    }

    /// 能力 `[preview]`（接口 0.6 起）：3D 模型的第 `texture` 张贴图。PNG、JPEG、WebP 原样给（[`TextureData::Encoded`]），
    /// 宿主来解、来缩；别的格式解成像素给（[`TextureData::Rgba`]），长边不要比 `max_size` 大。
    /// 贴图在文件外面的用 [`open_related`] 打开。最多 15 秒
    fn read_texture(_file: &File, _ext: &str, _texture: u32, _max_size: u32) -> Result<TextureData, String> {
        Err(tr("这个插件不预览 3D 模型", "This plugin doesn't preview 3D models").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：3D 模型从第 `first` 个网格起的 `count` 个网格的别的数据（用 [`mesh_extras`] 构造），正好 `count` 个：
    /// 第二套贴图坐标、骨头、变形。宿主只在用得上时要，分批和 [`read_meshes`](Plugin::read_meshes) 一样。最多 15 秒
    fn read_mesh_extras(_file: &File, _ext: &str, _first: u32, _count: u32) -> Result<Vec<MeshExtras>, String> {
        Err(tr("这个插件不放 3D 模型的动画", "This plugin doesn't play 3D animations").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：3D 模型的第 `clip` 段动画（[`Model::clip`] 加的顺序）怎么动，一条条轨道用 [`model_track`] 构造。
    /// 用户放到这一段才要。最多 15 秒
    fn read_clip(_file: &File, _ext: &str, _clip: u32) -> Result<Vec<ModelTrack>, String> {
        Err(tr("这个插件不放 3D 模型的动画", "This plugin doesn't play 3D animations").into())
    }

    /// 能力 `[preview]`（接口 0.6 起）：把图片 `area` 那一块（None 是整张图，伸出原图的部分不算）缩到长边不超过 `max_size`，
    /// 透明的地方留透明。只缩小不放大：那一块比 `max_size` 小就给原图的像素。缩略图要整张图的 480 像素；
    /// 预览按显示的大小要整张图（最多 4096），放大以后只要看得见的那一块。同一个文件会连着要：
    /// 解析好的文件头留在 `thread_local!` 里，用 [`fingerprint`] 认出来。最多 15 秒
    fn render_image(_file: &File, _ext: &str, _area: Option<ImageArea>, _max_size: u32) -> Result<Image, String> {
        Err(tr("这个插件不预览图片", "This plugin doesn't preview images").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：和 [`render_image`](Plugin::render_image) 一样，画的是第 `picture` 张（从 0 开始，
    /// 按 [`ImageInfo::pictures`]）。一个文件里有好几张图、[`open_preview`](Plugin::open_preview) 给了 `pictures` 的才要写。最多 15 秒
    fn render_picture(_file: &File, _ext: &str, _picture: u32, _area: Option<ImageArea>, _max_size: u32) -> Result<Image, String> {
        Err(tr("这个文件里只有一张图", "This file has only one picture").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：[`render_image`](Plugin::render_image)、[`render_picture`](Plugin::render_picture)
    /// 给的像素照哪份 ICC 颜色配置，原样交文件里的那份，换成屏幕、缩略图要的颜色由宿主来做。`picture` 是第几张（只有一张的是 0），
    /// 每张打开的时候问一次。空的是 sRGB，都是 sRGB 的不用写。只收 RGB 和灰度的配置，CMYK 这类自己换成 sRGB 或者别的 RGB 再交。最多 15 秒
    fn picture_icc(_file: &File, _ext: &str, _picture: u32) -> Result<Vec<u8>, String> {
        Ok(Vec::new())
    }

    /// 能力 `[preview]`（接口 0.6 起）：用 [`Preview::Font`] 里的第 `run.face` 款字体画几段字，结果和 `runs` 一一对应：
    /// 透明底，字是 `run.color` 的颜色（彩色字形照字体自己的颜色），再说清楚排版框在图里的哪里、基线在哪（见 [`TextImage`]）。
    /// 宿主一次最多要 1024 段（字符表一格一段），同一个文件会连着要：解析好的字体留在 `thread_local!` 里，用 [`fingerprint`] 认出来。最多 15 秒
    fn render_text(_file: &File, _ext: &str, _runs: Vec<TextRun>) -> Result<Vec<TextImage>, String> {
        Err(tr("这个插件不预览字体", "This plugin doesn't preview fonts").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：把几行字排好，结果和 `runs` 一一对应：每个字用哪个字形、占多宽（见 [`ShapedText`]）。
    /// 宿主照它折行、算多大放得下，再用 [`glyph_outlines`](Plugin::glyph_outlines) 要轮廓自己画，字才能跟着手变粗变细。
    /// 拖着调的时候一帧要问一次，要快。没写它的字体插件，宿主只用 [`render_text`](Plugin::render_text) 画样张。最多 15 秒
    fn shape_text(_file: &File, _ext: &str, _runs: Vec<ShapeRun>) -> Result<Vec<ShapedText>, String> {
        Err(tr("这个插件不排字", "This plugin doesn't shape text").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：第 `face` 款字体调到 `variations` 这些可变轴的值上，这几个字形的轮廓（用 [`glyph_outline`] 建），
    /// 和 `glyphs` 一一对应，没有的字形、空格给空的。一次最多 4096 个，最多 15 秒
    fn glyph_outlines(_file: &File, _ext: &str, _face: u32, _variations: Vec<(String, f32)>, _glyphs: Vec<u32>) -> Result<Vec<GlyphOutline>, String> {
        Err(tr("这个插件不给字形的轮廓", "This plugin doesn't provide glyph outlines").into())
    }

    /// 能力 `[preview]`（接口 1.1 起）：第 `face` 款字体里没有码位的字形（连字、小型大写、花体这些），每个特性挑一小段字当样子。
    /// 用户翻到字符表、换样子的时候才要。最多 15 秒
    fn list_glyphs(_file: &File, _ext: &str, _face: u32) -> Result<FontGlyphs, String> {
        Err(tr("这个插件不列字形", "This plugin doesn't list glyphs").into())
    }

    /// 能力 `[preview]`（接口 0.28 起）：用户点了「安装」，把这个字体文件转成能装进系统的字体文件，交回整个文件的内容：
    /// TrueType（`.ttf`）、OpenType（`.otf`）或者字体集（`.ttc`），里面的字体和 [`Preview::Font`] 给的一款款对得上。
    /// 文件本来就是这几种的，宿主直接装原文件、不调它，所以只有别的格式（WOFF、WOFF2，或者插件自己认的格式）要写。
    /// 最多 256 MB、2 分钟
    fn font_file(_file: &File, _ext: &str) -> Result<Vec<u8>, String> {
        Err(tr("这个插件不能把字体装到电脑上", "This plugin can't install fonts").into())
    }

    /// 能力 `[text-reader]`（接口 0.7 起）：认这个素材的图里的字，一行一个，从上到下、从左到右排好；认不出字返回空的。
    /// 图用 [`read_image`] 拿（转正过、缩好的），模型用 [`load_model`] 在本机跑。用户在设置里选了这个插件认文字时，
    /// 后台把清单 `[text-reader]` 声明的格式的图一张张交来，结果存进素材，`文字:` 能搜到。最多 2 分钟
    fn read_text(_asset: Asset) -> Result<Vec<TextLine>, String> {
        Err(tr("这个插件不认文字", "This plugin doesn't read text").into())
    }

    /// 能力 `[resolver]`（接口 0.12 起）：认出网页上的视频、图片，交回下载地址（用 [`web_media`]、[`download`] 建），
    /// 文件由宿主下载、导入。用户把清单 `[resolver]` 里写的网址交给 SOOTY 时调它；`page.html` 是用户在浏览器里看到的网页（从浏览器里存的才有），
    /// 有它时先从它里面找。要问网站就用 [`http_get`] 这些（域名要在清单 `[network]` 里）。不归你管的网页返回 [`Resolved::Pass`]。
    /// 内容是网页打开以后才用脚本要来的，在清单 `[resolver]` 的 `globals` 里写上要网页里的哪个变量（接口 0.19 起），
    /// 从浏览器里存时用 [`WebPage::global`] 拿；没有浏览器里的网页就认不出来的（`page.html` 是空的），返回
    /// [`Resolved::Browser`] 和一句为什么，SOOTY 会请用户在浏览器里用扩展存。
    /// 网页是一条帖子时（接口 0.23 起）交回整条帖子：[`Resolved::Post`]，用 [`web_post`] 建。最多 60 秒
    fn resolve(_page: WebPage) -> Result<Resolved, String> {
        Ok(Resolved::Pass)
    }

    /// 能力 `[resolver]`（接口 0.26 起）：用户点了清单 `[[resolver.buttons]]` 放的「存」按钮时，先看一眼这条帖子。`page.url` 是帖子的网址，
    /// `page.html` 是按钮所在的这条帖子在网页上的 HTML（只这一条，不是整页）。不能联网，从 HTML 里读出看得到的（作者、正文、发的时间、
    /// 图的地址和宽高……）交回 [`web_post`]，读不全没关系：SOOTY 马上存一条帖子，图先照宽高（[`WebMedia::size`]）占好位置，
    /// 接着照常调 [`Plugin::resolve`] 补全，补全的为准。同一张图两次交回的下载地址要一样（查询串可以不同）；
    /// 视频这时多半拿不到地址，`source` 写 `MediaSource::Page(帖子的网址)`、[`WebMedia::cover`] 写网页上的封面，SOOTY 照第几个对上。
    /// 读不出来返回 `Ok(None)`，SOOTY 照常调 `resolve`。最多 2 秒
    fn glance(_page: WebPage) -> Result<Option<WebPost>, String> {
        Ok(None)
    }

    /// 工作台（接口 0.13 起，清单 `[[commands]]` 里写了 `studio = true` 的命令）：打开工作台时、交来的素材变了时调用，
    /// 给右边那一栏的参数、时间轴和导出尺寸（见 [`studio`]）。`pieces` 是用户排的顺序。最多 15 秒
    fn studio_setup(command: &str, _pieces: Vec<studio::Piece>) -> Result<studio::Setup, String> {
        Err(unknown_command(command))
    }

    /// 工作台（接口 0.13 起）：把 `pieces` 按现在的参数（用 [`arg`] 读）排成画面：二维的 [`studio::Scene::Canvas`]
    /// 或三维的 [`studio::Scene::Stage`]。预览、每改一下参数、拖完一下、参数的小图、导出的每一帧都会调，要快：只拼数据，
    /// 自己画的图、网格用键交给宿主（[`studio_image`](Plugin::studio_image)、[`studio_mesh`](Plugin::studio_mesh)），宿主会缓存。最多 15 秒
    fn compose(command: &str, _pieces: Vec<studio::Piece>, _frame: studio::Frame) -> Result<studio::Scene, String> {
        Err(unknown_command(command))
    }

    /// 工作台（接口 0.13 起）：[`compose`](Plugin::compose) 里用到、宿主还没有的网格。同一个键宿主只要一次。最多 15 秒
    fn studio_mesh(key: &str) -> Result<Mesh, String> {
        Err(format!("{}: {key}", tr("没有这个网格", "No such mesh")))
    }

    /// 工作台（接口 0.13 起）：[`compose`](Plugin::compose) 里用到、宿主还没有的图（纸纹、花纹这类插件自己画的），
    /// 长边不超过 `max_size`。预览时要得小、导出时要得大，照 `max_size` 画，放大导出也清楚。最多 15 秒
    fn studio_image(key: &str, _max_size: u32) -> Result<Image, String> {
        Err(format!("{}: {key}", tr("没有这张图", "No such image")))
    }
}

/// 把实现了 [`Plugin`] 的类型导出成 SOOTY 插件
#[macro_export]
macro_rules! register_plugin {
    ($t:ty) => {
        const _: () = {
            struct __SootyAdapter;
            impl $crate::Guest for __SootyAdapter {
                fn init() -> ::core::result::Result<(), ::std::string::String> {
                    <$t as $crate::Plugin>::init()
                }
                fn generate_thumbnail(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::Thumbnail, ::std::string::String> {
                    <$t as $crate::Plugin>::generate_thumbnail(file, &ext, max_size)
                }
                fn on_import(
                    assets: ::std::vec::Vec<$crate::Asset>,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::AssetPatch>, ::std::string::String> {
                    <$t as $crate::Plugin>::on_import(assets)
                }
                fn run_command(
                    command: ::std::string::String,
                    assets: ::std::vec::Vec<$crate::Asset>,
                ) -> ::core::result::Result<$crate::CommandResult, ::std::string::String> {
                    <$t as $crate::Plugin>::run_command(&command, assets)
                }
                fn estimate_command(
                    command: ::std::string::String,
                    assets: ::std::vec::Vec<$crate::Asset>,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::SizeEstimate>, ::std::string::String> {
                    <$t as $crate::Plugin>::estimate_command(&command, assets)
                }
                fn analyze(asset: $crate::Asset) -> $crate::Analysis {
                    <$t as $crate::Plugin>::analyze(asset)
                }
                fn render_panel(
                    panel: ::std::string::String,
                    asset: $crate::Asset,
                ) -> ::core::result::Result<$crate::PanelContent, ::std::string::String> {
                    <$t as $crate::Plugin>::render_panel(&panel, asset)
                }
                fn open_preview(
                    file: &$crate::File,
                    ext: ::std::string::String,
                ) -> ::core::result::Result<$crate::Preview, ::std::string::String> {
                    <$t as $crate::Plugin>::open_preview(file, &ext)
                }
                fn render_page(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    page: u32,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::Image, ::std::string::String> {
                    <$t as $crate::Plugin>::render_page(file, &ext, page, max_size)
                }
                fn render_frame(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    frame: u32,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::Image, ::std::string::String> {
                    <$t as $crate::Plugin>::render_frame(file, &ext, frame, max_size)
                }
                fn render_frame_with(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    frame: u32,
                    max_size: u32,
                    options: $crate::FrameOptions,
                ) -> ::core::result::Result<$crate::Image, ::std::string::String> {
                    <$t as $crate::Plugin>::render_frame_with(file, &ext, frame, max_size, options)
                }
                fn suggest_tags(
                    assets: ::std::vec::Vec<$crate::Asset>,
                    known_tags: ::std::vec::Vec<::std::string::String>,
                ) -> ::core::result::Result<$crate::SuggestResult, ::std::string::String> {
                    <$t as $crate::Plugin>::suggest_tags(assets, known_tags)
                }
                fn read_cells(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    sheet: u32,
                    range: $crate::CellRange,
                ) -> ::core::result::Result<::std::vec::Vec<::std::vec::Vec<$crate::Cell>>, ::std::string::String> {
                    <$t as $crate::Plugin>::read_cells(file, &ext, sheet, range)
                }
                fn read_meshes(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    first: u32,
                    count: u32,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::Mesh>, ::std::string::String> {
                    <$t as $crate::Plugin>::read_meshes(file, &ext, first, count)
                }
                fn read_texture(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    texture: u32,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::TextureData, ::std::string::String> {
                    <$t as $crate::Plugin>::read_texture(file, &ext, texture, max_size)
                }
                fn read_mesh_extras(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    first: u32,
                    count: u32,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::MeshExtras>, ::std::string::String> {
                    <$t as $crate::Plugin>::read_mesh_extras(file, &ext, first, count)
                }
                fn read_clip(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    clip: u32,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::ModelTrack>, ::std::string::String> {
                    <$t as $crate::Plugin>::read_clip(file, &ext, clip)
                }
                fn render_image(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    area: ::core::option::Option<$crate::ImageArea>,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::Image, ::std::string::String> {
                    <$t as $crate::Plugin>::render_image(file, &ext, area, max_size)
                }
                fn render_picture(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    picture: u32,
                    area: ::core::option::Option<$crate::ImageArea>,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::Image, ::std::string::String> {
                    <$t as $crate::Plugin>::render_picture(file, &ext, picture, area, max_size)
                }
                fn picture_icc(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    picture: u32,
                ) -> ::core::result::Result<::std::vec::Vec<u8>, ::std::string::String> {
                    <$t as $crate::Plugin>::picture_icc(file, &ext, picture)
                }
                fn render_text(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    runs: ::std::vec::Vec<$crate::TextRun>,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::TextImage>, ::std::string::String> {
                    <$t as $crate::Plugin>::render_text(file, &ext, runs)
                }
                fn shape_text(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    runs: ::std::vec::Vec<$crate::ShapeRun>,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::ShapedText>, ::std::string::String> {
                    <$t as $crate::Plugin>::shape_text(file, &ext, runs)
                }
                fn glyph_outlines(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    face: u32,
                    variations: ::std::vec::Vec<(::std::string::String, f32)>,
                    glyphs: ::std::vec::Vec<u32>,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::GlyphOutline>, ::std::string::String> {
                    <$t as $crate::Plugin>::glyph_outlines(file, &ext, face, variations, glyphs)
                }
                fn list_glyphs(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    face: u32,
                ) -> ::core::result::Result<$crate::FontGlyphs, ::std::string::String> {
                    <$t as $crate::Plugin>::list_glyphs(file, &ext, face)
                }
                fn font_file(file: &$crate::File, ext: ::std::string::String) -> ::core::result::Result<::std::vec::Vec<u8>, ::std::string::String> {
                    <$t as $crate::Plugin>::font_file(file, &ext)
                }
                fn read_text(
                    asset: $crate::Asset,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::TextLine>, ::std::string::String> {
                    <$t as $crate::Plugin>::read_text(asset)
                }
                fn render_segment(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    segment: u32,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::TextureData, ::std::string::String> {
                    <$t as $crate::Plugin>::render_segment(file, &ext, segment, max_size)
                }
                fn read_chapter(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    chapter: u32,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::BookBlock>, ::std::string::String> {
                    <$t as $crate::Plugin>::read_chapter(file, &ext, chapter)
                }
                fn read_book_image(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    src: ::std::string::String,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::TextureData, ::std::string::String> {
                    <$t as $crate::Plugin>::read_book_image(file, &ext, &src, max_size)
                }
                fn read_document(
                    file: &$crate::File,
                    ext: ::std::string::String,
                ) -> ::core::result::Result<$crate::Document, ::std::string::String> {
                    <$t as $crate::Plugin>::read_document(file, &ext)
                }
                fn read_page(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    page: u32,
                ) -> ::core::result::Result<$crate::PageContent, ::std::string::String> {
                    <$t as $crate::Plugin>::read_page(file, &ext, page)
                }
                fn render_page_area(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    page: u32,
                    area: $crate::PageArea,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::Image, ::std::string::String> {
                    <$t as $crate::Plugin>::render_page_area(file, &ext, page, area, max_size)
                }
                fn read_page_image(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    id: ::std::string::String,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::TextureData, ::std::string::String> {
                    <$t as $crate::Plugin>::read_page_image(file, &ext, &id, max_size)
                }
                fn render_sheet_object(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    sheet: u32,
                    object: u32,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::TextureData, ::std::string::String> {
                    <$t as $crate::Plugin>::render_sheet_object(file, &ext, sheet, object, max_size)
                }
                fn read_columns(
                    file: &$crate::File,
                    ext: ::std::string::String,
                    sheet: u32,
                    range: $crate::CellRange,
                ) -> ::core::result::Result<::std::vec::Vec<$crate::ColumnData>, ::std::string::String> {
                    <$t as $crate::Plugin>::read_columns(file, &ext, sheet, range)
                }
                fn draw_diagram(request: $crate::DiagramRequest) -> ::core::result::Result<$crate::Diagram, ::std::string::String> {
                    <$t as $crate::Plugin>::draw_diagram(request)
                }
                fn read_look(look: ::std::string::String) -> ::core::result::Result<$crate::LookRecipe, ::std::string::String> {
                    <$t as $crate::Plugin>::read_look(&look)
                }
                fn look_colors(look: ::std::string::String) -> ::core::result::Result<::std::vec::Vec<u8>, ::std::string::String> {
                    <$t as $crate::Plugin>::look_colors(&look)
                }
                fn resolve(page: $crate::WebPage) -> ::core::result::Result<$crate::Resolved, ::std::string::String> {
                    <$t as $crate::Plugin>::resolve(page)
                }
                fn glance(page: $crate::WebPage) -> ::core::result::Result<::core::option::Option<$crate::WebPost>, ::std::string::String> {
                    <$t as $crate::Plugin>::glance(page)
                }
                fn studio_setup(
                    command: ::std::string::String,
                    pieces: ::std::vec::Vec<$crate::studio::Piece>,
                ) -> ::core::result::Result<$crate::studio::Setup, ::std::string::String> {
                    <$t as $crate::Plugin>::studio_setup(&command, pieces)
                }
                fn compose(
                    command: ::std::string::String,
                    pieces: ::std::vec::Vec<$crate::studio::Piece>,
                    frame: $crate::studio::Frame,
                ) -> ::core::result::Result<$crate::studio::Scene, ::std::string::String> {
                    <$t as $crate::Plugin>::compose(&command, pieces, frame)
                }
                fn studio_mesh(key: ::std::string::String) -> ::core::result::Result<$crate::Mesh, ::std::string::String> {
                    <$t as $crate::Plugin>::studio_mesh(&key)
                }
                fn studio_image(
                    key: ::std::string::String,
                    max_size: u32,
                ) -> ::core::result::Result<$crate::Image, ::std::string::String> {
                    <$t as $crate::Plugin>::studio_image(&key, max_size)
                }
            }
            $crate::bindings::__export_sooty_plugin!(__SootyAdapter with_types_in $crate::bindings);
        };
    };
}

/// SOOTY 界面现在的语言，比如 "zh-CN"、"en"。宿主在插件实例启动时用环境变量 `SOOTY_LOCALE` 告诉插件；
/// 用户换了语言，宿主会换新的实例，所以下一次调用拿到的就是新语言。旧版 SOOTY 不告诉插件，返回 None
pub fn locale() -> Option<String> {
    std::env::var("SOOTY_LOCALE").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// 界面是不是中文。旧版 SOOTY 不告诉插件语言，那时候界面只有中文，也算中文
pub fn is_chinese() -> bool {
    locale().is_none_or(|l| l.to_ascii_lowercase().starts_with("zh"))
}

/// 按界面语言二选一：`tr("没有照片", "No photos")`。要分单复数的用 [`plural`]，复杂的直接写 `if is_chinese() { … } else { … }`
pub fn tr<T>(zh: T, en: T) -> T {
    if is_chinese() { zh } else { en }
}

/// 英文的「数字 + 名词」，按单复数选：`plural(1, "image", "images")` 是 "1 image"，`plural(3, …)` 是 "3 images"
pub fn plural(n: usize, one: &str, other: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { other })
}

/// 「未知命令 xxx」：清单里声明了、代码里没处理的命令
pub fn unknown_command(command: &str) -> String {
    tr(format!("未知命令 {command}"), format!("Unknown command {command}"))
}

/// 「未知面板 xxx」：清单里声明了、代码里没处理的面板
pub fn unknown_panel(panel: &str) -> String {
    tr(format!("未知面板 {panel}"), format!("Unknown panel {panel}"))
}

/// 读完整个文件。要的是文字的用 `file.text(0)`（接口 1.1 起）：什么编码 SOOTY 认好了，交来的是 UTF-8
pub fn read_all(file: &File) -> Result<Vec<u8>, String> {
    let size = file.size();
    let mut out = Vec::with_capacity(size as usize);
    while (out.len() as u64) < size {
        let chunk = file.read(out.len() as u64, 4 << 20)?;
        if chunk.is_empty() {
            break;
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

/// 认文件用的指纹：文件大小加上开头、结尾各 64 KB 的哈希。预览一页页要图时，用它认出是不是上次解析过的那个文件。
/// 只读两小块，大文件也很快；两个文件大小一样、开头结尾也一样的情况可以不管
pub fn fingerprint(file: &File) -> Result<u64, String> {
    const PART: u64 = 64 << 10;
    let size = file.size();
    // FNV-1a
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: &[u8]| {
        for &x in b {
            h = (h ^ x as u64).wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(&size.to_le_bytes());
    eat(&file.read(0, PART as u32)?);
    if size > PART {
        eat(&file.read(size.saturating_sub(PART).max(PART), PART as u32)?);
    }
    Ok(h)
}

/// 打开素材的文件。只能打开这次交给插件的素材（命令、导入钩子、后台分析、面板里）
pub fn open_asset(id: &str) -> Result<File, String> {
    bindings::sooty::plugin::host::open_asset(id)
}

/// 读出素材的整个文件
pub fn read_asset(id: &str) -> Result<Vec<u8>, String> {
    read_all(&open_asset(id)?)
}

/// 素材的缩略图（JPEG 或 PNG 文件的内容，长边 480 像素左右）。适合发给 AI 接口：小，而且什么格式都有
pub fn asset_thumbnail(id: &str) -> Result<Vec<u8>, String> {
    bindings::sooty::plugin::host::asset_thumbnail(id)
}

/// 打开正在预览的 3D 模型文件旁边的文件（接口 0.6 起）：glTF 的 .bin 和贴图、OBJ 的 .mtl 和贴图这类在文件里用相对路径写的。
/// `path` 用 / 分隔（`\` 也认），不能是绝对路径、不能有 `..`，扩展名要写在清单 `[preview] related` 里。
/// 只在交给插件一个文件的调用里能用（[`Plugin::open_preview`]、[`Plugin::read_meshes`] 这些）。
/// 宿主先找和模型一起导入素材库的那个文件，再去导入时的原文件夹里找；找不到返回错误，缺的贴图不贴就是了
pub fn open_related(path: &str) -> Result<File, String> {
    bindings::sooty::plugin::host::open_related(path)
}

/// 用户在设置里给插件填的值（清单 `[[settings]]` 里声明的）
pub fn setting(id: &str) -> Option<String> {
    bindings::sooty::plugin::host::setting(id)
}

/// 用户运行命令前在表单里填的参数（接口 0.8 起，清单 `[[commands.params]]` 里声明的）：选项是选中的那个的 id，
/// 数字、文字去掉了前后空格。空着没填的是 None。宿主交之前查过：选项一定是清单里的一个，数字在 `min`、`max` 之间。
/// 在 [`Plugin::run_command`] 里有值，[`Plugin::estimate_command`]（接口 0.17 起）里是窗口里现在填的值；工作台（接口 0.13 起）的 [`Plugin::studio_setup`]、[`Plugin::compose`] 里读的是
/// 右边那一栏参数现在的值（用户没动过的是默认值），数字、开关、颜色用 [`studio::arg_f32`] 这几个读方便
pub fn arg(id: &str) -> Option<String> {
    bindings::sooty::plugin::host::arg(id)
}

/// 记一小段字（接口 0.25 起）：同一个插件的几次调用之间共用（实例可能有好几个、随时换新的，全局变量存不住），
/// 比如网站给的临时令牌。只在内存里，关掉 SOOTY、插件更新、停用都会忘；`seconds` 秒以后过期（最多 1 天）。
/// 键最长 64 字节、值最长 4096 字节，长了返回错误；一个插件最多记 64 条，再记忘掉最早记的
pub fn remember(key: &str, value: &str, seconds: u32) -> Result<(), String> {
    bindings::sooty::plugin::host::remember(key, value, seconds)
}

/// 记过的那段字（接口 0.25 起，见 [`remember`]）。没记过、过期了、忘了的是 None
pub fn recall(key: &str) -> Option<String> {
    bindings::sooty::plugin::host::recall(key)
}

/// 忘掉记过的那段字（接口 0.25 起，见 [`remember`]），比如网站说令牌不对了
pub fn forget(key: &str) {
    let _ = remember(key, "", 0);
}

/// 用户给这个文件填的密码（接口 1.1 起）：文件要密码时 [`Plugin::open_preview`] 返回 [`Preview::Password`]（用 [`needs_password`] 建），
/// 宿主问过用户再从头调一遍，这时就读得到。没填过是 None
pub fn password() -> Option<String> {
    bindings::sooty::plugin::host::password()
}

/// 借系统里的一款字体（接口 1.1 起）：文件没带字体、带的字体里没有要写的字时用。大的字体（中日韩）只交回 `request.text` 里那些字，
/// 所以先读一遍要写哪些字再来要。交回来的那款里没有的字，拿剩下的再要一次。这台电脑上一个字都写不出来的是 None
///
/// ```ignore
/// let font = find_system_font(&font_request("SimSun", "没带字体的中文"));
/// ```
pub fn find_system_font(request: &FontRequest) -> Option<SystemFont> {
    bindings::sooty::plugin::host::find_system_font(request)
}

/// 用系统的彩色表情字体画一个表情（接口 1.1 起），字号 `size` 个像素（1–512）。`text` 是一个表情，可以由好几个字符连成（旗子、一家人）。
/// 系统里没有这种字体、没有这个表情、只有黑白样子的是 None，照普通的字画
///
/// ```ignore
/// if let Some(e) = draw_emoji("👨‍👩‍👧", 48) {
///     // 笔在 (x, y)（y 是基线）：图贴在 (x + e.x, y + e.y)，下一个字从 x + e.advance 开始
/// }
/// ```
pub fn draw_emoji(text: &str, size: u32) -> Option<Emoji> {
    bindings::sooty::plugin::host::draw_emoji(text, size)
}

/// 解一张装在文件里的图（接口 1.1 起）：`bytes` 是图片文件的内容（最多 64 MB），看内容认格式，认的和 [`read_image`] 一样，只是没有相机 RAW。
/// 按 EXIF 方向转正过，颜色换成 sRGB，长边缩到不超过 `max_size`（0 是 8192），只缩小不放大。
/// 插件自己解不了的才用它（文档里放的 HEIC、AVIF 照片）：JPEG、PNG 这些自己解更快。
/// 认不出来、坏了的，用户给这个文件填过密码的，返回错误
///
/// ```ignore
/// let photo = decode_image(&heic, 2048)?;
/// ```
pub fn decode_image(bytes: &[u8], max_size: u32) -> Result<Image, String> {
    bindings::sooty::plugin::host::decode_image(bytes, max_size)
}

/// 发 HTTP 请求。清单里要有 `[network]`，用户允许后才能用
pub fn http_fetch(request: HttpRequest) -> Result<HttpResponse, String> {
    bindings::sooty::plugin::host::http_fetch(&request)
}

/// GET 一个网址
pub fn http_get(url: &str, headers: &[(&str, &str)]) -> Result<HttpResponse, String> {
    http_fetch(HttpRequest { method: "GET".into(), url: url.into(), headers: own(headers), body: vec![] })
}

/// POST 一段 JSON
pub fn http_post_json(url: &str, headers: &[(&str, &str)], json: &str) -> Result<HttpResponse, String> {
    let mut h = own(headers);
    h.push(("content-type".into(), "application/json".into()));
    http_fetch(HttpRequest { method: "POST".into(), url: url.into(), headers: h, body: json.as_bytes().to_vec() })
}

fn own(headers: &[(&str, &str)]) -> Vec<(String, String)> {
    headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

impl HttpResponse {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// 本机 AI（接口 0.6 起）：素材的图和每段文字有多相符，结果和 `texts` 一一对应，0–1，0.5 以上算「图里多半有」。
/// 用的是 SOOTY「AI 搜索」的模型（在用户电脑上算，不联网），按这个素材库的图校准过，「图片」这种什么都沾边的词分数低。
/// 中文、英文都行，英文一般更准。只能问这次交给插件的素材；用户没开 AI 搜索、素材还没有缩略图时返回错误
pub fn image_text_scores<S: AsRef<str>>(id: &str, texts: &[S]) -> Result<Vec<f32>, String> {
    let texts: Vec<String> = texts.iter().map(|t| t.as_ref().to_string()).collect();
    bindings::sooty::plugin::host::image_text_scores(id, &texts)
}

/// 本机 AI（接口 0.6 起）：素材库里和这个素材最像的素材（最多 `limit` 个，上限 100），从像到不像。
/// 只给相似度和它们的标签，拿不到它们的 id。规则同 [`image_text_scores`]
pub fn similar_assets(id: &str, limit: u32) -> Result<Vec<SimilarAsset>, String> {
    bindings::sooty::plugin::host::similar_assets(id, limit)
}

/// 本机推理（接口 0.7 起）：加载清单 `[[models]]` 里声明的模型（ONNX），宿主在单独的进程里替插件跑：Mac 上输入定长的
/// 交给 CoreML，别的现在用 CPU。第一次加载要编译，之后是现成的，句柄留在 `thread_local!` 里接着用。用不了（安装包里没带推理、
/// 模型文件对不上）时返回错误
pub fn load_model(id: &str) -> Result<OnnxModel, String> {
    bindings::sooty::plugin::host::load_model(id)
}

/// 素材解好的图（接口 0.7 起）：按 EXIF 方向转正过，长边缩到不超过 `max_size`（0 是 8192），只缩小不放大，RGBA。
/// 宿主用和预览一样的解码（JPEG、PNG、TIFF、WebP、HEIC、相机 RAW 这些），只能读这次交给插件的素材
pub fn read_image(id: &str, max_size: u32) -> Result<Image, String> {
    bindings::sooty::plugin::host::read_image(id, max_size)
}

/// 视频、音频文件里有什么（接口 1.1 起）：封装，每条轨的编码、帧率、码率、色彩、声道，字幕、章节、标签，插件不用自己拆封装。
/// 只能问这次交给插件的素材。`Ok(None)` 是这个文件不是视频、音频，或者坏得打不开；`Err` 是现在问不了
/// （文件不在、解码程序用不了），后台分析里返回 [`Analysis::Retry`]，下次启动再来
pub fn read_media_info(id: &str) -> Result<Option<MediaInfo>, String> {
    bindings::sooty::plugin::host::read_media_info(id)
}

impl MediaInfo {
    /// 文件自己写着的标签，名字小写，比如 `tag("com.apple.quicktime.model")`
    pub fn tag(&self, name: &str) -> Option<&str> {
        self.tags.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

/// 素材在库里转过的方向（接口 1.1 起）：1–8，和 EXIF 的 Orientation 一个写法，1 是没转过。用户转了、方向写不回文件的图
/// （HEIC、WebP、GIF、相机 RAW 这些），原文件不动，SOOTY 看的时候再照它转一下。[`read_image`] 给的已经转好了；
/// 自己用 [`open_asset`] 读原文件来解的，照文件里写的方向转正以后，再照它转一下，才和用户看到的一样。
/// 问过它的素材，宿主当插件交回来的文件都转好了，不再转
pub fn asset_turn(id: &str) -> u8 {
    bindings::sooty::plugin::host::asset_turn(id)
}

impl Tensor {
    pub fn f32(shape: &[usize], data: Vec<f32>) -> Tensor {
        Tensor { shape: dims(shape), data: TensorData::F32(data) }
    }

    pub fn i64(shape: &[usize], data: Vec<i64>) -> Tensor {
        Tensor { shape: dims(shape), data: TensorData::I64(data) }
    }

    pub fn u8(shape: &[usize], data: Vec<u8>) -> Tensor {
        Tensor { shape: dims(shape), data: TensorData::U8(data) }
    }

    pub fn into_f32(self) -> Result<Vec<f32>, String> {
        match self.data {
            TensorData::F32(v) => Ok(v),
            _ => Err(tr("模型的输出不是 f32", "The model output isn't f32").into()),
        }
    }

    pub fn into_i64(self) -> Result<Vec<i64>, String> {
        match self.data {
            TensorData::I64(v) => Ok(v),
            _ => Err(tr("模型的输出不是 i64", "The model output isn't i64").into()),
        }
    }
}

fn dims(shape: &[usize]) -> Vec<u32> {
    shape.iter().map(|&d| d as u32).collect()
}

impl OnnxModel {
    /// 跑一次，按名字要几个输出，结果按 `outputs` 的顺序：`model.call(vec![("x", input)], &["index", "prob"])`
    pub fn call(&self, inputs: Vec<(&str, Tensor)>, outputs: &[&str]) -> Result<Vec<Tensor>, String> {
        let inputs: Vec<(String, Tensor)> = inputs.into_iter().map(|(n, t)| (n.to_string(), t)).collect();
        let names: Vec<String> = outputs.iter().map(|n| n.to_string()).collect();
        let out = self.run(&inputs, &names)?;
        Ok(out.into_iter().map(|(_, t)| t).collect())
    }
}

pub fn log(level: LogLevel, message: &str) {
    bindings::sooty::plugin::host::log(level, message);
}

pub fn info(message: &str) {
    log(LogLevel::Info, message);
}

pub fn warn(message: &str) {
    log(LogLevel::Warn, message);
}

/// 新建一个空补丁，再用链式方法填要改的内容
pub fn patch(id: &str) -> AssetPatch {
    AssetPatch {
        id: id.to_string(),
        add_tags: vec![],
        remove_tags: vec![],
        rating: None,
        name: None,
        annotation: None,
        url: None,
        set_extra: vec![],
        remove_extra: vec![],
        set_regions: vec![],
        remove_regions: vec![],
    }
}

impl AssetPatch {
    pub fn add_tag(mut self, tag: impl Into<String>) -> Self {
        self.add_tags.push(tag.into());
        self
    }
    pub fn remove_tag(mut self, tag: impl Into<String>) -> Self {
        self.remove_tags.push(tag.into());
        self
    }
    pub fn rating(mut self, r: u8) -> Self {
        self.rating = Some(r.min(5));
        self
    }
    pub fn annotation(mut self, s: impl Into<String>) -> Self {
        self.annotation = Some(s.into());
        self
    }
    pub fn extra(mut self, k: impl Into<String>, v: impl Into<String>) -> Self {
        self.set_extra.push((k.into(), v.into()));
        self
    }
    /// 写清单里声明的字段（`[[fields]]` 的 id）
    pub fn field(self, id: impl Into<String>, v: impl ToString) -> Self {
        self.extra(id, v.to_string())
    }
    /// 写坐标字段（`type = "geo"`）：「纬度,经度」，保留 6 位小数（约 0.1 米）。坐标超出范围就不写。
    /// 日期字段写「2024-05-01 10:22:33」（当地时间），时长字段写秒数，用 [`field`](Self::field) 就行
    pub fn field_geo(self, id: impl Into<String>, lat: f64, lon: f64) -> Self {
        if lat.is_finite() && lon.is_finite() && lat.abs() <= 90.0 && lon.abs() <= 180.0 { self.extra(id, format!("{lat:.6},{lon:.6}")) } else { self }
    }
    pub fn remove_extra(mut self, k: impl Into<String>) -> Self {
        self.remove_extra.push(k.into());
        self
    }
    /// 加一个图上的区域（接口 0.4 起），或者换掉 id 一样的那个。新区域用 [`region`] 建
    pub fn set_region(mut self, r: Region) -> Self {
        self.set_regions.push(r);
        self
    }
    /// 删掉一个区域
    pub fn remove_region(mut self, id: impl Into<String>) -> Self {
        self.remove_regions.push(id.into());
        self
    }
    pub fn is_empty(&self) -> bool {
        self.add_tags.is_empty()
            && self.remove_tags.is_empty()
            && self.rating.is_none()
            && self.name.is_none()
            && self.annotation.is_none()
            && self.url.is_none()
            && self.set_extra.is_empty()
            && self.remove_extra.is_empty()
            && self.set_regions.is_empty()
            && self.remove_regions.is_empty()
    }
}

impl Asset {
    /// 读本插件之前写入的键值数据（包括自己的字段）
    pub fn extra(&self, key: &str) -> Option<&str> {
        self.extra.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    /// 读任何插件声明的字段，`key` 是「插件 id:字段 id」
    pub fn field(&self, key: &str) -> Option<&str> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    /// 这个插件（清单里的 id）写的、之后用户没改过的区域。重新识别时换掉这些，用户改过的留着
    pub fn regions_by<'a>(&'a self, plugin_id: &'a str) -> impl Iterator<Item = &'a Region> + 'a {
        self.regions.iter().filter(move |r| r.by == plugin_id)
    }
}

/// 新建一个图上的区域：位置和大小是占图片宽、高的比例（0–1），原点在左上角。
/// id 留空，宿主会生成；要换掉已有的区域就用 [`Region::id`] 填它的 id
///
/// ```ignore
/// let face = region(0.3, 0.2, 0.15, 0.2).tag("人脸").note("置信度 0.93");
/// patch(&asset.id).set_region(face)
/// ```
pub fn region(x: f32, y: f32, w: f32, h: f32) -> Region {
    Region { id: String::new(), x, y, w, h, tags: vec![], note: String::new(), by: String::new() }
}

impl Region {
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }
    /// 换算成像素：(左, 上, 宽, 高)，`width`、`height` 是你手上那张图的大小
    pub fn pixels(&self, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let (fw, fh) = (width as f32, height as f32);
        let px = |v: f32, max: f32| (v * max).round().clamp(0.0, max) as u32;
        (px(self.x, fw), px(self.y, fh), px(self.w, fw), px(self.h, fh))
    }
}

impl Image {
    /// 用 RGBA8 像素（非预乘）构造一张图，长度要是 `width * height * 4`
    pub fn rgba(width: u32, height: u32, rgba: Vec<u8>) -> Image {
        Image { width, height, rgba }
    }
}

/// 一页的大小（[`Preview::Pages`] 里用），PDF 是点（1/72 英寸）
pub fn page(width: f32, height: f32) -> Page {
    Page { width, height }
}

/// 这个文件要密码（接口 1.1 起）：[`Plugin::open_preview`] 里返回它，宿主让用户填。[`password`] 读得到密码、但打不开的，`wrong` 写 true
pub fn needs_password(wrong: bool) -> Preview {
    Preview::Password(PasswordRequest { wrong })
}

/// 要一款常规粗细的字体（[`find_system_font`] 里用，接口 1.1 起）：`name` 照文件里写的，`text` 是要写的字。粗体、斜体这些照字段填
pub fn font_request(name: impl Into<String>, text: impl Into<String>) -> FontRequest {
    FontRequest { name: name.into(), weight: 400, italic: false, serif: false, monospace: false, text: text.into(), language: String::new() }
}

/// 一页上的东西，先是空的（[`Plugin::read_page`] 里用，接口 1.1 起）：用 [`PageContent::push`] 一段段加字，别的照字段填
pub fn page_content() -> PageContent {
    PageContent { text: String::new(), spans: Vec::new(), runs: Vec::new(), fonts: Vec::new(), colors: Vec::new(), images: Vec::new(), links: Vec::new() }
}

impl PageContent {
    /// 加一段字：`run` 用 [`page_run`] 建（`length` 不用填），`spans` 是每个字（`char`）沿着基线从哪到哪，离起点多远。
    /// 少给的字当成没有宽，多给的不要。空的字只有后面换行、换格时才加（空的一段、空的一格）
    pub fn push(&mut self, text: &str, spans: impl IntoIterator<Item = [f32; 2]>, mut run: PageRun) {
        let (mut spans, mut last) = (spans.into_iter(), 0.0);
        run.length = 0;
        for _ in text.chars() {
            let [a, b] = spans.next().unwrap_or([last, last]);
            last = b;
            self.spans.extend([a, b]);
            run.length += 1;
        }
        if run.length > 0 || matches!(run.after, TextBreak::Line | TextBreak::Paragraph | TextBreak::Cell) {
            self.text.push_str(text);
            self.runs.push(run);
        }
    }
}

/// 从 `(x, y)` 往右横着写、`size` 那么大的一段黑字（[`PageContent::push`] 里用，接口 1.1 起），别的照字段改
pub fn page_run(x: f32, y: f32, size: f32) -> PageRun {
    PageRun { length: 0, x, y, dx: 1.0, dy: 0.0, size, font: u32::MAX, color: 0, vertical: false, hidden: false, after: TextBreak::Unknown }
}

/// 空的一列（[`Plugin::read_columns`] 里用，接口 1.1 起），用 [`ColumnData::push`] 一格格往下加
pub fn column_data() -> ColumnData {
    ColumnData { text: String::new(), ends: Vec::new(), numbers: Vec::new(), kinds: Vec::new() }
}

impl ColumnData {
    /// 加一格：显示的字，和它的数（不是数的给 None）。有数的当数字，没有数、有字的当文字；日期、逻辑值、错误用 [`push_cell`](Self::push_cell)
    pub fn push(&mut self, text: &str, number: Option<f64>) {
        let kind = match (number, text) {
            (Some(_), _) => CellKind::Number,
            (None, "") => CellKind::Empty,
            (None, _) => CellKind::Text,
        };
        self.push_cell(text, number, kind);
    }

    /// 加一格，说清楚它是什么类型
    pub fn push_cell(&mut self, text: &str, number: Option<f64>, kind: CellKind) {
        self.text.push_str(text);
        self.ends.push(self.text.len() as u32);
        self.numbers.push(number.unwrap_or(f64::NAN));
        self.kinds.push(kind);
    }

    /// 补上空格子，补到一共 `rows` 格：隔着好多空行才有下一格的，先补到那一行再加。已经有这么多的不动
    ///
    /// ```ignore
    /// for cell in cells {
    ///     column.pad((cell.row - range.row) as usize);
    ///     column.push(&cell.text, cell.number);
    /// }
    /// ```
    pub fn pad(&mut self, rows: usize) {
        if rows > self.ends.len() {
            self.ends.resize(rows, self.text.len() as u32);
            self.numbers.resize(rows, f64::NAN);
            self.kinds.resize(rows, CellKind::Empty);
        }
    }
}

/// 一本书（[`Preview::Book`] 里用，接口 0.29 起）：书名和有几章（每章的名字、大约多少字）。别的（作者、语言、目录、插图、封面）
/// 照字段直接填；一页一张图的书（漫画）不给 `chapters`，给 [`Book::pages`]
///
/// ```ignore
/// let mut b = book("Walden", vec![book_chapter("Economy", 12000), book_chapter("Where I Lived", 5000)]);
/// b.authors = vec!["Henry David Thoreau".into()];
/// b.language = "en".into();
/// Ok(Preview::Book(b))
/// ```
pub fn book(title: impl Into<String>, chapters: Vec<BookChapter>) -> Book {
    Book {
        title: title.into(),
        authors: Vec::new(),
        language: String::new(),
        rtl: false,
        chapters,
        pages: Vec::new(),
        toc: Vec::new(),
        images: Vec::new(),
        cover: String::new(),
        locked: false,
    }
}

/// 书的一章（接口 0.29 起）：章名（可以空着）、大约多少字（中日韩一个字算一个，别的一个词算一个）
pub fn book_chapter(title: impl Into<String>, words: u32) -> BookChapter {
    BookChapter { title: title.into(), words }
}

/// 书里的一处（接口 0.29 起）：第几章、章里的哪个锚点（空的是这一章开头）
pub fn book_place(chapter: u32, anchor: impl Into<String>) -> BookPlace {
    BookPlace { chapter, anchor: anchor.into() }
}

/// 书里的一段（[`Plugin::read_chapter`] 里用，接口 0.29 起），靠头排、不缩进、没有锚点
///
/// ```ignore
/// book_block(BookBlockKind::Heading(1), vec![book_span("第一章")])
/// ```
pub fn book_block(kind: BookBlockKind, spans: Vec<BookSpan>) -> BookBlock {
    BookBlock { kind, spans, align: BookAlign::Start, indent: 0, anchors: Vec::new() }
}

/// 一小段普通的字（接口 0.29 起），用 [`BookSpan::styled`]、[`BookSpan::link`] 加样子和链接
pub fn book_span(text: impl Into<String>) -> BookSpan {
    BookSpan { text: text.into(), style: BookStyle::empty(), link: None, ruby: String::new() }
}

impl BookSpan {
    /// 加上样子（粗体、斜体……）
    pub fn styled(mut self, style: BookStyle) -> Self {
        self.style |= style;
        self
    }
    /// 点了去哪
    pub fn link(mut self, link: BookLink) -> Self {
        self.link = Some(link);
        self
    }
}

/// 一段动画（[`Preview::Animation`] 里用，接口 0.6 起）：画面的宽、高（像素），每帧显示多少毫秒。
/// 默认一直循环、缩略图用第 0 帧，用 [`Animation::loops`]、[`Animation::poster`] 改；矢量动画（接口 0.11 起）
/// 再加上 [`Animation::scalable`]、[`Animation::independent`]、[`Animation::colors`]
///
/// ```ignore
/// Ok(Preview::Animation(animation(480, 270, vec![100; 24]).loops(3)))
/// ```
pub fn animation(width: u32, height: u32, frames: Vec<u32>) -> Animation {
    Animation { width, height, frames, loops: 0, poster: 0, scalable: false, independent: false, colors: Vec::new() }
}

impl Animation {
    /// 一共播几遍，0 是一直循环
    pub fn loops(mut self, n: u32) -> Self {
        self.loops = n;
        self
    }
    /// 缩略图用哪一帧
    pub fn poster(mut self, frame: u32) -> Self {
        self.poster = frame;
        self
    }
    /// 矢量动画（接口 0.11 起），放多大都清楚：宿主按显示的大小要图，`render_frame` 的 `max_size` 可以比画面大
    pub fn scalable(mut self) -> Self {
        self.scalable = true;
        self
    }
    /// 每一帧都能单独画、跳着要也一样快（接口 0.11 起）：宿主会几帧同时要、跳着要
    pub fn independent(mut self) -> Self {
        self.independent = true;
        self
    }
    /// 画面里用到、能换掉的颜色（接口 0.11 起，0xRRGGBB），按在画面里占得多少排（占得多的在前），最多 64 种。宿主让用户换，再调
    /// [`render_frame_with`](Plugin::render_frame_with)
    pub fn colors(mut self, colors: Vec<u32>) -> Self {
        self.colors = colors;
        self
    }
}

/// 一张图有多大（[`Preview::Image`] 里用，接口 0.6 起）：原图的宽、高（像素）。
/// 文件不完整的用 `.truncated()` 加上（接口 1.1 起）
///
/// ```ignore
/// Ok(Preview::Image(image_info(6000, 4000)))
/// ```
pub fn image_info(width: u32, height: u32) -> ImageInfo {
    ImageInfo { width, height, profile: String::new(), pictures: Vec::new(), first: 0, truncated: false }
}

/// 一个文件里有好几张图（[`Preview::Image`] 里用，接口 1.1 起）：图标的各种尺寸、一层层分开存的。按给人看的顺序，每张用 [`picture`] 建，
/// 先看第 `first` 张（从 0 开始）。宿主用 [`render_picture`](Plugin::render_picture) 要图。空的当 0 × 0，宿主不收
///
/// ```ignore
/// Ok(Preview::Image(image_pictures(vec![picture("32 × 32", 32, 32), picture("16 × 16", 16, 16)], 0)))
/// ```
pub fn image_pictures(pictures: Vec<Picture>, first: u32) -> ImageInfo {
    let mut info = image_info(0, 0);
    if let Some(p) = pictures.get(first as usize) {
        (info.width, info.height, info.profile) = (p.width, p.height, p.profile.clone());
    }
    ImageInfo { pictures, first, ..info }
}

impl ImageInfo {
    /// 图带着的颜色配置叫什么（接口 1.1 起），写在详情面板上。不写的照 [`picture_icc`](Plugin::picture_icc) 给的认；
    /// 像素已经换成别的颜色才交出来的（CMYK、16 位的大色域）写上原来那份的名字，如「CMYK」
    pub fn profile(mut self, name: impl Into<String>) -> Self {
        self.profile = name.into();
        self
    }
    /// 文件不完整（接口 1.1 起）：读得出来的照常画，没有的地方留透明
    pub fn truncated(mut self) -> Self {
        self.truncated = true;
        self
    }
}

/// 一个文件里的一张图（[`image_pictures`] 里用，接口 1.1 起）：给人看的名字、宽、高（像素）
pub fn picture(name: impl Into<String>, width: u32, height: u32) -> Picture {
    Picture { name: name.into(), width, height, profile: String::new() }
}

impl Picture {
    /// 图带着的颜色配置叫什么，和 [`ImageInfo::profile`] 一样
    pub fn profile(mut self, name: impl Into<String>) -> Self {
        self.profile = name.into();
        self
    }
}

impl ImageArea {
    /// 和 (0, 0, `width`, `height`) 的交集，没有交集是 None
    pub fn clip(&self, width: u32, height: u32) -> Option<ImageArea> {
        let x1 = (self.x as u64 + self.width as u64).min(width as u64) as u32;
        let y1 = (self.y as u64 + self.height as u64).min(height as u64) as u32;
        (self.x < x1 && self.y < y1).then(|| ImageArea { x: self.x, y: self.y, width: x1 - self.x, height: y1 - self.y })
    }
}

/// 一个工作表（[`Preview::Sheets`] 里用，接口 0.6 起）：名字、从第 1 行、A 列算起一共多少行、多少列。
/// 列宽、冻结的表头、合并的单元格用 `.widths(…)`、`.freeze(…)`、`.merge(…)` 加上
pub fn sheet(name: impl Into<String>, rows: u32, columns: u32) -> Sheet {
    Sheet {
        name: name.into(),
        rows,
        columns,
        column_widths: vec![],
        frozen_rows: 0,
        frozen_columns: 0,
        merged: vec![],
        row_heights: vec![],
        default_row_height: 0.0,
        hidden_rows: vec![],
        hidden_columns: vec![],
        no_grid: false,
        objects: vec![],
        tables: vec![],
        truncated: false,
    }
}

impl Sheet {
    /// 列宽，单位是字符（能并排放下几个「0」，和 Excel 的列宽一样），从 A 列起。不是正数的用默认宽度
    pub fn widths(mut self, widths: impl IntoIterator<Item = f32>) -> Self {
        self.column_widths = widths.into_iter().collect();
        self
    }

    /// 冻结开头几行、几列（表头），滚动时不动
    pub fn freeze(mut self, rows: u32, columns: u32) -> Self {
        self.frozen_rows = rows;
        self.frozen_columns = columns;
        self
    }

    /// 合并一块单元格
    pub fn merge(mut self, r: CellRange) -> Self {
        self.merged.push(r);
        self
    }

    /// 加一块能排序、筛选的（接口 1.1 起）：第一行是表头，下面都是数据，合计、备注这些别算进来
    pub fn table(mut self, r: CellRange) -> Self {
        self.tables.push(r);
        self
    }
}

/// 一块单元格：从第 `row` 行、第 `column` 列开始（都从 0 算），往下 `rows` 行、往右 `columns` 列
pub fn cells(row: u32, column: u32, rows: u32, columns: u32) -> CellRange {
    CellRange { row, column, rows, columns }
}

impl CellRange {
    pub fn contains(&self, row: u32, column: u32) -> bool {
        row >= self.row && row - self.row < self.rows && column >= self.column && column - self.column < self.columns
    }
}

impl Cell {
    fn of(kind: CellKind, text: impl Into<String>) -> Cell {
        Cell { text: text.into(), kind, formula: String::new(), style: None, number: None, bar: None, icon: None, link: String::new(), note: String::new(), runs: vec![] }
    }

    pub fn empty() -> Cell {
        Cell::of(CellKind::Empty, "")
    }

    /// 文字，靠左
    pub fn text(text: impl Into<String>) -> Cell {
        Cell::of(CellKind::Text, text)
    }

    /// 数字，靠右。`text` 是按格式写好的样子（「12.5%」「1,234.00」）
    pub fn number(text: impl Into<String>) -> Cell {
        Cell::of(CellKind::Number, text)
    }

    /// 日期、时间、时长，靠右
    pub fn date(text: impl Into<String>) -> Cell {
        Cell::of(CellKind::Date, text)
    }

    /// 逻辑值（TRUE、FALSE），居中
    pub fn boolean(text: impl Into<String>) -> Cell {
        Cell::of(CellKind::Boolean, text)
    }

    /// 公式出错了（#DIV/0! 这类），居中
    pub fn error(text: impl Into<String>) -> Cell {
        Cell::of(CellKind::Error, text)
    }

    /// 算出这个值的公式（「=SUM(A1:A3)」），预览里选中这一格时显示
    pub fn formula(mut self, formula: impl Into<String>) -> Self {
        self.formula = formula.into();
        self
    }

    pub fn style(mut self, style: CellStyle) -> Self {
        self.style = Some(style);
        self
    }
}

/// 默认样式，用 `.bold()`、`.fill(0xffff00)` 这些改
pub fn style() -> CellStyle {
    CellStyle {
        bold: false,
        italic: false,
        underline: false,
        strikethrough: false,
        color: None,
        fill: None,
        align: None,
        wrap: false,
        vertical_align: None,
        indent: 0,
        font_size: 0.0,
        borders: None,
        rotation: 0,
        shrink: false,
    }
}

/// 浮在格子上面的一样东西（接口 1.1 起），放进 [`Sheet`] 的 `objects`：左上角在第 `row` 行、第 `column` 列那一格（从 0 算），多宽多高（点）。
/// 离那一格的左边、上边多远，标题，点了去哪，直接写 `dx`、`dy`、`title`、`link`
pub fn sheet_object(kind: SheetObjectKind, row: u32, column: u32, width: f32, height: f32) -> SheetObject {
    SheetObject { kind, row, column, dx: 0.0, dy: 0.0, width, height, title: String::new(), link: String::new() }
}

/// 一格的框线，先都没有（接口 1.1 起）：`CellBorders { top: Some(..), ..cell_borders() }`
pub fn cell_borders() -> CellBorders {
    CellBorders { left: None, right: None, top: None, bottom: None, down: None, up: None }
}

/// 一格里 `length` 个字、默认的样子（接口 1.1 起），放进 [`Cell`] 的 `runs`
pub fn cell_run(length: u32) -> CellRun {
    CellRun { length, bold: false, italic: false, underline: false, strikethrough: false, color: None }
}

impl CellStyle {
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }

    /// 字的颜色 0xRRGGBB
    pub fn color(mut self, rgb: u32) -> Self {
        self.color = Some(rgb);
        self
    }

    /// 底色 0xRRGGBB
    pub fn fill(mut self, rgb: u32) -> Self {
        self.fill = Some(rgb);
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = Some(align);
        self
    }

    /// 和默认样式一样
    pub fn is_plain(&self) -> bool {
        let lines = self.bold || self.italic || self.underline || self.strikethrough || self.wrap || self.shrink;
        let placed = self.align.is_some() || self.vertical_align.is_some() || self.indent > 0 || self.rotation != 0;
        !lines && !placed && self.color.is_none() && self.fill.is_none() && self.font_size == 0.0 && self.borders.is_none()
    }
}

impl Thumbnail {
    /// 用 RGBA8 像素（非预乘）构造缩略图
    pub fn rgba(width: u32, height: u32, rgba: Vec<u8>, source_width: u32, source_height: u32) -> Thumbnail {
        Thumbnail { image: Image { width, height, rgba }, source_width, source_height }
    }
}

/// 生成一个新文件，宿主会把它导入成新素材（导出命令的存到用户选的文件夹）。`name` 要带扩展名
pub fn new_file(name: impl Into<String>, data: Vec<u8>) -> NewFile {
    NewFile { source: None, name: name.into(), data, tags: vec![], annotation: String::new(), extra: vec![] }
}

impl NewFile {
    /// 从哪个素材生成的：新素材放进它所在的文件夹，画布上摆在它旁边
    pub fn from(mut self, source_id: &str) -> Self {
        self.source = Some(source_id.to_string());
        self
    }
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
    pub fn tags<T: Into<String>>(mut self, tags: impl IntoIterator<Item = T>) -> Self {
        self.tags.extend(tags.into_iter().map(Into::into));
        self
    }
    pub fn annotation(mut self, s: impl Into<String>) -> Self {
        self.annotation = s.into();
        self
    }
    pub fn field(mut self, id: impl Into<String>, v: impl ToString) -> Self {
        self.extra.push((id.into(), v.to_string()));
        self
    }
}

/// 把素材 `id` 的原文件换成 `data`（接口 0.10 起，清单里这个命令要写 `replace = true`）。
/// 格式要和原文件一样；宿主留着换下来的文件，这次修改能撤销
pub fn replace_file(id: &str, data: Vec<u8>) -> ReplacedFile {
    ReplacedFile { id: id.to_string(), data }
}

impl SizeEstimate {
    /// 跑完以后大概 `size` 字节
    pub fn new(id: impl Into<String>, size: u64) -> SizeEstimate {
        SizeEstimate { id: id.into(), size, unchanged: false }
    }

    /// 跑了也不会动它（比如已经压不小了），`size` 写原来的大小
    pub fn unchanged(id: impl Into<String>, size: u64) -> SizeEstimate {
        SizeEstimate { id: id.into(), size, unchanged: true }
    }
}

impl CommandResult {
    /// 只改素材
    pub fn patches(patches: Vec<AssetPatch>, message: impl Into<String>) -> CommandResult {
        CommandResult { patches, message: Some(message.into()), new_files: vec![], replaced: vec![] }
    }

    /// 只生成新文件
    pub fn files(new_files: Vec<NewFile>, message: impl Into<String>) -> CommandResult {
        CommandResult { patches: vec![], message: Some(message.into()), new_files, replaced: vec![] }
    }

    /// 只换原文件（接口 0.10 起，见 [`replace_file`]）
    pub fn replaced(replaced: Vec<ReplacedFile>, message: impl Into<String>) -> CommandResult {
        CommandResult { patches: vec![], message: Some(message.into()), new_files: vec![], replaced }
    }
}

/// 网页上的一个素材（接口 0.12 起）：`web_media("标题", "mp4", MediaSource::File(download(url)))`。
/// `name` 不带扩展名，`ext` 是存成的格式（小写、不带点）。画面、声音分开的用 [`MediaSource::Split`]，`ext` 写 mp4；
/// 页上列着、勾上了再认的别的几集用 [`MediaSource::Page`]（接口 0.16 起），`ext` 写空的
pub fn web_media(name: impl Into<String>, ext: impl Into<String>, source: MediaSource) -> WebMedia {
    WebMedia {
        name: name.into(),
        ext: ext.into(),
        source,
        url: String::new(),
        tags: vec![],
        annotation: String::new(),
        extra: vec![],
        cover: None,
        variants: vec![],
        draft: None,
        width: 0,
        height: 0,
        live: None,
    }
}

impl WebMedia {
    /// 素材的来源网址（不写就是交来的网址），短链接这类最好写成网页本来的网址
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
    pub fn tags<T: Into<String>>(mut self, tags: impl IntoIterator<Item = T>) -> Self {
        self.tags.extend(tags.into_iter().map(Into::into));
        self
    }
    pub fn annotation(mut self, s: impl Into<String>) -> Self {
        self.annotation = s.into();
        self
    }
    pub fn field(mut self, id: impl Into<String>, v: impl ToString) -> Self {
        self.extra.push((id.into(), v.to_string()));
        self
    }
    /// 小图（接口 0.14 起）：视频的封面、图片的缩略图，存之前给用户看一眼。不用原图，长边 1000 像素以内就够；图片不给的宿主用它自己
    pub fn cover(mut self, d: Download) -> Self {
        self.cover = Some(d);
        self
    }
    /// 再加一种能挑的清晰度（接口 0.14 起），从好到差一个个加。`label` 给用户看，越短越好（「1080P」「4K」），
    /// `ext`、`source` 和 [`web_media`] 里的写法一样。第一种要和 [`web_media`] 给的那个一样（默认存它），只有一种的不用加
    pub fn variant(mut self, label: impl Into<String>, ext: impl Into<String>, source: MediaSource) -> Self {
        self.variants.push(WebVariant { label: label.into(), ext: ext.into(), source });
        self
    }
    /// 先存的小份（接口 0.25 起）：同一张图的小尺寸、同一个视频清晰度最低的那一档，一个完整的文件，格式和 `ext` 一样、宽高比例和原来的一样。
    /// SOOTY 先下它存进素材库、马上能看，再在后台下原来的那份原地换上去。比例不一样、和原来差不多大的别给
    pub fn draft(mut self, d: Download) -> Self {
        self.draft = Some(d);
        self
    }
    /// 原来那份多宽多高（像素，接口 0.26 起）。还没下下来时 SOOTY 照它的比例先占好位置，[`Plugin::glance`] 交回的图、视频最好都写上
    pub fn size(mut self, width: u32, height: u32) -> Self {
        (self.width, self.height) = (width, height);
        self
    }
    /// 会动的那段（接口 0.27 起）：这张图是实况照片、动态照片这类一张图带一小段视频的，给那段视频（mp4 或 mov，一般几秒）。
    /// SOOTY 把图和它存成一个素材。只有图片能写；[`Plugin::glance`] 里不用给，补全时照 [`Plugin::resolve`] 交回的下
    pub fn live(mut self, d: Download) -> Self {
        self.live = Some(d);
        self
    }
}

/// 要宿主下载的一个文件（接口 0.12 起）。域名要在清单 `[network]` 里
pub fn download(url: impl Into<String>) -> Download {
    Download { url: url.into(), headers: vec![], size: 0 }
}

impl Download {
    /// 下载时带的请求头，比如 `.header("Referer", page_url)`
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }
    /// 文件多大（字节），显示进度用
    pub fn size(mut self, bytes: u64) -> Self {
        self.size = bytes;
        self
    }
}

impl MediaSource {
    /// 画面、声音分开的两个文件，宿主下载完合成一个
    pub fn split(video: Download, audio: Download) -> MediaSource {
        MediaSource::Split(SplitStreams { video, audio })
    }
}

impl WebPage {
    /// 清单 `[resolver]` 的 `globals` 里写的一个网页变量此刻的值（JSON，接口 0.19 起）。`path` 照清单里写的；
    /// 不是从浏览器里存的、网页上没有这个变量的是 `None`
    pub fn global(&self, path: &str) -> Option<&str> {
        self.globals.iter().find(|g| g.path == path).map(|g| g.json.as_str())
    }
}

/// 帖子的作者（接口 0.23 起）：`author("名字").handle("账号").avatar(download(头像))`
pub fn author(name: impl Into<String>) -> WebAuthor {
    WebAuthor { name: name.into(), handle: String::new(), url: String::new(), avatar: None }
}

impl WebAuthor {
    /// 账号，不带 @
    pub fn handle(mut self, handle: impl Into<String>) -> Self {
        self.handle = handle.into();
        self
    }
    /// 主页的网址
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }
    /// 头像，SOOTY 下载、缩小后存进帖子里
    pub fn avatar(mut self, d: Download) -> Self {
        self.avatar = Some(d);
        self
    }
}

impl TextSpan {
    /// 普通的字
    pub fn plain(text: impl Into<String>) -> TextSpan {
        TextSpan { kind: SpanKind::Plain, text: text.into(), link: String::new() }
    }
    /// 链接：`text` 照网页上显示的写（缩短过的就写缩短的），`url` 是它指向的网址
    pub fn link(text: impl Into<String>, url: impl Into<String>) -> TextSpan {
        TextSpan { kind: SpanKind::Link, text: text.into(), link: url.into() }
    }
    /// @ 了谁：`text` 是显示的（`@abc`），`url` 是那人的主页，没有写空的
    pub fn mention(text: impl Into<String>, url: impl Into<String>) -> TextSpan {
        TextSpan { kind: SpanKind::Mention, text: text.into(), link: url.into() }
    }
    /// 话题、标签：`text` 是显示的（`#abc`），`url` 是话题页，没有写空的
    pub fn tag(text: impl Into<String>, url: impl Into<String>) -> TextSpan {
        TextSpan { kind: SpanKind::Tag, text: text.into(), link: url.into() }
    }
    /// 加粗的字（接口 0.24 起）
    pub fn strong(text: impl Into<String>) -> TextSpan {
        TextSpan { kind: SpanKind::Strong, text: text.into(), link: String::new() }
    }
    /// 斜体的字（接口 0.24 起）
    pub fn emphasis(text: impl Into<String>) -> TextSpan {
        TextSpan { kind: SpanKind::Emphasis, text: text.into(), link: String::new() }
    }
}

/// 长文（文章）的一段（接口 0.24 起），加进 [`WebPost::block`]：`web_block(BlockKind::Heading, vec![TextSpan::plain("标题")])`。
/// 图、视频用 [`WebBlock::media`]，分隔线用 [`WebBlock::divider`]
pub fn web_block(kind: BlockKind, text: Vec<TextSpan>) -> WebBlock {
    WebBlock { kind, text, media: 0 }
}

impl WebBlock {
    /// 文中的一张图、一个视频：`index` 是它在帖子的 media 里是第几个（从 0 数起，先用 [`WebPost::media`] 加进去），
    /// `caption` 是图下面的说明，没有写空的
    pub fn media(index: u32, caption: Vec<TextSpan>) -> WebBlock {
        WebBlock { kind: BlockKind::Media, text: caption, media: index }
    }
    /// 分隔线
    pub fn divider() -> WebBlock {
        WebBlock { kind: BlockKind::Divider, text: vec![], media: 0 }
    }
}

/// 一条帖子（接口 0.23 起），交回 [`Resolved::Post`]：`web_post(author("名字")).url(网址).text(正文).media(图)`。
/// 网址不写用交来的网页的网址
pub fn web_post(author: WebAuthor) -> WebPost {
    WebPost {
        url: String::new(),
        site: String::new(),
        author,
        title: String::new(),
        text: vec![],
        blocks: vec![],
        published: String::new(),
        stats: vec![],
        media: vec![],
        quote: None,
        tags: vec![],
        extra: vec![],
    }
}

impl WebPost {
    /// 这条帖子固定的网址（不带跟踪参数、不是短链接），同一条再存 SOOTY 照它认出来
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }
    /// 网站的名字，给人看的（照界面语言写，[`tr`]），不写 SOOTY 写域名
    pub fn site(mut self, site: impl Into<String>) -> Self {
        self.site = site.into();
        self
    }
    /// 标题，短帖子不写
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
    /// 正文，一段段（[`TextSpan`]）按顺序
    pub fn text(mut self, spans: Vec<TextSpan>) -> Self {
        self.text = spans;
        self
    }
    /// 长文（文章）的一段（接口 0.24 起，[`web_block`]），按文章里的顺序一段段加。加了的 SOOTY 照段排整篇，
    /// [`WebPost::text`] 只当摘要用，不写 SOOTY 取开头几段
    pub fn block(mut self, b: WebBlock) -> Self {
        self.blocks.push(b);
        self
    }
    /// 发的时间：ISO 8601，带时区（`2026-01-02T03:04:05Z`）
    pub fn published(mut self, at: impl Into<String>) -> Self {
        self.published = at.into();
        self
    }
    /// 一个数：`reply`、`repost`、`quote`、`like`、`save`、`view`、`share`、`coin`、`danmaku`
    pub fn stat(mut self, key: impl Into<String>, count: u64) -> Self {
        self.stats.push(WebStat { key: key.into(), count });
        self
    }
    /// 一张图、一个视频（[`web_media`]），按帖子里的顺序一个个加
    pub fn media(mut self, m: WebMedia) -> Self {
        self.media.push(m);
        self
    }
    /// 引用的另一条帖子（[`web_quote`]）
    pub fn quote(mut self, q: WebQuote) -> Self {
        self.quote = Some(q);
        self
    }
    /// 加在帖子上的标签
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
    /// 本插件的字段，存在帖子上
    pub fn field(mut self, id: impl Into<String>, v: impl ToString) -> Self {
        self.extra.push((id.into(), v.to_string()));
        self
    }
}

/// 帖子引用的另一条帖子（接口 0.23 起）：`web_quote(网址, author("名字")).text(正文)`
pub fn web_quote(url: impl Into<String>, author: WebAuthor) -> WebQuote {
    WebQuote { url: url.into(), author, title: String::new(), text: vec![], published: String::new(), media: vec![] }
}

impl WebQuote {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
    pub fn text(mut self, spans: Vec<TextSpan>) -> Self {
        self.text = spans;
        self
    }
    /// 写法和 [`WebPost::published`] 一样
    pub fn published(mut self, at: impl Into<String>) -> Self {
        self.published = at.into();
        self
    }
    /// 它的图和视频，SOOTY 一起存
    pub fn media(mut self, m: WebMedia) -> Self {
        self.media.push(m);
        self
    }
}

/// 一个标签建议：`suggestion("猫", 0.8).reason("像的 3 个素材都有")`。`score` 是 0–1 的把握，说不出把握的填 0.5
pub fn suggestion(tag: impl Into<String>, score: f32) -> TagSuggestion {
    TagSuggestion { tag: tag.into(), score, reason: String::new() }
}

impl TagSuggestion {
    /// 为什么建议，给用户看（按界面语言写）
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = reason.into();
        self
    }
}

impl SuggestResult {
    /// 每个素材的建议（素材 id，建议），空的不列
    pub fn new(suggestions: impl IntoIterator<Item = (String, Vec<TagSuggestion>)>) -> SuggestResult {
        SuggestResult {
            suggestions: suggestions.into_iter().filter(|(_, t)| !t.is_empty()).map(|(id, tags)| AssetSuggestions { id, tags }).collect(),
            message: None,
        }
    }

    /// 加一句给用户看的话
    pub fn message(mut self, message: impl Into<String>) -> Self {
        let m = message.into();
        self.message = (!m.is_empty()).then_some(m);
        self
    }
}

impl PanelContent {
    /// 键值表：`PanelContent::table([("采样率", "48 kHz"), ("声道", "立体声")])`
    pub fn table<K: Into<String>, V: Into<String>>(rows: impl IntoIterator<Item = (K, V)>) -> PanelContent {
        PanelContent::Table(rows.into_iter().map(|(k, v)| (k.into(), v.into())).collect())
    }
}

/// 新建一个图表，再用链式方法加数据，最后放进 `PanelContent::Bars` 或 `PanelContent::Lines`：
///
/// ```ignore
/// let c = chart("dB").labels(["0:00", "1:30", "3:00"]).series("响度", values);
/// Ok(PanelContent::Lines(c))
/// ```
pub fn chart(unit: impl Into<String>) -> Chart {
    Chart { series: vec![], labels: vec![], unit: unit.into() }
}

impl Chart {
    /// 柱状图是每根柱子的名字，折线图是横轴上均匀摆开的刻度文字
    pub fn labels<T: Into<String>>(mut self, labels: impl IntoIterator<Item = T>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }
    /// 加一组数，颜色交给宿主配
    pub fn series(mut self, name: impl Into<String>, values: impl IntoIterator<Item = f64>) -> Self {
        self.series.push(Series { name: name.into(), values: values.into_iter().collect(), color: None });
        self
    }
    /// 加一组指定颜色（0xRRGGBB）的数。只在颜色本身有意义时用，比如红、绿、蓝三个通道
    pub fn colored(mut self, name: impl Into<String>, values: impl IntoIterator<Item = f64>, color: u32) -> Self {
        self.series.push(Series { name: name.into(), values: values.into_iter().collect(), color: Some(color) });
        self
    }
}

/// 字体文件里的一款字体（[`Preview::Font`] 里用，接口 0.6 起）：家族名、样式名（按界面语言挑）。默认粗细 400、不是斜体、
/// 缩略图画「Aa」；能显示的字、可变轴、存好的样式、特性、样张用 `.coverage(…)`、`.axis(…)`、`.instance(…)`、`.feature(…)`、`.sample(…)` 加上
///
/// ```ignore
/// let face = font_face("Inter", "Regular").glyphs(2548).coverage(vec![(0x20, 0x7e), (0xa0, 0x17f)])
///     .axis(font_axis("wght", "Weight", 100.0, 400.0, 900.0))
///     .sample("The quick brown fox jumps over the lazy dog");
/// Ok(Preview::Font(vec![face]))
/// ```
pub fn font_face(family: impl Into<String>, style: impl Into<String>) -> FontFace {
    FontFace {
        family: family.into(),
        style: style.into(),
        weight: 400,
        italic: false,
        glyphs: 0,
        coverage: vec![],
        axes: vec![],
        instances: vec![],
        features: vec![],
        samples: vec![],
        specimen: "Aa".into(),
        units: 0,
        ascender: 0.0,
        descender: 0.0,
        cap_height: 0.0,
        x_height: 0.0,
        language: String::new(),
    }
}

impl FontFace {
    /// 粗细 1–1000（400 常规、700 粗体），斜体
    pub fn weight(mut self, weight: u16, italic: bool) -> Self {
        self.weight = weight;
        self.italic = italic;
        self
    }
    /// 一共多少个字形
    pub fn glyphs(mut self, n: u32) -> Self {
        self.glyphs = n;
        self
    }
    /// 能显示的字：一段段（第一个，最后一个）Unicode 码位，从小到大
    pub fn coverage(mut self, ranges: Vec<(u32, u32)>) -> Self {
        self.coverage = ranges;
        self
    }
    /// 加一个可变轴
    pub fn axis(mut self, a: FontAxis) -> Self {
        self.axes.push(a);
        self
    }
    /// 加一种存好的样式：名字和每个轴的值（和轴的顺序一样）
    pub fn instance(mut self, name: impl Into<String>, coordinates: Vec<f32>) -> Self {
        self.instances.push(FontInstance { name: name.into(), coordinates });
        self
    }
    /// 加一个能开关的 OpenType 特性；`name` 是字体自己起的名字，没有就给空的
    pub fn feature(mut self, tag: impl Into<String>, name: impl Into<String>) -> Self {
        self.features.push(FontFeature { tag: tag.into(), name: name.into() });
        self
    }
    /// 加一段样张，宿主默认用第一段
    pub fn sample(mut self, text: impl Into<String>) -> Self {
        self.samples.push(text.into());
        self
    }
    /// 缩略图上画的几个字
    pub fn specimen(mut self, text: impl Into<String>) -> Self {
        self.specimen = text.into();
        self
    }
    /// 1 em 分成多少个字体单位；从基线往上、往下到一行字的顶和底（往下的是负数），1 是一个 em（接口 1.1 起）
    pub fn metrics(mut self, units: u32, ascender: f32, descender: f32) -> Self {
        (self.units, self.ascender, self.descender) = (units, ascender, descender);
        self
    }
    /// 大写字母、小写 x 有多高，1 是一个 em（接口 1.1 起），不知道的给 0
    pub fn heights(mut self, cap: f32, x: f32) -> Self {
        (self.cap_height, self.x_height) = (cap, x);
        self
    }
    /// 中日韩字体是给哪种语言做的：`zh-Hans`、`zh-Hant`、`ja`、`ko`（接口 1.1 起）。别的字体不用说
    pub fn language(mut self, tag: impl Into<String>) -> Self {
        self.language = tag.into();
        self
    }
}

/// 一个字形的轮廓（[`Plugin::glyph_outlines`] 里给，接口 1.1 起）：1 是一个 em，原点在基线上、最左边，y 往上。
/// 照画笔走的顺序一笔笔加，一圈画完收口
///
/// ```ignore
/// let bar = glyph_outline().move_to(0.1, 0.0).line_to(0.2, 0.0).line_to(0.2, 0.7).line_to(0.1, 0.7).close().advance(0.3);
/// ```
pub fn glyph_outline() -> GlyphOutline {
    GlyphOutline { verbs: vec![], points: vec![], colored: false, advance: 0.0 }
}

impl GlyphOutline {
    fn stroke(mut self, verb: u8, points: &[f32]) -> Self {
        self.push(verb, points);
        self
    }
    /// 加一笔：怎么走（0 挪到、1 直线、2 二次曲线、3 三次曲线、4 收口）、要的点（x、y 一对）
    pub fn push(&mut self, verb: u8, points: &[f32]) {
        self.verbs.push(verb);
        self.points.extend_from_slice(points);
    }
    /// 抬笔挪到
    pub fn move_to(self, x: f32, y: f32) -> Self {
        self.stroke(0, &[x, y])
    }
    /// 直线到
    pub fn line_to(self, x: f32, y: f32) -> Self {
        self.stroke(1, &[x, y])
    }
    /// 二次曲线（TrueType 的）：控制点、终点
    pub fn quad_to(self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        self.stroke(2, &[cx, cy, x, y])
    }
    /// 三次曲线（CFF 的）：两个控制点、终点
    pub fn curve_to(self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) -> Self {
        self.stroke(3, &[ax, ay, bx, by, x, y])
    }
    /// 收口，回到这一圈的起点
    pub fn close(self) -> Self {
        self.stroke(4, &[])
    }
    /// 横着排时占多宽
    pub fn advance(mut self, w: f32) -> Self {
        self.advance = w;
        self
    }
    /// 这是彩色字形（表情）：轮廓画不出它的颜色，宿主改用 [`Plugin::render_text`] 画
    pub fn colored(mut self) -> Self {
        self.colored = true;
        self
    }
}

/// 可变字体的一个轴（[`FontFace::axis`] 里用）：标签（wght、wdth……）、字体里写的名字、最小值、默认值、最大值
pub fn font_axis(tag: impl Into<String>, name: impl Into<String>, min: f32, default: f32, max: f32) -> FontAxis {
    FontAxis { tag: tag.into(), name: name.into(), min, default, max, hidden: false }
}

impl FontAxis {
    /// 字体说这个轴不用给用户调
    pub fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }
}

/// 不变换的 4×4 矩阵（按列存），[`Model::instance`] 里用
pub const IDENTITY: [f32; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// 一个 3D 模型（[`Preview::Model`] 里用，接口 0.6 起）：先列出网格，再加材质、贴图、摆放的位置。
/// 坐标按 glTF 的约定：右手系，+Y 朝上，正面朝 +Z；Z 朝上的格式自己转好再给
///
/// ```ignore
/// let m = model(vec![mesh_info("车身", Topology::Triangles, 24, 36).material(0)])
///     .material(material("漆").color(0.8, 0.1, 0.1, 1.0).metallic_roughness(1.0, 0.3))
///     .unit(1.0);
/// Ok(Preview::Model(m))
/// ```
pub fn model(meshes: Vec<MeshInfo>) -> Model {
    Model { meshes, instances: vec![], materials: vec![], textures: vec![], unit: 0.0, nodes: vec![], skins: vec![], clips: vec![], variants: vec![], up: UpAxis::Y }
}

impl Model {
    /// 把第 `mesh` 个网格按 `transform`（4×4，按列存）放一份。一处都没放的话每个网格原样放一份
    pub fn instance(mut self, mesh: u32, transform: [f32; 16]) -> Self {
        self.instances.push(Instance { mesh, transform: transform.to_vec(), node: None, skin: None });
        self
    }
    /// 把第 `mesh` 个网格挂在第 `node` 个节点上（接口 1.1 起）。`transform` 是这个节点没放动画时在场景里的变换
    pub fn instance_on(mut self, mesh: u32, transform: [f32; 16], node: u32) -> Self {
        self.instances.push(Instance { mesh, transform: transform.to_vec(), node: Some(node), skin: None });
        self
    }
    /// 放一份跟着第 `skin` 副骨架动的网格（接口 1.1 起）：位置全由骨头定，自己不用变换
    pub fn skinned_instance(mut self, mesh: u32, node: u32, skin: u32) -> Self {
        self.instances.push(Instance { mesh, transform: IDENTITY.to_vec(), node: Some(node), skin: Some(skin) });
        self
    }
    /// 加一个节点（接口 1.1 起），序号按加的顺序从 0 算。先加上一层的，再加下一层的
    pub fn node(mut self, n: ModelNode) -> Self {
        self.nodes.push(n);
        self
    }
    /// 加一副骨架（接口 1.1 起）：每根骨头是哪个节点、逆绑定矩阵（一根 16 个数，空的是都不变换）
    pub fn skin(mut self, joints: Vec<u32>, inverse_bind: Vec<f32>) -> Self {
        self.skins.push(ModelSkin { joints, inverse_bind });
        self
    }
    /// 加一段动画（接口 1.1 起）：名字、多长（秒）。怎么动在 [`Plugin::read_clip`] 里给
    pub fn clip(mut self, name: impl Into<String>, seconds: f32) -> Self {
        self.clips.push(ModelClip { name: name.into(), seconds });
        self
    }
    /// 加一个款式（接口 1.1 起）。哪个网格换成哪个材质写在 [`MeshInfo::variant`]
    pub fn variant(mut self, name: impl Into<String>) -> Self {
        self.variants.push(name.into());
        self
    }
    /// 文件里原来哪边朝上（接口 1.1 起），坐标还是要转好再给。格式里没写的给 [`UpAxis::Unknown`]，很像躺着的宿主自己扶起来
    pub fn up(mut self, axis: UpAxis) -> Self {
        self.up = axis;
        self
    }
    /// 加一个材质，序号按加的顺序从 0 算
    pub fn material(mut self, m: Material) -> Self {
        self.materials.push(m);
        self
    }
    /// 加一张贴图，序号按加的顺序从 0 算
    pub fn texture(mut self, t: TextureInfo) -> Self {
        self.textures.push(t);
        self
    }
    /// 文件里一个单位是多少米，不知道就别设（0）
    pub fn unit(mut self, meters: f32) -> Self {
        self.unit = meters;
        self
    }
}

/// 一个网格（[`model`] 里用）：叫什么、怎么连、多少个顶点、多少个索引（没有索引填 0），不带材质
pub fn mesh_info(name: impl Into<String>, topology: Topology, vertices: u32, indices: u32) -> MeshInfo {
    MeshInfo { name: name.into(), topology, vertices, indices, material: None, variants: vec![], second_uvs: false, joints: 0, morphs: 0 }
}

impl MeshInfo {
    /// 用第 `index` 个材质
    pub fn material(mut self, index: u32) -> Self {
        self.material = Some(index);
        self
    }
    /// 第 `variant` 个款式时换成第 `material` 个材质（接口 1.1 起）
    pub fn variant(mut self, variant: u32, material: u32) -> Self {
        self.variants.push((variant, material));
        self
    }
    /// 有第二套贴图坐标（接口 1.1 起），在 [`Plugin::read_mesh_extras`] 里给
    pub fn second_uvs(mut self) -> Self {
        self.second_uvs = true;
        self
    }
    /// 每个顶点跟着 `n` 根骨头动（接口 1.1 起），在 [`Plugin::read_mesh_extras`] 里给是哪几根
    pub fn joints(mut self, n: u32) -> Self {
        self.joints = n;
        self
    }
    /// 有 `n` 个变形（接口 1.1 起），在 [`Plugin::read_mesh_extras`] 里给
    pub fn morphs(mut self, n: u32) -> Self {
        self.morphs = n;
        self
    }
}

/// 模型里的一个节点（[`Model::node`] 里用，接口 1.1 起）：名字、上一层是哪个节点（先加的，序号比自己小）。默认不挪、不转、不缩放
pub fn model_node(name: impl Into<String>, parent: Option<u32>) -> ModelNode {
    ModelNode {
        name: name.into(),
        parent,
        translation: (0.0, 0.0, 0.0),
        rotation: (0.0, 0.0, 0.0, 1.0),
        scale: (1.0, 1.0, 1.0),
        matrix: vec![],
        weights: vec![],
    }
}

impl ModelNode {
    /// 相对上一层怎么放：平移、旋转（四元数 x、y、z、w）、缩放
    pub fn place(mut self, translation: [f32; 3], rotation: [f32; 4], scale: [f32; 3]) -> Self {
        self.translation = translation.into();
        self.rotation = rotation.into();
        self.scale = scale.into();
        self
    }
    /// 拆不成平移、旋转、缩放的，直接给矩阵（4×4，按列存）
    pub fn matrix(mut self, m: [f32; 16]) -> Self {
        self.matrix = m.to_vec();
        self
    }
    /// 没放动画时每个变形用多少
    pub fn weights(mut self, w: Vec<f32>) -> Self {
        self.weights = w;
        self
    }
}

/// 动画里的一条轨道（[`Plugin::read_clip`] 里给，接口 1.1 起）：第 `node` 个节点的哪一样、一个个时刻（秒）、每个时刻的值，两个时刻之间匀速过去
pub fn model_track(node: u32, path: TrackPath, times: Vec<f32>, values: Vec<f32>) -> ModelTrack {
    ModelTrack { node, path, interpolation: Interpolation::Linear, times, values }
}

impl ModelTrack {
    /// 两个时刻之间怎么过去
    pub fn interpolation(mut self, i: Interpolation) -> Self {
        self.interpolation = i;
        self
    }
}

/// 网格的别的数据（[`Plugin::read_mesh_extras`] 里给，接口 1.1 起），默认都是空的，有什么填什么
pub fn mesh_extras() -> MeshExtras {
    MeshExtras { uvs: vec![], positions: vec![], normals: vec![], tangents: vec![], joints: vec![], weights: vec![], morphs: vec![] }
}

/// 一个材质：默认白色、不是金属、粗糙度 0.5、不透明、只画正面。glTF 的默认值不一样（金属度、粗糙度都是 1），读 glTF 的自己设
pub fn material(name: impl Into<String>) -> Material {
    Material {
        name: name.into(),
        base_color: (1.0, 1.0, 1.0, 1.0),
        base_color_texture: None,
        metallic: 0.0,
        roughness: 0.5,
        metallic_roughness_texture: None,
        normal_texture: None,
        normal_scale: 1.0,
        occlusion_texture: None,
        occlusion_strength: 1.0,
        emissive: (0.0, 0.0, 0.0),
        emissive_texture: None,
        alpha_mode: AlphaMode::Opaque,
        alpha_cutoff: 0.5,
        double_sided: false,
        unlit: false,
        ior: 0.0,
        dispersion: 0.0,
        specular: None,
        clearcoat: None,
        sheen: None,
        transmission: None,
        volume: None,
        iridescence: None,
        anisotropy: None,
        diffuse_transmission: None,
    }
}

impl Material {
    /// 基础色，线性的 r、g、b、a（0–1）。手上是 sRGB 的颜色先用 [`srgb_to_linear`] 换
    pub fn color(mut self, r: f32, g: f32, b: f32, a: f32) -> Self {
        self.base_color = (r, g, b, a);
        self
    }
    /// 基础色贴图
    pub fn color_texture(mut self, t: TextureRef) -> Self {
        self.base_color_texture = Some(t);
        self
    }
    /// 金属度、粗糙度（0–1）
    pub fn metallic_roughness(mut self, metallic: f32, roughness: f32) -> Self {
        self.metallic = metallic;
        self.roughness = roughness;
        self
    }
    /// 金属度、粗糙度贴图：绿色通道是粗糙度，蓝色通道是金属度
    pub fn metallic_roughness_texture(mut self, t: TextureRef) -> Self {
        self.metallic_roughness_texture = Some(t);
        self
    }
    /// 法线贴图（OpenGL 的习惯，绿色朝上）和强度
    pub fn normal_texture(mut self, t: TextureRef, scale: f32) -> Self {
        self.normal_texture = Some(t);
        self.normal_scale = scale;
        self
    }
    /// 环境光遮蔽贴图（红色通道）和强度
    pub fn occlusion_texture(mut self, t: TextureRef, strength: f32) -> Self {
        self.occlusion_texture = Some(t);
        self.occlusion_strength = strength;
        self
    }
    /// 自发光的颜色（线性，可以大于 1）
    pub fn emissive(mut self, r: f32, g: f32, b: f32) -> Self {
        self.emissive = (r, g, b);
        self
    }
    pub fn emissive_texture(mut self, t: TextureRef) -> Self {
        self.emissive_texture = Some(t);
        self
    }
    /// 半透明
    pub fn blend(mut self) -> Self {
        self.alpha_mode = AlphaMode::Blend;
        self
    }
    /// alpha 小于 `cutoff` 的地方挖掉
    pub fn mask(mut self, cutoff: f32) -> Self {
        self.alpha_mode = AlphaMode::Mask;
        self.alpha_cutoff = cutoff;
        self
    }
    /// 两面都画
    pub fn double_sided(mut self) -> Self {
        self.double_sided = true;
        self
    }
    /// 不受光照
    pub fn unlit(mut self) -> Self {
        self.unlit = true;
        self
    }
    /// 折射率（接口 1.1 起）：水 1.33、玻璃 1.5、钻石 2.42，不设按 1.5
    pub fn ior(mut self, ior: f32) -> Self {
        self.ior = ior;
        self
    }
    /// 色散（接口 1.1 起）：20 除以阿贝数
    pub fn dispersion(mut self, d: f32) -> Self {
        self.dispersion = d;
        self
    }
    /// 不是金属的地方反光多强、什么颜色（接口 1.1 起），用 [`specular`] 构造
    pub fn specular(mut self, s: Specular) -> Self {
        self.specular = Some(s);
        self
    }
    /// 清漆（接口 1.1 起），用 [`clearcoat`] 构造
    pub fn clearcoat(mut self, c: Clearcoat) -> Self {
        self.clearcoat = Some(c);
        self
    }
    /// 绒（接口 1.1 起），用 [`sheen`] 构造
    pub fn sheen(mut self, s: Sheen) -> Self {
        self.sheen = Some(s);
        self
    }
    /// 透光（接口 1.1 起），用 [`transmission`] 构造
    pub fn transmission(mut self, t: Transmission) -> Self {
        self.transmission = Some(t);
        self
    }
    /// 有厚度的（接口 1.1 起），用 [`volume`] 构造
    pub fn volume(mut self, v: Volume) -> Self {
        self.volume = Some(v);
        self
    }
    /// 虹彩（接口 1.1 起），用 [`iridescence`] 构造
    pub fn iridescence(mut self, i: Iridescence) -> Self {
        self.iridescence = Some(i);
        self
    }
    /// 各向异性（接口 1.1 起），用 [`anisotropy`] 构造
    pub fn anisotropy(mut self, a: Anisotropy) -> Self {
        self.anisotropy = Some(a);
        self
    }
    /// 漫透射（接口 1.1 起），用 [`diffuse_transmission`] 构造
    pub fn diffuse_transmission(mut self, d: DiffuseTransmission) -> Self {
        self.diffuse_transmission = Some(d);
        self
    }
}

/// 反光的强弱（0–1）和颜色（[`Material::specular`] 里用，接口 1.1 起）。贴图直接填字段，下面几个都一样
pub fn specular(factor: f32, color: [f32; 3]) -> Specular {
    Specular { factor, texture: None, color: color.into(), color_texture: None }
}

/// 清漆有多少、漆面的粗糙度，都是 0–1（[`Material::clearcoat`] 里用，接口 1.1 起）
pub fn clearcoat(factor: f32, roughness: f32) -> Clearcoat {
    Clearcoat { factor, texture: None, roughness, roughness_texture: None, normal_texture: None, normal_scale: 1.0 }
}

/// 绒的颜色、粗糙度（[`Material::sheen`] 里用，接口 1.1 起）
pub fn sheen(color: [f32; 3], roughness: f32) -> Sheen {
    Sheen { color: color.into(), color_texture: None, roughness, roughness_texture: None }
}

/// 透多少光，0–1（[`Material::transmission`] 里用，接口 1.1 起）
pub fn transmission(factor: f32) -> Transmission {
    Transmission { factor, texture: None }
}

/// 有多厚（[`Material::volume`] 里用，接口 1.1 起），光走多远都不变色。要变色的用 [`Volume::attenuation`]
pub fn volume(thickness: f32) -> Volume {
    Volume { thickness, thickness_texture: None, attenuation_distance: 0.0, attenuation_color: (1.0, 1.0, 1.0) }
}

impl Volume {
    /// 光走 `distance` 远以后变成 `color` 这个颜色
    pub fn attenuation(mut self, distance: f32, color: [f32; 3]) -> Self {
        self.attenuation_distance = distance;
        self.attenuation_color = color.into();
        self
    }
}

/// 虹彩有多少（0–1）、薄膜的折射率、多厚（纳米）（[`Material::iridescence`] 里用，接口 1.1 起）
pub fn iridescence(factor: f32, ior: f32, thickness: f32) -> Iridescence {
    Iridescence { factor, texture: None, ior, thickness_min: 100.0, thickness_max: thickness, thickness_texture: None }
}

/// 高光拉得多长（0–1）、朝哪个方向（弧度）（[`Material::anisotropy`] 里用，接口 1.1 起）
pub fn anisotropy(strength: f32, rotation: f32) -> Anisotropy {
    Anisotropy { strength, rotation, texture: None }
}

/// 背面的光透过来多少（0–1）、什么颜色（[`Material::diffuse_transmission`] 里用，接口 1.1 起）
pub fn diffuse_transmission(factor: f32, color: [f32; 3]) -> DiffuseTransmission {
    DiffuseTransmission { factor, texture: None, color: color.into(), color_texture: None }
}

/// 一张贴图（[`Model::texture`] 里用）：默认两个方向都重复、放大时插值
pub fn texture(name: impl Into<String>) -> TextureInfo {
    TextureInfo { name: name.into(), wrap_u: Wrap::Repeat, wrap_v: Wrap::Repeat, nearest: false }
}

impl TextureInfo {
    pub fn wrap(mut self, u: Wrap, v: Wrap) -> Self {
        self.wrap_u = u;
        self.wrap_v = v;
        self
    }
    /// 放大时不插值（像素风）
    pub fn nearest(mut self) -> Self {
        self.nearest = true;
        self
    }
}

/// 材质里用第 `texture` 张贴图，不变换贴图坐标
pub fn texture_ref(texture: u32) -> TextureRef {
    TextureRef { texture, offset: (0.0, 0.0), scale: (1.0, 1.0), rotation: 0.0, uv_set: 0 }
}

impl TextureRef {
    /// 贴图坐标先缩放、再旋转（弧度，逆时针）、再平移
    pub fn transform(mut self, offset: (f32, f32), scale: (f32, f32), rotation: f32) -> Self {
        self.offset = offset;
        self.scale = scale;
        self.rotation = rotation;
        self
    }
    /// 用第几套贴图坐标（接口 1.1 起）：0 是第一套，1 是第二套（[`MeshInfo::second_uvs`]）
    pub fn uv_set(mut self, set: u32) -> Self {
        self.uv_set = set;
        self
    }
}

/// 胶片一类的滤镜（[`Plugin::read_look`] 里给，接口 1.2 起）：颜色照 [`Plugin::look_colors`] 给的表，别的几样用链式方法加，不加的没有
pub fn film_look() -> LookRecipe {
    look_like("film")
}

/// 照别的画法的滤镜（接口 1.2 起）：`cyanotype` 蓝晒、`wet-plate` 湿版、`halftone` 四色印刷的网点、`riso` 孔版、`copier` 复印、`vhs` 录像带。
/// 它们自己带着颜色，不用给颜色表，也没有别的数
pub fn look_like(kind: impl Into<String>) -> LookRecipe {
    LookRecipe { kind: kind.into(), params: vec![] }
}

impl LookRecipe {
    /// 颗粒多重：彩色负片 4–12，推冲的黑白片 20
    pub fn grain(self, much: f32) -> LookRecipe {
        self.param("grain", much)
    }

    /// 一团颗粒多大，微米，照 36 毫米宽的底片算。不写是 7
    pub fn clump(self, um: f32) -> LookRecipe {
        self.param("clump", um)
    }

    /// 黑白片：颗粒不分颜色，跟着反差放大 `gamma` 倍（2.8–3.1）。颜色还是照颜色表，表里也要是灰的
    pub fn black_white(self, gamma: f32) -> LookRecipe {
        self.param("mono", 1.0).param("gamma", gamma)
    }

    /// 灯边那圈光晕多重：一点点是 0.07，夜里的灯 2.6
    pub fn halation(self, much: f32) -> LookRecipe {
        self.param("halation", much)
    }

    /// 光晕的颜色：贴着灯的一圈、散开的一圈（红、绿、蓝，1 是满的）。不写是红的
    pub fn halation_color(self, near: [f32; 3], far: [f32; 3]) -> LookRecipe {
        let ch = ["r", "g", "b"];
        let near = ch.iter().zip(near).map(|(c, v)| (format!("near.{c}"), v));
        let far = ch.iter().zip(far).map(|(c, v)| (format!("far.{c}"), v));
        near.chain(far).fold(self, |l, (name, v)| l.param(name, v))
    }

    /// 亮处的柔光，0–1
    pub fn bloom(self, much: f32) -> LookRecipe {
        self.param("bloom", much)
    }

    /// 四角多暗，0–0.9
    pub fn vignette(self, much: f32) -> LookRecipe {
        self.param("vignette", much)
    }

    /// 直接写一个数，名字见 `sooty-plugin.wit` 的 `look-recipe`
    pub fn param(mut self, name: impl Into<String>, value: f32) -> LookRecipe {
        self.params.push((name.into(), value));
        self
    }
}

/// 算一张颜色表（[`Plugin::look_colors`] 里给，接口 1.2 起）：一边 `n` 格（2–65，33 就够细），`f` 把一种颜色变成另一种，
/// 里外都是 sRGB，0–1
///
/// ```ignore
/// color_table(33, |[r, g, b]| [r * 1.05, g, b * 0.92])
/// ```
pub fn color_table(n: u32, f: impl Fn([f32; 3]) -> [f32; 3]) -> Vec<u8> {
    let n = n.clamp(2, 65);
    let at = |i: u32| i as f32 / (n - 1) as f32;
    let mut out = Vec::with_capacity((n * n * n * 3) as usize);
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                out.extend(f([at(r), at(g), at(b)]).map(|v| (v * 255.0 + 0.5) as u8));
            }
        }
    }
    out
}

/// 一个网格的数据（[`Plugin::read_meshes`] 里给）：顶点位置，每个顶点 x、y、z。别的数据用链式方法加，不加的宿主自己处理
/// （没有法线按三角形的朝向算，没有颜色是白色，没有切线画的时候算）
pub fn mesh(positions: Vec<f32>) -> Mesh {
    Mesh { positions, normals: vec![], uvs: vec![], colors: vec![], tangents: vec![], indices: vec![] }
}

impl Mesh {
    /// 每个顶点 x、y、z
    pub fn normals(mut self, v: Vec<f32>) -> Self {
        self.normals = v;
        self
    }
    /// 每个顶点 u、v，原点在贴图左上角
    pub fn uvs(mut self, v: Vec<f32>) -> Self {
        self.uvs = v;
        self
    }
    /// 每个顶点 r、g、b、a 四个字节（sRGB）
    pub fn colors(mut self, v: Vec<u8>) -> Self {
        self.colors = v;
        self
    }
    /// 每个顶点 x、y、z、w
    pub fn tangents(mut self, v: Vec<f32>) -> Self {
        self.tangents = v;
        self
    }
    pub fn indices(mut self, v: Vec<u32>) -> Self {
        self.indices = v;
        self
    }
}

/// sRGB 的颜色分量（0–1）换成线性的。材质的颜色要线性的，MTL、FBX 里存的多半是 sRGB
pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// 工作台（接口 0.13 起）：清单 `[[commands]]` 里写了 `studio = true` 的命令打开一个窗口，插件把交来的几张素材（[`Piece`](studio::Piece)）
/// 排成画面，宿主画预览、让用户在预览上直接调、导出。这里是用到的类型和拼画面的小工具。颜色一律是 `0xRRGGBBAA`。
///
/// ```ignore
/// use sooty_plugin_sdk::studio::*;
///
/// fn compose(_: &str, pieces: Vec<Piece>, _frame: Frame) -> Result<Scene, String> {
///     let gap = 24.0;
///     // 散着摆：用户能把一张拖到空处、拖角缩放
///     let mut canvas = Canvas::new(gap + pieces.len() as f32 * (300.0 + gap), 400.0 + gap * 2.0, Fill::Solid(arg_color("bg").unwrap_or(0xF4EFE6FF))).free(true);
///     for (i, p) in pieces.iter().enumerate() {
///         let x = gap + i as f32 * (300.0 + gap);
///         // 拖开的加在排的位置上，缩放绕这一块的中心
///         let place = then(then(translate(-150.0, -200.0), scale(p.scale, p.scale)), translate(x + 150.0 + p.offset_x, gap + 200.0 + p.offset_y));
///         canvas.push(Layer::piece(p.slot, 300.0, 400.0).transform(place).shadow(0.0, 4.0, 12.0, 0x0000002E));
///     }
///     Ok(Scene::Canvas(canvas))
/// }
/// ```
pub mod studio {
    pub use crate::bindings::sooty::plugin::studio::*;

    /// 这段字排好以后多宽、多高（画布的单位），和画出来的一样
    pub fn measure_text(block: &TextBlock) -> (f32, f32) {
        crate::bindings::sooty::plugin::host::measure_text(block)
    }

    /// 文字参数现在的值，没有是空的
    pub fn arg_str(id: &str) -> String {
        super::arg(id).unwrap_or_default()
    }

    /// 滑块参数现在的值
    pub fn arg_f32(id: &str) -> Option<f32> {
        super::arg(id)?.trim().parse().ok()
    }

    /// 小图格子 `id` 里用户自己放的那张图的宽高比（宽 / 高，接口 1.2 起）：贴到屏幕上时照它算取哪一块。没放、旧版宿主是 None
    pub fn own_aspect(id: &str) -> Option<f32> {
        arg_f32(&format!("{id}.aspect")).filter(|a| a.is_finite() && *a > 0.0)
    }

    /// 数字参数刚才的值（接口 1.2 起，先在 [`Setup::trail`] 里写上它）：最近 0.4 秒里的 24 个，头一个是六十分之一秒以前的，越往后越早。
    /// 停着、旧版宿主是空的
    pub fn arg_past(id: &str) -> Vec<f32> {
        let v = super::arg(&format!("{id}.past")).unwrap_or_default();
        v.split(',').map_while(|x| x.trim().parse::<f32>().ok().filter(|x| x.is_finite())).collect()
    }

    /// 开关参数现在的值
    pub fn arg_bool(id: &str) -> bool {
        super::arg(id).is_some_and(|v| v.trim() == "true")
    }

    /// 「换一换」参数现在的随机种子
    pub fn arg_seed(id: &str) -> u64 {
        super::arg(id).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
    }

    /// 拖着转、挪镜头这类两个数的参数现在的值（「1.2,-0.3」）
    pub fn arg_pair(id: &str) -> Option<(f32, f32)> {
        let v = super::arg(id)?;
        let (a, b) = v.split_once(',')?;
        let (a, b) = (a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?);
        (a.is_finite() && b.is_finite()).then_some((a, b))
    }

    /// 一张图的哪一块（[`area`]，接口 0.20 起）现在的框：左、上、右、下。不是四个数、右边不在左边右边、底下不在顶上下面的是 None
    pub fn arg_area(id: &str) -> Option<(f32, f32, f32, f32)> {
        let v: Vec<f32> = super::arg(id)?.split(',').map(|x| x.trim().parse::<f32>().ok().filter(|x| x.is_finite())).collect::<Option<_>>()?;
        match v[..] {
            [x0, y0, x1, y1] if x1 > x0 && y1 > y0 => Some((x0, y0, x1, y1)),
            _ => None,
        }
    }

    /// 颜色参数现在的值（0xRRGGBBAA）。宿主给的是「#RRGGBBAA」，也认「#RRGGBB」
    pub fn arg_color(id: &str) -> Option<u32> {
        parse_color(&super::arg(id)?)
    }

    /// 「#RRGGBBAA」「#RRGGBB」换成 0xRRGGBBAA
    pub fn parse_color(s: &str) -> Option<u32> {
        let h = s.trim().trim_start_matches('#');
        let v = u32::from_str_radix(h, 16).ok()?;
        match h.len() {
            8 => Some(v),
            6 => Some(v << 8 | 0xFF),
            _ => None,
        }
    }

    impl Piece {
        /// 宽高比（宽 / 高），不知道尺寸时当成 1
        pub fn aspect(&self) -> f32 {
            if self.asset.width == 0 || self.asset.height == 0 { 1.0 } else { self.asset.width as f32 / self.asset.height as f32 }
        }

        /// 用户在预览上给这张素材改过的字（[`TextBlock::editable`] 的 key）
        pub fn text(&self, key: &str) -> Option<&str> {
            self.texts.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
        }

        /// 是视频（宿主读得出时长）。接口 0.22 起时间线的长短、帧率可以照它定：[`Piece::fps`]、`duration_ms`
        pub fn is_video(&self) -> bool {
            self.duration_ms.is_some_and(|d| d > 0)
        }
    }

    /// 2×3 的变换：a b c d e f，和 SVG 的 matrix 一样（x' = a·x + c·y + e，y' = b·x + d·y + f）
    pub type Affine = [f32; 6];

    /// 不动
    pub const IDENTITY: Affine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

    pub fn translate(x: f32, y: f32) -> Affine {
        [1.0, 0.0, 0.0, 1.0, x, y]
    }

    pub fn scale(sx: f32, sy: f32) -> Affine {
        [sx, 0.0, 0.0, sy, 0.0, 0.0]
    }

    /// 绕原点转（弧度，顺时针，因为 y 朝下）
    pub fn rotate(rad: f32) -> Affine {
        let (s, c) = rad.sin_cos();
        [c, s, -s, c, 0.0, 0.0]
    }

    /// 绕 (cx, cy) 转
    pub fn rotate_about(rad: f32, cx: f32, cy: f32) -> Affine {
        then(then(translate(-cx, -cy), rotate(rad)), translate(cx, cy))
    }

    /// 先做 first，再做 second
    pub fn then(first: Affine, second: Affine) -> Affine {
        let [a, b, c, d, e, f] = first;
        let [a2, b2, c2, d2, e2, f2] = second;
        [a2 * a + c2 * b, b2 * a + d2 * b, a2 * c + c2 * d, b2 * c + d2 * d, a2 * e + c2 * f + e2, b2 * e + d2 * f + f2]
    }

    impl Canvas {
        /// 一张 width × height 的画面，素材排成格子（拖只能换位置）
        pub fn new(width: f32, height: f32, background: Fill) -> Canvas {
            Canvas { width, height, background, layers: vec![], free: false, seams: vec![], slices: 0 }
        }

        /// 散着摆：用户能把素材拖到空处放下、拖角缩放、转，排的时候加上 [`Piece`] 的 `offset_x`、`offset_y`、`scale`、`turn`
        pub fn free(mut self, free: bool) -> Self {
            self.free = free;
            self
        }

        /// 加一条能拖着改大小的缝（接口 1.3 起），见 [`seam`]
        pub fn seam(mut self, seam: Seam) -> Self {
            self.seams.push(seam);
            self
        }

        /// 导出时从左到右切成一样宽的 `pages` 张（接口 1.3 起），预览上画出切在哪
        pub fn slices(mut self, pages: u32) -> Self {
            self.slices = pages;
            self
        }

        /// 加一层（画在已有的上面），返回它的序号：子层的 [`Layer::parent`] 写它
        pub fn push(&mut self, layer: Layer) -> u32 {
            self.layers.push(layer);
            self.layers.len() as u32 - 1
        }
    }

    impl Layer {
        /// 一层，不变换、不透明、正常混合
        pub fn new(kind: LayerKind) -> Layer {
            Layer { parent: None, kind, transform: vec![], opacity: 1.0, blend: BlendMode::Normal, mask: None, shadows: vec![], slot: None, blur: 0.0, loose: false }
        }

        /// 一张素材铺满 width × height 的框（fit 是 cover，用户调过的裁切宿主照着取），这一层记着是哪张素材
        pub fn piece(slot: u32, width: f32, height: f32) -> Layer {
            Layer::new(LayerKind::Picture(Picture { texture: Texture::Piece(slot), width, height, fit: Fit::Cover })).slot(slot)
        }

        /// 插件自己画的图（[`Plugin::studio_image`](super::Plugin::studio_image) 给）拉满 width × height 的框
        pub fn image(key: impl Into<String>, width: f32, height: f32) -> Layer {
            Layer::new(LayerKind::Picture(Picture { texture: Texture::Image(key.into()), width, height, fit: Fit::Stretch }))
        }

        /// 视频素材在 `at_ms` 那一刻的画面铺满 width × height 的框（接口 0.22 起，fit 是 cover）：截一段、循环、慢放、停在一帧这类，
        /// 照时间线的那一刻放用 [`Layer::piece`] 就行。图片当成 [`Layer::piece`]，这一层也记着是哪张素材
        pub fn clip(slot: u32, at_ms: u32, width: f32, height: f32) -> Layer {
            Layer::new(LayerKind::Picture(Picture { texture: Texture::Clip(Clip { slot, at_ms }), width, height, fit: Fit::Cover })).slot(slot)
        }

        /// 用户在小图格子 `param`（[`swatches`] 的参数 id）里放的自己的图铺满 width × height 的框（接口 0.21 起，fit 是 cover）。
        /// 还没放图时是透明的
        pub fn own(param: impl Into<String>, width: f32, height: f32) -> Layer {
            Layer::new(LayerKind::Picture(Picture { texture: Texture::UserImage(param.into()), width, height, fit: Fit::Cover }))
        }

        /// 宿主现画的底纹（[`shader`]，接口 0.21 起）铺满 width × height 的框，放多大都清楚
        pub fn shader(shader: Shader, width: f32, height: f32) -> Layer {
            Layer::new(LayerKind::Picture(Picture { texture: Texture::Shader(shader), width, height, fit: Fit::Stretch }))
        }

        pub fn text(block: TextBlock) -> Layer {
            Layer::new(LayerKind::Text(block))
        }

        pub fn shape(geometry: Geometry, fill: Fill) -> Layer {
            Layer::new(LayerKind::Shape(Shape { geometry, fill, stroke: None }))
        }

        /// 组：自己不画，子层用 [`parent`](Layer::parent) 指向它
        pub fn group() -> Layer {
            Layer::new(LayerKind::Group)
        }

        /// 放进序号是 `index` 的组里（[`Canvas::push`] 返回的）
        pub fn parent(mut self, index: u32) -> Self {
            self.parent = Some(index);
            self
        }

        pub fn transform(mut self, m: Affine) -> Self {
            self.transform = m.to_vec();
            self
        }

        pub fn opacity(mut self, opacity: f32) -> Self {
            self.opacity = opacity;
            self
        }

        pub fn blend(mut self, blend: BlendMode) -> Self {
            self.blend = blend;
            self
        }

        pub fn mask(mut self, mask: Mask) -> Self {
            self.mask = Some(mask);
            self
        }

        /// 加一条投影（偏移、模糊用画布的单位，不跟着这一层转）
        pub fn shadow(mut self, dx: f32, dy: f32, blur: f32, color: u32) -> Self {
            self.shadows.push(Shadow { dx, dy, blur, color });
            self
        }

        /// 整层糊开（接口 0.21 起）：高斯模糊的半径（和 CSS 的 blur 一样），画布的单位。软的光斑、极光、雾这类用它
        pub fn blur(mut self, radius: f32) -> Self {
            self.blur = radius;
            self
        }

        /// 不算进它所在那组的大小（接口 1.3 起）：影子、伸到外面的小装饰。选中的框、把手照别的层算
        pub fn loose(mut self) -> Self {
            self.loose = true;
            self
        }

        /// 这一层画的是哪张素材
        pub fn slot(mut self, slot: u32) -> Self {
            self.slot = Some(slot);
            self
        }

        /// 形状加一圈描边（不是形状的层不管）
        pub fn stroke(mut self, width: f32, color: u32) -> Self {
            if let LayerKind::Shape(s) = &mut self.kind {
                s.stroke = Some(Stroke { width, color, dash: vec![] });
            }
            self
        }
    }

    /// 三维场景（`Scene::Stage`）：`Stage::new(Camera::perspective((0.0, 80.0, 600.0), (0.0, 0.0, 0.0), 0.5), nodes).exposure(0.2)`。
    /// 没有景深、地面和背景（透明底），光用宿主自带的摄影棚，其余用下面的方法加。以后接口再加字段，这样写的不用改
    impl Stage {
        pub fn new(camera: Camera, nodes: Vec<Node>) -> Stage {
            Stage { camera, lens: None, floor: None, backdrop: Fill::None, scenery: None, env_yaw: 0.0, exposure: 0.0, nodes, rig: None, set: None, handles: vec![], sheets: vec![] }
        }

        /// 景深：对焦在多远（顺着相机看的方向量）、无穷远处糊成的圆的直径占画面高的比例
        pub fn lens(mut self, focus: f32, blur: f32) -> Self {
            self.lens = Some(Lens { focus, blur });
            self
        }

        pub fn floor(mut self, floor: Floor) -> Self {
            self.floor = Some(floor);
            self
        }

        pub fn backdrop(mut self, fill: Fill) -> Self {
            self.backdrop = fill;
            self
        }

        /// 三维的东西后面铺一张二维画面，`blur` 是糊开多少（占画面高的比例，0–1）
        pub fn scenery(mut self, picture: Canvas, blur: f32) -> Self {
            self.scenery = Some(Scenery { picture, blur });
            self
        }

        /// 灯绕竖轴转多少（弧度，从上往下看逆时针）
        pub fn env_yaw(mut self, yaw: f32) -> Self {
            self.env_yaw = yaw;
            self
        }

        /// 每加 1 亮一倍
        pub fn exposure(mut self, stops: f32) -> Self {
            self.exposure = stops;
            self
        }

        /// 自己布光（接口 1.2 起），换掉宿主自带的摄影棚
        pub fn rig(mut self, rig: Rig) -> Self {
            self.rig = Some(rig);
            self
        }

        /// 站在一处布景里（接口 1.2 起），代替 `backdrop`、`scenery`：
        /// `.set(shader("podium").colors(&[0xD9C7BAFF]).param("size", 90.0))`，种类、参数见 PLUGINS.md 的「布景」
        pub fn set(mut self, set: Shader) -> Self {
            self.set = Some(set);
            self
        }

        /// 预览上多一个能拖的把手（接口 1.2 起），改 `param` 这个参数：
        /// `path` 是参数从小到大把手各在哪（参数的数、x、y、z），`along` 是白条朝哪边长，`value` 是这一帧参数的数
        pub fn handle(mut self, param: impl Into<String>, value: f32, along: (f32, f32, f32), path: Vec<(f32, f32, f32, f32)>) -> Self {
            self.handles.push(Handle { param: param.into(), value, along, path });
            self
        }

        /// 把一张二维画面带进场景里（接口 1.3 起），贴在屏幕上：第一张是 `Texture::Sheet(0)`，第二张是 `Texture::Sheet(1)`……
        pub fn sheet(mut self, canvas: Canvas) -> Self {
            self.sheets.push(canvas);
            self
        }
    }

    impl Camera {
        /// 站在 `eye` 看着 `target`，竖直方向的视角 `fov_y`（弧度）
        pub fn perspective(eye: (f32, f32, f32), target: (f32, f32, f32), fov_y: f32) -> Camera {
            Camera { eye, target, fov_y, ortho_height: 0.0, roll: 0.0 }
        }

        /// 正交相机（没有近大远小），画面高 `height`
        pub fn ortho(eye: (f32, f32, f32), target: (f32, f32, f32), height: f32) -> Camera {
            Camera { eye, target, fov_y: 0.0, ortho_height: height, roll: 0.0 }
        }

        /// 绕着看的方向转多少（弧度，接口 1.2 起），正的是相机顺时针歪
        pub fn roll(mut self, roll: f32) -> Self {
            self.roll = roll;
            self
        }
    }

    impl Floor {
        /// 在 `height` 高的地面，灯在 `light` 那个方向：主光的影子 0.3、四周的影子 0.4 重，边不软不硬，没有倒影
        pub fn new(height: f32, light: (f32, f32, f32)) -> Floor {
            Floor { height, opacity: 1.0, light, light_size: 0.3, key: 0.3, ambient: 0.4, ambient_size: 0.8, reflection: None }
        }

        /// 影子整个淡掉多少（1 是不淡）
        pub fn opacity(mut self, opacity: f32) -> Self {
            self.opacity = opacity;
            self
        }

        /// 主光的影子：多重（0–1）、灯多大（张角一半的正切，越大边越虚）
        pub fn key(mut self, strength: f32, size: f32) -> Self {
            (self.key, self.light_size) = (strength, size);
            self
        }

        /// 四周环境光的影子：多重（0–1）、散多开
        pub fn ambient(mut self, strength: f32, size: f32) -> Self {
            (self.ambient, self.ambient_size) = (strength, size);
            self
        }

        /// 地面上的倒影（接口 1.2 起）：多实（0–1）、多糊（0 像镜子，1 像磨砂的）
        pub fn reflection(mut self, strength: f32, blur: f32) -> Self {
            self.reflection = Some(Reflection { strength, blur });
            self
        }
    }

    impl Node {
        /// 一个网格（[`Plugin::studio_mesh`](super::Plugin::studio_mesh) 照 `mesh` 给），在地面上投影子
        pub fn new(mesh: impl Into<String>, transform: [f32; 16], surface: Surface) -> Node {
            Node { mesh: mesh.into(), transform: transform.to_vec(), surface, slot: None, casts_shadow: true }
        }

        /// 画的是第几张素材：用户在预览上点中它、换它
        pub fn slot(mut self, slot: u32) -> Self {
            self.slot = Some(slot);
            self
        }

        pub fn casts_shadow(mut self, on: bool) -> Self {
            self.casts_shadow = on;
            self
        }
    }

    impl Surface {
        /// 一个颜色（0xRRGGBBAA），不是金属，粗糙度 0.5
        pub fn new(color: u32) -> Surface {
            Surface { color, metallic: 0.0, roughness: 0.5, texture: None, screen: None, blend: false, feel: None, haze: None }
        }

        pub fn metallic_roughness(mut self, metallic: f32, roughness: f32) -> Self {
            (self.metallic, self.roughness) = (metallic, roughness);
            self
        }

        pub fn texture(mut self, texture: Texture) -> Self {
            self.texture = Some(texture);
            self
        }

        /// 自己发光的屏幕
        pub fn screen(mut self, screen: Screen) -> Self {
            self.screen = Some(screen);
            self
        }

        /// 透明（玻璃这类），透明度照颜色的
        pub fn blend(mut self) -> Self {
            self.blend = true;
            self
        }

        /// 颗粒、釉、绒光（接口 1.2 起）
        pub fn feel(mut self, feel: Feel) -> Self {
            self.feel = Some(feel);
            self
        }

        /// 屏幕上的图往一头糊下去、暗下去（接口 1.2 起）
        pub fn haze(mut self, haze: Haze) -> Self {
            self.haze = Some(haze);
            self
        }
    }

    impl Haze {
        /// 从屏幕上的 `start` 到 `end`（贴图坐标，左上 (0, 0)、右下 (1, 1)）越来越糊、越来越暗（接口 1.2 起）：
        /// `blur` 是 end 那头糊多少（占这一段长的几成，0–0.5），`dim` 是暗多少（0–1，1 是全黑）
        pub fn new(start: (f32, f32), end: (f32, f32), blur: f32, dim: f32) -> Haze {
            Haze { start, end, blur, dim }
        }
    }

    impl Feel {
        /// 颗粒（接口 1.2 起）：多大（照网格自己的长度量）、起伏多陡（0–1）。喷砂的铝、磨砂玻璃这类
        pub fn grain(size: f32, relief: f32) -> Feel {
            Feel { grain: size, relief, coat: 0.0, coat_roughness: 0.0, soft: 0.0 }
        }

        /// 没有颗粒，只在上面盖一层釉、泛一层绒光时从这里写起
        pub fn smooth() -> Feel {
            Feel::grain(0.0, 0.0)
        }

        /// 上面再盖一层透明的：多实（0–1）、那层的粗糙度（0 是和底下的一样）
        pub fn coat(mut self, strength: f32, roughness: f32) -> Self {
            (self.coat, self.coat_roughness) = (strength, roughness);
            self
        }

        /// 绒光（0–1）：斜着看泛一层柔的亮
        pub fn soft(mut self, soft: f32) -> Self {
            self.soft = soft;
            self
        }
    }

    impl Rig {
        /// 布光（接口 1.2 起）：脚下、平视、头顶三处墙的颜色（线性的），先没有灯，屏幕照平常的亮度照亮四周：
        /// `Rig::new([0.1; 3], [0.36; 3], [0.46; 3]).light(Light::new((-1.0, 1.0, 0.3), (0.4, 0.5), [4.0, 3.8, 3.6]).edge(0.5, 0.5))`
        pub fn new(ground: [f32; 3], horizon: [f32; 3], zenith: [f32; 3]) -> Rig {
            Rig { ground: ground.into(), horizon: horizon.into(), zenith: zenith.into(), screens: 1.0, lights: vec![] }
        }

        /// 屏幕照亮四周多少：1 是照屏幕真的亮度算，0 不照
        pub fn screens(mut self, strength: f32) -> Self {
            self.screens = strength;
            self
        }

        /// 加一块灯，最多 8 块
        pub fn light(mut self, light: Light) -> Self {
            self.lights.push(light);
            self
        }
    }

    impl Light {
        /// 一块柔光箱（接口 1.2 起）：在 `toward` 那个方向、半宽半高 `half`（张角一半的正切）、颜色乘好亮度（线性的），硬边、放得很远
        pub fn new(toward: (f32, f32, f32), half: (f32, f32), color: [f32; 3]) -> Light {
            Light { toward, half, tilt: 0.0, edge: (1.0, 1.0), color: color.into(), close: 0.0 }
        }

        /// 绕着朝向转多少（弧度）
        pub fn tilt(mut self, tilt: f32) -> Self {
            self.tilt = tilt;
            self
        }

        /// 横、竖两个方向从多大的比例开始往边上暗下去（0–1，1 是硬边）
        pub fn edge(mut self, across: f32, up: f32) -> Self {
            self.edge = (across, up);
            self
        }

        /// 离得多近（0 是很远，最多 0.6）：近的灯照平的面，一头亮一头暗
        pub fn close(mut self, close: f32) -> Self {
            self.close = close;
            self
        }
    }

    /// 左上角在 (0, 0) 的矩形
    pub fn rect(width: f32, height: f32, radius: f32) -> Geometry {
        Geometry::Rect(RectGeometry { width, height, radius })
    }

    pub fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Geometry {
        Geometry::Ellipse(EllipseGeometry { cx, cy, rx, ry })
    }

    /// 一段字：常规粗细、不斜、黑色
    pub fn span(text: impl Into<String>, family: impl Into<String>, size: f32) -> TextSpan {
        TextSpan { text: text.into(), family: family.into(), size, weight: 400, italic: false, color: 0x000000FF, tracking: 0.0, baseline_shift: 0.0 }
    }

    impl TextSpan {
        pub fn weight(mut self, weight: u16) -> Self {
            self.weight = weight;
            self
        }
        pub fn italic(mut self) -> Self {
            self.italic = true;
            self
        }
        pub fn color(mut self, color: u32) -> Self {
            self.color = color;
            self
        }
        pub fn tracking(mut self, tracking: f32) -> Self {
            self.tracking = tracking;
            self
        }
        pub fn shift(mut self, up: f32) -> Self {
            self.baseline_shift = up;
            self
        }
    }

    /// 几段字连在一起：左对齐、行高 1.25 倍、只在 \n 处换行
    pub fn text(spans: Vec<TextSpan>) -> TextBlock {
        TextBlock { spans, max_width: None, align: TextAlign::Start, line_height: 1.25, vertical: false, edit: None }
    }

    impl TextBlock {
        pub fn max_width(mut self, w: f32) -> Self {
            self.max_width = Some(w);
            self
        }
        pub fn align(mut self, align: TextAlign) -> Self {
            self.align = align;
            self
        }
        pub fn line_height(mut self, times: f32) -> Self {
            self.line_height = times;
            self
        }
        pub fn vertical(mut self) -> Self {
            self.vertical = true;
            self
        }
        /// 用户能在预览上点着改：`slot` 是 None 时改的字用 `arg(key)` 读，有 slot 时用那张素材的 [`Piece::text`] 读
        pub fn editable(mut self, key: impl Into<String>, slot: Option<u32>) -> Self {
            self.edit = Some(TextEdit { key: key.into(), slot });
            self
        }
    }

    /// 右边那一栏的一个参数
    pub fn param(id: impl Into<String>, name: impl Into<String>, kind: ParamKind) -> Param {
        Param { id: id.into(), name: name.into(), kind, when: vec![], refresh: false, keyframes: false, group: None }
    }

    impl Param {
        /// 只在参数 `id` 是 `value` 时显示。同一个 `id` 调几次是「是其中一个」，不同的 `id` 都要满足
        pub fn when(mut self, id: impl Into<String>, value: impl Into<String>) -> Self {
            self.when.push((id.into(), value.into()));
            self
        }
        /// 换了它宿主再调一次 `studio_setup`（接口 0.18 起）：换设备这类一换就要换掉别的参数（镜头、范围、导出尺寸）的选项用。
        /// `studio_setup` 里用 `arg` 读得到现在的值；定义没变的参数宿主留着用户调过的值
        pub fn refresh(mut self) -> Self {
            self.refresh = true;
            self
        }
        /// 能记机位点（接口 0.22 起）：有时间轴时用户在进度条上记几个时刻的值，播放、导出时宿主插出中间的值，
        /// `compose` 里 `arg` 读到的就是这一刻的值。拖着转、推近、挪镜头、焦点这类给镜头动起来用；
        /// 换背景、换布光这种选项也能写，走到下一个点时叠化过去（接口 1.3 起）
        pub fn keyframes(mut self) -> Self {
            self.keyframes = true;
            self
        }
        /// 放进右边那一栏的哪块卡片（接口 0.22 起），`title` 是卡片的标题：连着几个写一样标题的放进同一块，
        /// 名字和标题一样的参数不再写名字。`param("device", "设备", tiles(..)).group("设备")`
        pub fn group(mut self, title: impl Into<String>) -> Self {
            self.group = Some(title.into());
            self
        }
    }

    /// 选项格子的一格（接口 0.18 起，放进 [`tiles`]）：`icon` 和 [`shot`] 的一样，是 24×24 格子里的 SVG 路径（只要 d）
    pub fn tile(value: impl Into<String>, name: impl Into<String>, icon: impl Into<String>) -> Tile {
        Tile { value: value.into(), name: name.into(), icon: icon.into(), disabled: false }
    }

    impl Tile {
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.disabled = disabled;
            self
        }
    }

    /// 带简笔图标的选项格子（接口 0.18 起），`value` 是默认选哪格（空的是第一个能选的）：
    /// `param("device", "设备", tiles(vec![tile("phone", "手机", "M8 3h8v18H8z"), tile("laptop", "笔记本", "M5 6h14v10H5zM3 19h18")], "phone")).refresh()`
    pub fn tiles(items: Vec<Tile>, value: impl Into<String>) -> ParamKind {
        ParamKind::Tiles(TileSet { items, value: value.into() })
    }

    /// 一个选项
    pub fn choice(value: impl Into<String>, name: impl Into<String>) -> OptionItem {
        OptionItem { value: value.into(), name: name.into(), disabled: false, color: None }
    }

    impl OptionItem {
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.disabled = disabled;
            self
        }
        /// 分段按钮上名字前面的小圆点（接口 0.22 起），`0xRRGGBBAA`：`choice("silver", "银色").color(0xD9DADCFF)`
        pub fn color(mut self, rgba: u32) -> Self {
            self.color = Some(rgba);
            self
        }
    }

    /// 一个常用的镜头（接口 0.15 起，放进 `ParamKind::Shots`）：`icon` 是 24×24 格子里的 SVG 路径（只要 d），
    /// `values` 是点一下要换的参数，可以有参数里没有的 id：`shot("上半截", "M6 22V7a3 3 0 0 1 3-3h6a3 3 0 0 1 3 3v15", &[("view", "-0.3,0.1"), ("zoom", "2")])`
    pub fn shot(name: impl Into<String>, icon: impl Into<String>, values: &[(&str, &str)]) -> Shot {
        Shot { name: name.into(), icon: icon.into(), values: values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
    }

    /// 一张图的哪一块（接口 0.20 起）：交来的第 `slot` 张，框的宽高比 `aspect`（照像素算的宽 / 高），默认的框 `value`（左、上、右、下，
    /// 按图的宽、高算 0–1，可以超出）。用户在右边那一栏的小图上拖框，`compose` 里用 [`arg_area`] 读：
    /// `param("area", "截图", area(piece.slot, 0.46, (0.0, 0.0, 1.0, 1.0)))`
    pub fn area(slot: u32, aspect: f32, value: (f32, f32, f32, f32)) -> ParamKind {
        ParamKind::Area(AreaRange { slot, aspect, value })
    }

    /// 图上随便圈一块（接口 1.2 起）：和 [`area`] 一样，宽高各拉各的，框不出图的边：
    /// `param("part", "圈一块", free_area(piece.slot, (0.1, 0.3, 0.9, 0.5)))`
    pub fn free_area(slot: u32, value: (f32, f32, f32, f32)) -> ParamKind {
        ParamKind::Area(AreaRange { slot, aspect: 0.0, value })
    }

    /// 带单位的滑块（接口 1.2 起）：范围、一档多少、默认值，`unit` 里的「{}」换成数，空的只写数：`param("tilt", "倾斜", dial(-45.0, 45.0, 1.0, 0.0, "{}°"))`
    pub fn dial(min: f32, max: f32, step: f32, value: f32, unit: impl Into<String>) -> ParamKind {
        ParamKind::Dial(Dial { range: NumberRange { min, max, step, value }, unit: unit.into(), by_ratio: false })
    }

    /// 照倍数走的滑块（接口 1.2 起），小的地方细、大的地方粗，`min` 要大于 0：`param("focal", "焦距", dial_by_ratio(24.0, 200.0, 1.0, 50.0, "{} mm"))`
    pub fn dial_by_ratio(min: f32, max: f32, step: f32, value: f32, unit: impl Into<String>) -> ParamKind {
        ParamKind::Dial(Dial { range: NumberRange { min, max, step, value }, unit: unit.into(), by_ratio: true })
    }

    /// 灯从哪个方向照过来（接口 1.2 起）：左右、上下两个角度（弧度）的范围和默认值，`compose` 里用 [`arg_pair`] 读，[`toward`] 换成方向
    pub fn sun(yaw: (f32, f32), pitch: (f32, f32), value: (f32, f32)) -> ParamKind {
        let range = |(min, max): (f32, f32), value| NumberRange { min, max, step: 0.0, value };
        ParamKind::Sun((range(yaw, value.0), range(pitch, value.1)))
    }

    /// 左右、上下两个角度（弧度，[`sun`] 和拖着转的一样算）换成方向：(0, 0) 是朝着 +z
    pub fn toward((yaw, pitch): (f32, f32)) -> (f32, f32, f32) {
        (yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos())
    }

    /// 对焦在哪一点（`ParamKind::Spot`，接口 1.2 起）：`auto` 是插件自己挑的那一点，用户点过的换成他点的，
    /// 正从一点换到另一点时在中间
    pub fn arg_spot(id: &str, auto: (f32, f32, f32)) -> (f32, f32, f32) {
        let v: Vec<f32> = super::arg(id).unwrap_or_default().split(',').filter_map(|x| x.trim().parse::<f32>().ok().filter(|x| x.is_finite())).collect();
        let [x, y, z, k] = v[..] else { return auto };
        let far = 1.0 - k.clamp(0.0, 1.0);
        (auto.0 * far + x, auto.1 * far + y, auto.2 * far + z)
    }

    /// 宿主现画的底纹（接口 0.21 起，画的时候用 [`Layer::shader`]）：种类见 PLUGINS.md 的「现成的底纹」，
    /// 颜色、参数链着加，没给的参数用默认值：
    /// `shader("mesh-gradient").colors(&[0x5100FFFF, 0x00FF80FF]).param("distortion", 0.8).time(t)`
    pub fn shader(kind: impl Into<String>) -> Shader {
        Shader { kind: kind.into(), colors: vec![], params: vec![], time: 0.0 }
    }

    impl Shader {
        /// 颜色（0xRRGGBBAA），最多 10 个，每种怎么用见 PLUGINS.md
        pub fn colors(mut self, colors: &[u32]) -> Self {
            self.colors = colors.to_vec();
            self
        }

        /// 一个参数，同名的以后加的为准
        pub fn param(mut self, name: impl Into<String>, value: f32) -> Self {
            self.params.push((name.into(), value));
            self
        }

        /// 走到哪一刻（秒），会动的种类照它画
        pub fn time(mut self, seconds: f32) -> Self {
            self.time = seconds;
            self
        }
    }

    /// 小图格子里「用自己的图」那一格的值（接口 0.21 起）：[`swatches`] 的 `user_image` 是 true、用户选了那一格时 `arg` 读到它
    pub const OWN: &str = "own";

    /// 小图格子的一格（接口 0.21 起，放进 [`swatches`]）：`look` 是一张二维画面，宿主照 cover 画成方的，图只能用
    /// [`Plugin::studio_image`](super::Plugin::studio_image) 的和 [`shader`]，最多 200 层
    pub fn swatch(value: impl Into<String>, name: impl Into<String>, look: Canvas) -> Swatch {
        Swatch { value: value.into(), name: name.into(), look, night: None }
    }

    impl Swatch {
        /// 界面是深色时换成这一张（接口 1.3 起），和 `look` 一样的规矩
        pub fn night(mut self, look: Canvas) -> Self {
            self.night = Some(look);
            self
        }
    }

    /// 一排小图格子挑一个（接口 0.21 起，背景这类看了样子才挑得出的），最多 24 格，`value` 是默认选哪格（空的是第一个）；
    /// `user_image` 时最后补一格放用户自己的图，选了它 `arg` 读到 [`OWN`]，画的时候用 [`Layer::own`]：
    /// `param("bg", "背景", swatches(vec![swatch("dusk", "黄昏", dusk(64.0))], "dusk", true))`
    pub fn swatches(items: Vec<Swatch>, value: impl Into<String>, user_image: bool) -> ParamKind {
        ParamKind::Swatches(SwatchSet { items, value: value.into(), user_image, wallpapers: false })
    }

    /// 用户电脑上的桌面壁纸挑一张（接口 1.2 起）：现在用着的桌面、系统自带的几张，最后一格放自己的图。没挑过时是现在的桌面。
    /// `arg` 总是读到 [`OWN`]，画的时候用 [`Layer::own`]：`param("desk", "壁纸", wallpapers())`
    pub fn wallpapers() -> ParamKind {
        ParamKind::Swatches(SwatchSet { items: vec![], value: OWN.into(), user_image: true, wallpapers: true })
    }

    /// 一段渐变的参数（接口 1.2 起）：`value` 是默认的，`from` 是从素材里取的颜色（没有写空的）。
    /// `compose` 里用 [`arg_gradient`] 读，[`gradient_shader`] 换成底纹：
    /// `param("fill", "渐变", gradient_param(gradient(GradientForm::Linear, 90.0, &[0xFFFFFFFF, 0xD6DAE0FF]), &[]))`
    pub fn gradient_param(value: Gradient, from: &[u32]) -> ParamKind {
        ParamKind::Gradient(GradientSet { value, from: from.to_vec() })
    }

    /// 几个颜色隔得一样远的渐变（接口 1.2 起）：`angle` 是度，0 往右、90 往下
    pub fn gradient(form: GradientForm, angle: f32, colors: &[u32]) -> Gradient {
        let last = colors.len().max(2) as f32 - 1.0;
        Gradient { form, angle, stops: colors.iter().enumerate().map(|(i, c)| GradientStop { offset: i as f32 / last, color: *c }).collect() }
    }

    /// 渐变的几种形状在 `arg` 里的名字，次序和底纹参数 `form` 的数一样
    const FORMS: [(&str, GradientForm); 6] = [
        ("solid", GradientForm::Solid),
        ("linear", GradientForm::Linear),
        ("radial", GradientForm::Radial),
        ("conic", GradientForm::Conic),
        ("soft", GradientForm::Soft),
        ("clear", GradientForm::Clear),
    ];

    /// 渐变参数现在的值（接口 1.2 起）
    pub fn arg_gradient(id: &str) -> Option<Gradient> {
        parse_gradient(&super::arg(id)?)
    }

    /// 「linear,90,1F8A4C@0,FFFFFF@1」换成渐变
    pub fn parse_gradient(s: &str) -> Option<Gradient> {
        let mut parts = s.split(',').map(str::trim);
        let name = parts.next()?;
        let form = FORMS.iter().find(|(n, _)| *n == name)?.1;
        let angle = parts.next()?.parse::<f32>().ok().filter(|a| a.is_finite())?;
        let stops: Vec<GradientStop> = parts
            .map(|p| {
                let (color, at) = p.split_once('@')?;
                Some(GradientStop { offset: at.parse::<f32>().ok().filter(|x| (0.0..=1.0).contains(x))?, color: parse_color(color)? })
            })
            .collect::<Option<_>>()?;
        (!stops.is_empty()).then_some(Gradient { form, angle, stops })
    }

    /// 渐变写成底纹（接口 1.2 起）：放进 [`Stage::set`] 铺在三维场景后面，或者放进 [`Layer::shader`]。
    /// `phase` 是慢慢动的一圈里走到哪（0–1），首尾接得上
    pub fn gradient_shader(g: &Gradient, phase: f32) -> Shader {
        let form = FORMS.iter().position(|(_, f)| *f == g.form).unwrap_or(1) as f32;
        let colors: Vec<u32> = g.stops.iter().map(|s| s.color).collect();
        let s = shader("gradient").colors(&colors).param("form", form).param("angle", g.angle).param("phase", phase);
        g.stops.iter().enumerate().fold(s, |s, (i, stop)| s.param(format!("at-{i}"), stop.offset))
    }

    /// 一种现成的运镜（接口 0.22 起，放进 [`Setup::moves`]）：`icon` 和 [`shot`] 的一样，`keys` 是 2 到 16 个机位点（[`move_key`]），
    /// 按时刻从小到大：`camera_move("缓缓推近", "M4 12h12M12 8l4 4-4 4", vec![move_key(0.0, &[("zoom", "1")]), move_key(1.0, &[("zoom", "1.6")])])`
    pub fn camera_move(name: impl Into<String>, icon: impl Into<String>, keys: Vec<MoveKey>) -> CameraMove {
        CameraMove { name: name.into(), icon: icon.into(), keys, relative: false, follow: false }
    }

    impl CameraMove {
        /// 机位点里的数加在用户点下去那一刻调的值上（几个数逐个加），从用户摆好的角度起动
        pub fn relative(mut self) -> Self {
            self.relative = true;
            self
        }

        /// 跟着录屏里的动作推近、拉远（接口 1.2 起）：`keys` 写两个点，看全的样子和推近的样子，值里的 `{x}` `{y}`
        /// 宿主换成动作在素材画面上的位置（0–1）。主素材是视频时才显示：
        /// `camera_move("跟着操作", "M4 12h12", vec![move_key(0.0, &[("zoom", "1"), ("at", "{x},{y},0")]), move_key(1.0, &[("zoom", "2"), ("at", "{x},{y},1")])]).follow()`
        pub fn follow(mut self) -> Self {
            self.follow = true;
            self
        }
    }

    /// 运镜的一个机位点（接口 0.22 起）：`at` 是占整条时间线的几成（0–1），`values` 和 [`shot`] 的一样
    pub fn move_key(at: f32, values: &[(&str, &str)]) -> MoveKey {
        MoveKey { at, values: values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
    }

    /// 一段现成的片子（接口 1.2 起，放进 [`Setup::films`]）：几镜照先后接起来，用户点一下整条换成它的，画的还是用户自己的素材：
    /// `ready_film("亮相", vec![scene(3400, vec![move_key(0.0, &[("view", "-1.2,0.2")]), move_key(1.0, &[("view", "-0.3,0.1")])]).glide(800), scene(2400, vec![move_key(0.0, &[("view", "0,0")])])])`
    pub fn ready_film(name: impl Into<String>, scenes: Vec<FilmScene>) -> ReadyFilm {
        ReadyFilm { name: name.into(), scenes }
    }

    /// 现成的片子里的一镜（接口 1.2 起）：多长（毫秒）、机位点（1 个是停着不动，2 到 16 个照着走），和下一镜直接切
    pub fn scene(duration_ms: u32, keys: Vec<MoveKey>) -> FilmScene {
        FilmScene { duration_ms, keys, join: SceneJoin::Cut }
    }

    impl FilmScene {
        /// 下一镜渐渐盖上来
        pub fn dissolve(mut self, ms: u32) -> Self {
            self.join = SceneJoin::Dissolve(ms);
            self
        }
        /// 暗下去，下一镜从黑里出来
        pub fn through_black(mut self, ms: u32) -> Self {
            self.join = SceneJoin::ThroughBlack(ms);
            self
        }
        /// 镜头连着走到下一镜
        pub fn glide(mut self, ms: u32) -> Self {
            self.join = SceneJoin::Glide(ms);
            self
        }
    }

    /// 两块之间能拖的一条缝（接口 1.3 起）：`from`、`to` 是两头，`value` 是现在的数，往右（往下）拖一个画布的单位变大 `rate`，
    /// 在 `range` 里。拖过以后 [`arg_f32`]`(param)` 读到新的数，照它排：
    /// `seam("split", (400.0, 0.0), (400.0, 600.0), 0.5, 1.0 / 800.0, (0.2, 0.8))`
    pub fn seam(param: impl Into<String>, from: (f32, f32), to: (f32, f32), value: f32, rate: f32, range: (f32, f32)) -> Seam {
        Seam { param: param.into(), x0: from.0, y0: from.1, x1: to.0, y1: to.1, value, rate, min: range.0, max: range.1 }
    }

    /// 给点中的那张素材换一样东西的按钮（接口 1.3 起）：点一下换成 `values` 里的下一个，头一个是没点过时的。
    /// 排的时候用 [`Piece::text`]`(key)` 读。图标和 [`shot`] 的一样
    pub fn piece_tool(key: impl Into<String>, name: impl Into<String>, icon: impl Into<String>, values: &[&str]) -> PieceTool {
        PieceTool { key: key.into(), name: name.into(), icon: icon.into(), values: values.iter().map(|v| v.to_string()).collect(), when: vec![] }
    }

    impl PieceTool {
        /// 参数 `id` 是 `value` 时才有，写几条和 [`Param::when`] 一样
        pub fn when(mut self, id: impl Into<String>, value: impl Into<String>) -> Self {
            self.when.push((id.into(), value.into()));
            self
        }
    }

    /// 只有参数、没有时间轴、导出尺寸用宿主默认的
    pub fn setup(params: Vec<Param>) -> Setup {
        Setup { params, timeline: None, presets: vec![], moves: vec![], films: vec![], pages: vec![], thumbs: vec![], icons: vec![], trails: vec![], piece_tools: vec![] }
    }

    impl Setup {
        /// 画面会动：多长、每秒几帧，导出成视频
        pub fn timeline(mut self, duration_ms: u32, fps: u32) -> Self {
            self.timeline = Some(Timeline { duration_ms, fps, sound: None });
            self
        }
        /// 导出视频时带上第 `slot` 张素材的声音（接口 0.22 起）：时间线的第 t 毫秒放它的第 `from_ms` + t 毫秒。
        /// 先调 [`Setup::timeline`]；素材没有声音（[`Piece::sound`] 是 false）时宿主不带
        pub fn sound(mut self, slot: u32, from_ms: u32) -> Self {
            if let Some(t) = &mut self.timeline {
                t.sound = Some(Soundtrack { slot, from_ms });
            }
            self
        }
        /// 加一种现成的运镜（接口 0.22 起），最多 8 个
        pub fn moves(mut self, moves: Vec<CameraMove>) -> Self {
            self.moves.extend(moves);
            self
        }
        /// 加几段现成的片子（接口 1.2 起），最多 6 段
        pub fn films(mut self, films: Vec<ReadyFilm>) -> Self {
            self.films.extend(films);
            self
        }
        /// 右边那一栏多一页（接口 1.2 起）：`group` 是哪块卡片（参数的 `.group(..)`，也是这一页的名字），`icon` 是简笔图标的 SVG 路径，
        /// 和 [`shot`] 的一样。至少两页才翻着看，最多 8 页
        pub fn page(mut self, group: impl Into<String>, icon: impl Into<String>) -> Self {
            self.pages.push(PanelPage { group: group.into(), icon: icon.into() });
            self
        }
        /// `styles` 参数 `param` 的小图怎么画（接口 1.2 起）：一行几张、宽 / 高、画的时候换掉哪些参数：
        /// `.thumbs("model", 3, 0.7, &[("view", "2.7,0.1")])` 是机型从背面看，竖的，一行三张
        pub fn thumbs(mut self, param: impl Into<String>, columns: u32, aspect: f32, values: &[(&str, &str)]) -> Self {
            self.thumbs.push(Thumbs { param: param.into(), columns, aspect, values: values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() });
            self
        }
        /// 开关 `param` 那一行左边的简笔图标（接口 1.2 起），SVG 路径和 [`shot`] 的一样。分了页的才画
        pub fn icon(mut self, param: impl Into<String>, icon: impl Into<String>) -> Self {
            self.icons.push((param.into(), icon.into()));
            self
        }
        /// 数字参数 `param` 正动着时要知道它刚才的值（接口 1.2 起），用 [`arg_past`] 读：只在动的时候才有的样子（折叠屏开合时糊开）照它算
        pub fn trail(mut self, param: impl Into<String>) -> Self {
            self.trails.push(param.into());
            self
        }
        /// 点中一张素材时，贴着它的那条按钮里多加一个（接口 1.3 起），见 [`piece_tool`]
        pub fn piece_tool(mut self, tool: PieceTool) -> Self {
            self.piece_tools.push(tool);
            self
        }
        /// 加一种导出尺寸，先加的是默认的
        pub fn preset(mut self, id: impl Into<String>, name: impl Into<String>, size: Size) -> Self {
            self.presets.push(Preset { id: id.into(), name: name.into(), size });
            self
        }
    }
}
