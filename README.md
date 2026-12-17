# perch-ui

[![Rust Edition 2024](https://img.shields.io/badge/Rust-Edition%202024-1d202a)](https://www.rust-lang.org/)
[![Forbid Unsafe](https://img.shields.io/badge/unsafe-forbidden-2f7d55)](#核心特性)
[![GPUI 0.3.0](https://img.shields.io/badge/GPUI-0.3.0-4c6ef5)](https://www.gpui.rs/)
[![Platforms](https://img.shields.io/badge/Platforms-Linux%20%7C%20macOS%20%7C%20Windows-455a64)](#跨平台外壳与动效阶梯)
[![License: MIT](https://img.shields.io/badge/License-MIT-2f7d55)](LICENSE)

面向 **GPUI** 原生桌面应用的**纯主题抽象层、跨平台无边框窗口外壳、中断安全动效引擎与人体工学通用组件库**。

`perch-ui` 严格保持底层通用性：**不内置任何业务品牌主题或硬编码预设配色**，仅向上层暴露语义化色板契约、无障碍对比度校验门禁与高内聚桌面组件，由上层应用自主定义主题并组合业务界面。

[核心特性](#核心特性) · [模块架构](#模块架构) · [通用组件图鉴](#通用组件图鉴) · [快速接入](#快速接入) · [跨平台外壳与动效阶梯](#跨平台外壳与动效阶梯) · [设计规范](#设计规范与开发校验) · [赞助支持](#赞助支持)

## 核心特性

- **底层主题抽象与质量门禁**：提供 `ThemeDescriptor` Trait、`HexPaletteSpec` 常量构建器、线性 sRGB 零色偏 `.blend()` 渐变与 `validate_palette()` 自动化校验（单调表面明度阶梯 + WCAG 对比度门禁），上层应用零样板代码即可注入自有主题体系。
- **跨平台一体化窗口外壳**：封装 macOS 原生红绿灯光学居中定位、Windows / Linux CSD 自绘窗口控制三键、平铺桌面（Hyprland / Sway / i3 / KDE）贴边自动直角裁切，以及**合成器实测验证**的高斯背景模糊（Wayland `org_kde_kwin_blur_manager` 报文握手、GNOME `blur-my-shell` 规则校验、Win11 DirectComposition 与实色安全回退）。
- **人体工学与高信噪比交互**：内置 `>= 54px` 费茨定律整卡可点开关磁贴（`ergonomic_switch_tile`）、独立设置弹窗触发底栏（`sidebar_footer_bar`）、全功能单行 UTF-16 中文 IME 输入框（`TextInput`，支持密码圆点遮罩、前置图标、一键清空与呼吸光标）及 `Tab` 键按需唤醒的键盘焦点环。
- **中断安全动效与 0 FPS 失焦省电**：全套过渡支持半途打断平滑反向、首帧 `24ms` 慢帧防跳变保护，并通过 `ThrottledRefreshRegistry` 合并低频定时器；窗口失焦或静止时严格保持 **0 FPS 零空转功耗**，全库启用 `#![forbid(unsafe_code)]`。

## 模块架构

| 模块 | 核心导出类型 / 函数 | 职责边界 |
| :--- | :--- | :--- |
| **`color`** | `Color`, `palette_color`, `lerp_color` | Straight-alpha 线性 sRGB 颜色原语、十六进制常量解析与无漂移通道插值 |
| **`theme`** | `ThemeDescriptor`, `HexPaletteSpec`, `ThemePalette`, `ActiveTheme`, `ui_length`, `validate_palette` | `16px` `Rems` 动态布局缩放、上层主题注入契约、毛玻璃 Alpha 派生与 WCAG / 单调明度校验 |
| **`shell`** | `detect_compositor_window_blur_support`, `platform_titlebar_options`, `platform_window_background`, `uses_custom_window_controls` | 跨平台窗口壳层几何常量、CSD 标题栏拖拽/双击缩放分发与系统合成器高斯模糊实测 |
| **`motion`** | `PaletteCrossfade`, `PageTransition`, `sliding_segmented`, `animated_collapse`, `animated_spring`, `with_focus_visible` | 统一时序令牌（`100ms–2200ms`）、弹簧与缓动曲线、自然高度抽屉折叠及窗口级合并刷新注册表 |
| **`input`** | `TextInput`, `InputChanged`, `InputSubmitted`, `bind_text_input_keys` | 原生单行 UTF-16 中文输入法合成、剪贴板快捷键、密码掩码显隐、水平视口跟随与无边框紧凑模式 |
| **`icons`** | `IconName` (62 枚), `PerchAssets`, `svg_icon` | 内置 62 枚 `currentColor` 矢量 SVG 图标，支持通过 `.with_extra_asset(...)` 扩展上层自定义矢量资源 |
| **`components`** | 见下方 [通用组件图鉴](#通用组件图鉴) | 领域无关的桌面顶栏、滑动导航、辉光卡片、按钮、人体工学开关、进度条、提示框与模态弹出层 |

## 通用组件图鉴

以下组件全部纯函数式消费 `ThemePalette` 语义令牌，随 `ui_length` 等比缩放，并在 `240ms` 主题交叉过渡期间实时平滑插值。

### 1. 窗口外壳与滑动导航（Shell & Navigation）

![窗口外壳与滑动导航组件](docs/screenshots/shell-and-navigation.png)

| 组件函数 | 几何与圆角基准 | 功能与交互说明 |
| :--- | :--- | :--- |
| **`unified_topbar`** | 高 `44px` (`UNIFIED_HEADER_HEIGHT`) | 右栏一体化顶栏，集成主标题、右侧 `28px` 微表面工具簇、空白区拖拽/双击缩放及可选 CSD 控制三键 |
| **`topbar_search_trigger`** / **`topbar_icon_button`** / **`topbar_badge_button`** | 高 `28px` · 圆角 `8px` | 顶栏右侧统一微表面工具簇（`surface` 底色 + `1px border_subtle`）：搜索/命令触发胶囊（含 `⌘K` 键帽）、`28×28px` 方形图标键与 `中/EN` 徽章键 |
| **`topbar_window_controls_divider`** / **`window_controls`** | 分割线 `1×16px` / 单键 `34×28px` | 顶栏工具簇与窗口三键之间的标准竖向分割线，以及最小化、最大化/还原、关闭三键（关闭悬停固定警示红 `#E04F54`，失焦自动降对比） |
| **`window_corner_radii`** | 窗口 `14px` / 内层遮罩 `13px` | 感知最大化、全屏及 Linux 平铺窗口管理器四边贴靠状态，贴靠边角自动归零为 `0px` 直角 |
| **`window_resize_handles`** | 四边 `5px` / 四角 `10×10px` | CSD 无边框八向隐形缩放热区，最大化或对应边贴靠平铺时自动卸载 |
| **`sidebar_nav_track`** / **`sidebar_nav_item`** | 行高 `39px` · 胶囊圆角 `11px` | 垂直滑动导航轨，激活项带 `3×18px` 发光竖条、`200ms` 平滑跟手胶囊及可选计数徽章 |
| **`sidebar_footer_bar`** / **`settings_trigger_button`** | 齿轮键 `34×34px` · 圆角 `9px` | 侧栏底部低干扰工具条：左侧状态圆点胶囊 + 右侧独立设置图标按钮（用于呼出设置模态弹窗） |
| **`segmented_pill_group`** / **`segmented_pill_item`** | 外轨 `10px` · 滑块 `7px` | 水平 `200ms` 滑动分段控制器，支持紧凑行内宽度与多列等宽拉伸两种布局 |

### 2. 表面明度分层与辉光卡片（Surfaces & Hero）

![表面明度分层与辉光卡片组件](docs/screenshots/surfaces-and-hero.png)

| 组件函数 | 几何与圆角基准 | 功能与交互说明 |
| :--- | :--- | :--- |
| **`hero_card_with_glow`** | 圆角 `15px` (`radius_lg`) | 顶部主横幅容器：右上角渲染柔和径向光晕与两道 `1.25px` 脉冲扩散弧（经 `point_in_rounded_rect` 严格圆角内裁切，失焦 0 FPS 静止） |
| **`hero_card_with_pulse`** / **`hero_card`** | 圆角 `15px` | 同心雷达环变体或纯静态 Hero 容器，适配总览页顶层状态聚合 |
| **`inline_kpi_strip`** / **`inline_kpi_item`** | 细线高 `18px` · 字号 `22px` | 扁平细线分隔的大字号等宽指标条（内置 `22px/14px + pb 2.5px` 光学字面底对齐），消除盒中盒噪音与大小字基线错位 |
| **`surface_card`** / **`surface_card_stretch`** | 圆角 `15px` · `1px` 描边 | 标准一级内容承载卡片，带随深浅模式自适应的轻量微阴影 |
| **`section_card_header`** | 标题 `14px` · 副标题 `12px` | 卡片标准分节头部，统一标题、辅助说明与右侧动作区对齐节奏 |
| **`progress_bar`** / **`animated_progress_bar`** | 轨道可配高度 · 全圆角胶囊 | 静态或带连续过渡插值的进度计量条，支持语义色动态切换 |
| **`status_dot`** | 直径 `7px–8px` · 可选呼吸光晕 | 在线、繁忙、告警、离线状态圆点，聚焦时可配合 `2200ms` 低频呼吸节拍 |

### 3. 按钮、人体工学开关与原生输入（Controls, Ergonomic Toggles & Input）

![按钮、人体工学开关与原生输入组件](docs/screenshots/controls-and-inputs.png)

| 组件函数 / 类型 | 几何与圆角基准 | 功能与交互说明 |
| :--- | :--- | :--- |
| **`button`** / **`button_with_spinner`** | `Small` / `Normal` / `Large` · 圆角 `9px` | 支持 `Primary`、`Secondary`、`Outline`、`Ghost`、`Danger`、`Success` 六种语义变体、前置图标、Tooltip 与 `900ms` 旋转加载态 |
| **`icon_button`** | `28px–32px` 方形 · 圆角 `8px` | 紧凑工具栏纯图标按钮，支持悬停抬升与禁用态降透明 |
| **`ergonomic_switch_tile`** | 最小高 `54px` · 圆角 `11px` | **费茨定律整卡可点开关磁贴**：整张卡片均为点击热区，内置 `240ms` 弹簧开关与激活态微混色描边，适合 2×2 高频启停矩阵 |
| **`toggle_option_card`** | 圆角 `12px` · 内置折叠抽屉 | 复合配置开关卡：开启时通过 `180ms` `animated_collapse` 实测自然高度平滑展开子配置面板 |
| **`radio_option_card`** | 圆角 `12px` | 单选策略卡片（如权限模式、文件软链/复制策略二选一），整卡可点并带选中态单选圆环 |
| **`toggle_switch`** / **`toggle_chip`** | 开关 `40×22px` · 胶囊 `7px` | 独立 `240ms` 微回弹（~5% overshoot）胶囊开关与轻量多选过滤标签 |
| **`TextInput`** | 默认高 `34px` · 圆角 `9px` | 原生单行 UTF-16 文本输入实体：支持中文 IME 预编辑光标、搜索图标、一键清空、密码圆点遮罩、等宽字体与 `borderless` 内联模式 |
| **`key_hint`** / **`inline_link`** | 徽章圆角 `5px` | 键盘快捷键提示胶囊（如 `Ctrl + ,`、`Esc`）与内联可点击文本链接 |

### 4. 模态弹出层、轻提示与矢量图标（Overlays, Toasts & Vector Icons）

![模态弹出层、轻提示与矢量图标组件](docs/screenshots/overlays-and-icons.png)

| 组件函数 / 类型 | 几何与圆角基准 | 功能与交互说明 |
| :--- | :--- | :--- |
| **`settings_workbench_modal`** | 基准 `920×640px` · 圆角 `14px` | **全系列唯一标准双栏分类设置工作台弹窗**（配套 `settings_nav_track`/`item`、`settings_page_header`、`settings_section_card`、`settings_kv_row`、`theme_swatch_card`、`theme_mini_preview`）：左 `206px` 分类轨与状态/版本脚标 + 右独立滚动设置画布 |
| **`modal_overlay`** | 基准宽 `512px` · 圆角 `15px` | 单任务聚焦表单模态浮层（用于新建/编辑表单与单实体批量开关抽屉）：`scrim` 遮罩通过 `inner_window_corner_radii` 严丝合缝贴合窗口圆角，支持遮罩点击关闭与内部防冒泡 |
| **`alert_dialog_overlay`** | 基准宽 `440px` · 圆角 `15px` | 高危或不可逆操作二次确认框，内置右对齐“取消 + 确认（Primary / Danger）”双按钮 |
| **`toast_overlay`** | 最大宽 `520px` · 圆角 `10px` | 非阻塞悬浮轻提示胶囊（浅色主题下自动切换高对比深色胶囊底板），带 `7px` 状态点与滑入淡出过渡 |
| **`text_tooltip`** | 圆角 `8px` · `11.5px` 单行文本 | 悬停轻量文字提示构造器，可直接挂载至任意 GPUI 元素的 `.tooltip(...)` |
| **`empty_state`** | 居中留白容器 | 列表或搜索无结果时的低干扰空状态占位组件 |
| **`IconName`** / **`PerchAssets`** | 62 枚内置矢量 SVG | 零运行时文件 I/O 的内置图标集，支持通过 `PerchAssets::new().with_extra_asset(path, bytes)` 注入上层静态资源 |

## 快速接入

### 1. 添加依赖

在应用的 `Cargo.toml` 中引入 `perch-ui` 与匹配的 `gpui` 版本：

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = { version = "=0.3.0", features = ["font-kit", "wayland", "x11"] }
perch-ui = { git = "https://github.com/izhimu/perch-ui.git" }

[target.'cfg(target_os = "macos")'.dependencies]
gpui_platform = { version = "=0.3.0", features = ["runtime_shaders"] }
```

### 2. 上层实现专属主题并挂载组件

```rust
use gpui::{App, Application, WindowOptions, div, prelude::*};
use perch_ui::{
    HexPaletteSpec, PerchAssets, ThemeDescriptor, ThemeMode, ThemePalette,
    components::{ergonomic_switch_tile, unified_topbar, window_controls, WindowChromeLabels, WindowChromeTone},
    shell::{MACOS_TRAFFIC_LIGHT_POS, detect_compositor_window_blur_support, platform_titlebar_options, platform_window_background, uses_custom_window_controls},
    theme::active_palette,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppTheme {
    Dark,
    Light,
}

impl ThemeDescriptor for AppTheme {
    fn id(self) -> &'static str {
        match self { Self::Dark => "app-dark", Self::Light => "app-light" }
    }
    fn name(self) -> &'static str {
        match self { Self::Dark => "App Dark", Self::Light => "App Light" }
    }
    fn subtitle(self) -> &'static str {
        match self { Self::Dark => "默认深色", Self::Light => "默认浅色" }
    }
    fn palette(self) -> ThemePalette {
        match self {
            Self::Dark => ThemePalette::from_hex_spec(HexPaletteSpec {
                mode: ThemeMode::Dark,
                console_bg: 0x0e1015, panel: 0x13161d, background: 0x171b24,
                surface: 0x1d222d, elevated: 0x252b38,
                input_bg: 0x12151c, input_focus_bg: 0x181c26,
                hero_bg: None, hero_border: None,
                border_subtle: 0x232936, border: 0x2d3445, border_strong: 0x3c455b,
                selection: 0x25304a, hover: 0x252b38,
                text: 0xeceff4, muted: 0x949bae, subtle_text: 0x6e7588,
                on_accent: 0x0b1324, on_danger: 0x240909,
                accent: 0x7aa2f7, accent_hover: 0x8fb2fa, accent_active: 0x638ce8,
                secondary: 0x202634, secondary_foreground: 0xd2d7e5,
                success: 0x4cc998, success_bright: 0x57d6a6,
                warning: 0xe8a64b, danger: 0xef6b6b, danger_hover: 0xdc5252, danger_active: 0xbf3f3f,
            }),
            Self::Light => ThemePalette::from_hex_spec(HexPaletteSpec {
                mode: ThemeMode::Light,
                console_bg: 0xf2f4f8, panel: 0xebeef4, background: 0xf6f7fa,
                surface: 0xfdfeff, elevated: 0xffffff,
                input_bg: 0xffffff, input_focus_bg: 0xffffff,
                hero_bg: None, hero_border: None,
                border_subtle: 0xe1e5ee, border: 0xcfd5e2, border_strong: 0xbac2d4,
                selection: 0xdbe6ff, hover: 0xe8ecf4,
                text: 0x1c202b, muted: 0x5c6378, subtle_text: 0x788096,
                on_accent: 0xffffff, on_danger: 0xffffff,
                accent: 0x2d5be3, accent_hover: 0x3b68ed, accent_active: 0x2048c4,
                secondary: 0xe8ecf4, secondary_foreground: 0x2048c4,
                success: 0x2f7d55, success_bright: 0x2f7d55,
                warning: 0xb07228, danger: 0xc94a4a, danger_hover: 0xb33b3b, danger_active: 0x962d2d,
            }),
        }
    }
    fn toggled_mode_pair(self) -> Self {
        match self { Self::Dark => Self::Light, Self::Light => Self::Dark }
    }
}

#[test]
fn verify_app_palettes_pass_wcag_and_monotonic_luminance() {
    perch_ui::validate_palette(&AppTheme::Dark.palette()).unwrap();
    perch_ui::validate_palette(&AppTheme::Light.palette()).unwrap();
}
```

启动应用时调用 `perch_ui::init(cx, AppTheme::Dark)` 即可一键完成主题注入、节流刷新器、`Tab` 焦点环监听与 `TextInput` 键位绑定。

## 跨平台外壳与动效阶梯

### 合成器实测高斯模糊与平台适配

| 能力维度 | 底层处理机制 |
| :--- | :--- |
| **高斯背景模糊门禁** | `shell::detect_compositor_window_blur_support` 在 Linux Wayland 下发送 24 字节 `wl_display` 协议报文实测 `org_kde_kwin_blur_manager`，在 GNOME 下核验 `blur-my-shell@aunetx` 活跃状态与应用规则，在 Win11 / macOS 下校验原生合成能力；**仅验证通过时才配合 `ThemePalette::frosted_backdrop()` 启用分层半透明，否则 100% 安全回退实色底板** |
| **三端原生窗口控制** | macOS 自动隐藏自绘三键并启用 `(16, 15)` 原生红绿灯；Windows 挂载 `WindowControlArea` 兼容 Win11 Snap Layouts；Linux 仅在 `Decorations::Client` (CSD) 下渲染自绘三键 |
| **窗口关闭定时器回收** | 隐藏至系统托盘或关闭窗口前调用 `motion::cancel_throttled_refreshes_for_window`，彻底释放该窗口在途异步刷新句柄 |

### 标准动效时序阶梯

| 级别 | 常量 (`perch_ui::motion`) | 时长 | 适用交互 |
| :--- | :--- | :---: | :--- |
| **Micro** | `DURATION_MICRO` | `100ms` | 按钮按压、窗口控制键悬停、输入框聚焦边框 |
| **Fast** | `DURATION_FAST` | `160ms` | 列表悬停、图标状态切换、Toast 滑入 |
| **Accordion** | `DURATION_ACCORDION` | `180ms` | `animated_collapse` 实测高度折叠展开 |
| **Glide** | `DURATION_GLIDE` | `200ms` | `sidebar_nav_track` 与 `segmented_pill_group` 胶囊滑动 |
| **Standard** | `DURATION_STANDARD` | `220ms` | `PageTransition` 页面方向切换、模态弹窗进出场 |
| **Theme / Spring** | `DURATION_THEME` / `DURATION_SPRING` | `240ms` | 全局 `PaletteCrossfade` 主题交叉渐变、微回弹弹簧开关 |
| **Spin** | `DURATION_SPIN` | `900ms` | `button_with_spinner` 连续旋转指示 |
| **Ambient Pulse** | `DURATION_PULSE` | `2200ms` | 仅窗口聚焦时运行的 Hero 雷达弧与呼吸状态点（`PERCH_REDUCE_MOTION=1` 或失焦时 0 FPS 静止） |

## 设计规范与开发校验

完整的设计哲学、人体工学视觉层级（`90/8/2` 色彩权重与 `L1/L2/L3` 渐进式披露）、三端窗口装饰细节与组件使用约束见：

- **[perch-ui 基础 UI/UX 规范与桌面设计体系指南](docs/ui-ux-specification.md)**

本地修改后请执行以下校验确保零警告与双特性通道通过：

```bash
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --no-default-features
```

## 赞助支持

`perch-ui` 永久免费且开源。如果这套 GPUI 桌面组件与跨平台窗口底座对你的 Rust 桌面应用开发有所帮助，欢迎请作者喝杯咖啡：

| 微信赞赏 | 支付宝 |
| :---: | :---: |
| <img src="assets/sponsor-wx.png" width="160" alt="微信赞赏码" /> | <img src="assets/sponsor-alipay.png" width="160" alt="支付宝收款码" /> |
| 微信扫码 | 支付宝扫码 |

海外及信用卡用户可前往爱发电支持：

[![爱发电](https://img.shields.io/badge/爱发电-支持作者-946ce6)](https://afdian.com/a/izhimu)
<!-- SPONSORS:START -->
还没有赞助者，来当第一个
<!-- SPONSORS:END -->

## 许可证

本项目基于 [MIT License](LICENSE) 开源。
