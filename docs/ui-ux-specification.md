# perch-ui 基础 UI/UX 规范与桌面设计体系指南

本文档定义基于 **`perch-ui`**（Rust Edition 2024 · `#![forbid(unsafe_code)]` · `gpui = "=0.3.0"`）构建跨平台原生桌面应用时统一遵循的架构边界、窗口外壳、圆角与高斯模糊机制、页面布局母版、弹出层体系及人体工学 UX 准则。

上层应用仅需关注自身的**业务领域视图**与**自定义主题色板实现**，其余底层壳层、通用组件几何、多平台交互适配与动效节拍均以本规范及 `perch-ui` 公共实现为唯一基准。

---

## 1. 系列设计哲学与品牌色隔离边界

### 1.1 核心风格基调

Perch 系列追求**高信噪比、克制沉稳、单调明度分层（Monotonic Layered Luminance）与人体工学顺手度**的现代原生桌面质感：

- **去装饰化高级感**：依靠精确的表面明度阶梯、`1px` 细描边与充裕留白建立空间层次，拒绝廉价大面积渐变、滥用投影与彩虹标签堆砌。
- **原生轻量与瞬时响应**：纯 GPU 硬件加速按需渲染，支持有头桌面端与 `--no-default-features` 纯命令行双形态单包编译，静止与失焦时保持 **0 FPS 零空转功耗**。

### 1.2 “底层主题抽象、上层独立实现”架构边界

`perch-ui` 严格遵循**主题机制与具体配色解耦**的分层原则，保持底层 UI 库的完全通用性：

- **底层 `perch-ui` 不内置任何品牌主题或固定预设色板**：底层仅提供语义化令牌结构 `ThemePalette`、声明式构建器 `HexPaletteSpec`、上层主题契约 `ThemeDescriptor` Trait、全局运行时状态 `ActiveTheme`、线性 RGBA 渐变与毛玻璃派生方法（`.blend()` / `.frosted_backdrop()`），以及自动化质量校验器 `validate_palette()`。
- **上层应用自主定义主题体系**：上层桌面应用在自身代码中实现 `ThemeDescriptor`，自主决定默认深/浅主色调（`accent` / `on_accent`）及可选扩展主题列表，并在启动时通过 `perch_ui::init(cx, app_theme)` 注入。底层所有通用组件均纯函数式消费 `ThemePalette` 语义令牌，对具体品牌色零感知。

---

## 2. 视觉降噪与人体工学 UX 准则

### 2.1 90 / 8 / 2 色彩视觉配比

- **90% 中性明度基底**：`console_bg`、`panel`、`background`、`surface`、`elevated` 与三级中性文本（`text`、`muted`、`subtle_text`），承载绝大多数界面面积。
- **8% 品牌强调焦点**：`accent` 仅赋予**当前屏幕第一主操作按钮**、**左侧导航激活竖条**、**已开启态开关**与 **Hero 右上角微光晕**。常规辅助徽章一律使用低饱和 `secondary` 中性胶囊。
- **2% 状态微信号**：运行/在线（`success`）、待处理/高占用提醒（`warning`）、故障/高危操作（`danger`）优先采用 `6px–8px` 呼吸/静态圆点或轻量文字着色，仅在确实需要用户干预时才渲染着色胶囊。

### 2.2 三级信息权重与渐进式披露（L1 / L2 / L3）

每个视图必须明确区分视觉优先级，杜绝“所有信息都在抢眼球”：

1. **L1 核心行动焦点**：页面主标题、顶层核心汇总指标（不超过 3–4 项，采用扁平内联大字号等宽数字，禁止“大卡片里套四个小边框卡片”的盒中盒噪音），以及当前详情页最高频的开关或控制矩阵。
2. **L2 结构导览（两行列表上限）**：主从视图的左侧列表行严格限制在 **2 行信息密度以内**（第一行：主名称 + 右对齐轻量状态点/计数；第二行：单行截断摘要），禁止在列表项中堆叠多枚彩色标签与长路径。
3. **L3 技术细节下沉**：完整文件路径、源码/日志原文、环境变量掩码、详细参数表单等低频技术信息，统一收拢至底部分段/折叠 `console_bg` 静默凹槽或“编辑”模态弹窗中。**日常界面卡片文案严禁复述底层工程实现术语**（如文件解析库名或内部同步算法名）。

### 2.3 费茨定律与操作人体工学（Fitts's Law & Ergonomics）

- **整卡可点大热区**：频繁切换的列表开关或客户端启停矩阵，必须将整张卡片/行（`toggle_option_card` / `radio_option_card`，最小高度 `46px–54px`）设为完整点击热区，避免强迫用户精确瞄准 `40×22px` 的开关滑块。
- **高频主导航精简 + 双栏分类设置工作台弹窗**：
  - 左侧主导航栏严格收敛在 **`3–5` 个高频业务视图**。
  - 低频的**软件设置（Settings）**严禁占用主导航一级栏位，也严禁将全部设置项塞进单列窄弹窗；全系列应用统一设计为侧栏左下角工具条（或紧凑顶栏工具区）独立的**齿轮图标按钮**（绑定快捷键 `Ctrl+,` / `⌘,`），点击后以 **`920×640px` 双栏分类设置工作台弹窗（`settings_workbench_modal`）**居中弹出，改完即关，不打断用户当前选中的业务上下文。
- **键盘优先与按需焦点环**：
  - 启动时通过 `perch_ui::init` 注册 `install_focus_visibility_tracker`：鼠标点击交互时不显示刺眼焦点外框；一旦用户按下 `Tab` 键进入键盘导航，自动激活 `with_focus_visible` 的 `accent` 焦点描边。
  - 全局约定快捷键：`Ctrl+,` / `⌘,` 打开设置弹窗，`/` 或 `Ctrl+K` / `⌘K` 聚焦当前搜索框，`Esc` 逐层关闭当前弹窗或清空筛选。

---

## 3. 主题抽象契约、对比度门禁与动态缩放

### 3.1 上层主题契约与 `validate_palette` 门禁

上层应用通过实现 `perch_ui::ThemeDescriptor`（使用 `ThemePalette::from_hex_spec(HexPaletteSpec { ... })` 构建色板，并在启动时调用 `perch_ui::init(cx, initial_theme)` 注入）完成主题接入。所有上层实现的 `ThemePalette` 必须在应用单测中调用 `perch_ui::validate_palette(&palette)` 通过以下硬性数学门禁：

- **深色模式严格递增**：`luminance(console_bg) < luminance(panel) < luminance(background) < luminance(surface) < luminance(elevated)`
- **浅色模式严格递增**：`luminance(panel) < luminance(background) < luminance(surface) <= luminance(elevated)`
- **无障碍对比度底线**：
  - `text` 相对全部 8 类承载表面（`background`、`panel`、`surface`、`elevated`、`console_bg`、`selection`、`hero_bg`、`nav_capsule_bg`）对比度 **`>= 4.5:1`**（系列品牌主题正文目标为 **`>= 11.0:1` WCAG AAA**）。
  - `on_accent` 相对 `accent`、`on_danger` 相对 `danger` 对比度 **`>= 3.5:1`**。
- **无漂移主题渐变**：所有自定义双色通过 `ThemePalette::theme_color(light, dark)` 绑定背景亮度因子 `dark_t()`，在 `240ms` `PaletteCrossfade` 期间与全局令牌保持零色偏同步线性插值。

### 3.2 `16px` 基准动态缩放（`ui_length`）

全局以 `BASE_REM_SIZE = 16.0` 为基准，所有组件宽高、内边距、间距、圆角与字号必须调用 `perch_ui::theme::ui_length(px)` 转换为 `gpui::Rems`，严禁在业务视图中硬编码不可缩放的 `px()` 字号或控件尺寸，从而天然支持全局界面缩放（紧凑 / 标准 / 舒适）。

### 3.3 大小字混排与统计指标字面底对齐（Optical Bottom Alignment）

在 GPUI `0.3.0` 中，`TaffyLayoutEngine` 未向 Taffy 注入字体基线度量（`first_baselines`），因此 Flex 容器上的 `.items_baseline()` 会退化为**行盒底边对齐**（与 `.items_end()` 等效）；同时 `paint_line` 将文字基线定位在 `(line_height + ascent - descent) / 2` 处。阿拉伯数字（`0–9`）无下行部（Descender），大字号默认行盒底部存在约 `6–9px` 空白，而小字号中文字符字面下缘会下探至西文基线以下约 `1.5–2px`。若直接横排混放不同字号且使用默认行高，会导致**大号统计数字明显悬空偏高、右侧小字标签下沉错位**。

所有横向并排的“大号数值 + 小号标签/单位”组合必须遵守以下**光学字面底对齐规则**：

1. **禁止裸用 `.items_baseline()` + 默认行高**：不同字号文本横向底部对齐时，外层 Flex 行统一显式声明 `.items_end()`，并为两侧文本显式锁死紧凑 `line_height` 与光学底补偿 `pb`。
2. **Hero 大号统计条标准配方（`22px` 等宽数字 + `12px` 说明标签）**：
   - 统一优先复用 `perch_ui::components::{inline_kpi_strip, inline_kpi_item, inline_kpi_numeral}`。
   - **大号数值**：`font_family("monospace")` · `text_size(ui_length(22.0))` · **`line_height(ui_length(22.0))`** · `FontWeight::BOLD`（消除默认行高产生的底部冗余下行空白）。
   - **小号标签**：`text_size(ui_length(12.0..12.2))` · **`line_height(ui_length(14.0))`** · **`pb(ui_length(2.5))`**（补偿大号数字盒底基线余量与汉字字面下缘，使数字底边与汉字/西文字面底缘严格落在同一水平像素行）。
   - **组间分隔细线**：竖向 `1px` 分隔线高度取 `ui_length(18.0)` 并在外层条带 `.items_center()` 中垂直居中，与 `22px` 数字的约 `16px` 实际视觉字高匹配。
3. **紧凑卡片行内混排配方（`14px` 数值 + `12px` 前缀/单位）**：
   - 外层行使用 `.flex().items_end()`，`14px` 数值锁死 `.line_height(ui_length(16.0))`，`12px` 标签锁死 `.line_height(ui_length(14.0))`（两者基线距各自盒底均为 `2.0px`，零偏差对齐）。

---

## 4. 跨平台窗口外壳、控制按钮与关闭生命周期

Perch 系列在三大桌面操作系统上采用统一的 `appears_transparent: true` 无边框一体化壳层，但严格尊重各平台的人体工学肌肉记忆：

### 4.1 三端标题栏与窗口控制按钮策略

| 平台 | 窗口配置 (`WindowOptions`) | 控制按钮策略 | 标题栏拖拽与双击行为 |
| :--- | :--- | :--- | :--- |
| **macOS** | `appears_transparent: true`，原生 `traffic_light_position` | **隐藏自绘右上角三键**，启用原生红绿灯：常规侧栏定位于 `(16.0, 15.0)`（在 `44px` 顶栏内光学居中，右侧留出 `82px` 避让区）；`80px` 窄图标轨定位于 `(13.0, 15.0)`；原生全屏时自动取消内缩偏移 | 单击调用 AppKit `-[NSWindow performWindowDragWithEvent:]` 原生拖拽；双击调用 `window.titlebar_double_click()`；深浅色同步切换 `NSAppearanceNameDarkAqua / Aqua` |
| **Windows** | `appears_transparent: true` | **右上角渲染 `perch_ui::components::window_controls`**（绑定 `WindowControlArea::{Min, Max, Close}`，完整兼容 Win11 悬停分屏布局 Snap Layouts 与 Aero Snap） | 原生 DWM 接管拖拽与贴边分屏；同步调用 `DwmSetWindowAttribute` 写入沉浸式深色 (`20`)、原生圆角偏好 `DWMWCP_ROUND (33)` 与边框色 (`34`)；启动时校验 `ShowWindow(SW_SHOWNORMAL)` |
| **Linux** | `WindowDecorations::Client` (CSD) | **CSD 模式下渲染右上角 `window_controls`**；若运行于强制服务端装饰（SSD）的窗口管理器下，自动隐藏自绘三键防止双标题栏 | 顶栏空白区左键单击调用 `window.start_window_move()`，双击调用 `window.zoom_window()` |

### 4.2 顶栏右侧工具簇与自绘窗口控制区统一标准（Topbar Trailing Cluster & `window_controls`）

为彻底消除不同应用在顶栏右上角出现“裸露无底色图标与有边框徽章混搭”、“搜索框形态各异”或“分割线与三键边距不一致”的视觉割裂，Perch 系列所有桌面应用（Quaker、Waldo、Preen 等）在 `44px` 统一顶栏（`UNIFIED_HEADER_HEIGHT = 44.0`）右侧**必须严格遵循同一套微表面几何、固定顺序与分割边距**：

```text
  ... 顶栏拖拽区 ...   [可选业务状态胶囊]  [🔍 搜索… ⌘K]  [中]  [☀]  [🔔]  │  [ ─ ] [ □ ] [ × ]
                       └─ h:28px r:8px ─┘ └─ h:28px r:8px ┴── 28×28px r:8px ┘ │  └── 34×28px r:7px ──┘
                                            组内统一间距 gap: 6px             1×16px      pr: 10px
```

1. **统一 `28px` 微表面高度与 `8px` 圆角（消除 Ghost 裸图标与实底按钮混搭）**：
   - 顶栏右侧所有工具控件统一锁定高度 **`28px`**、圆角 **`8px`**、底色 **`surface`**、描边 **`1px border_subtle`**（悬停升至 `elevated` + `border`，按下 `hover`），组内水平间距统一 **`gap: 6px`**。
   - **严禁在同一顶栏工具簇内混用无边框透明 `Ghost` 裸图标与有边框实底按钮**。
   - 公共组件映射：
     - **命令/全局搜索触发胶囊**：统一复用 `perch_ui::components::topbar_search_trigger`（高 `28px` · 圆角 `8px` · 左侧 `13px` `Search` 图标 + `12px` 简洁文案 `"搜索…"` / `"Search…"` + 右侧内嵌 `18px` 高 `panel` 底色快捷键帽如 `⌘K` 或 `/`）。
     - **单字/短码状态切换键（如中英文 `中` / `EN`）**：统一复用 `perch_ui::components::topbar_badge_button`（`min_w: 28px` · `h: 28px` · `px: 7px` · 圆角 `8px` · `11px Semibold`）。
     - **方形单图标工具键（如深浅色 `Sun` / `Moon`、通知 `Bell`）**：统一复用 `perch_ui::components::topbar_icon_button`（`28×28px` · 圆角 `8px` · 内部图标 `13.5×13.5px` `muted`，悬停提亮至 `text`）。
     - **可选业务状态/更新胶囊**（如运行态资源胶囊、新版本提醒胶囊）：高度同样严格对齐为 **`28px`**、圆角 **`8px`**，置于搜索胶囊左侧。
2. **固定从左到右排列顺序**：
   - 严格固定为：**`[可选业务状态/更新胶囊]` → `[搜索触发胶囊]` → `[语言切换 (如有)]` → `[深浅色切换]` → `[通知中心 (如有)]` → `[1×16px 竖向分割线]` → `[最小化 / 最大化 / 关闭三键]`**。
3. **统一分割线与自绘控制三键规格（`topbar_window_controls_divider` + `window_controls`）**：
   - **顶栏右内边距**：当显示自绘三键（`uses_custom_window_controls(window) == true`）时，顶栏最右侧 `pr` 统一锁定为 **`10px`**（无自绘三键时为 `18px`）。
   - **竖向分割线**：工具簇与窗口三键之间统一插入 `topbar_window_controls_divider(p)`（外层 `px: 3px` 配合父级 `gap: 6px` 形成左右各 `9px` 对称呼吸间距，内部 `1px × 16px` `border_subtle` 细线垂直居中）。
   - **单键几何（`window_controls`）**：全系列 100% 复用 `perch_ui::components::window_controls`，严禁各应用私自手写三键；单键宽 **`34px` × 高 `28px`**，圆角 **`7px`**，三键间距 **`2px`**，内部矢量图标 **`12×12px`**（`WinMin`、`WinMax` / `WinRestore`、`WinClose`）。
   - **视觉反馈**：
     - 窗口处于焦点时三键图标统一采用 `muted.mix(text, 0.35)`（关闭键在常规静止态下与最小化、最大化保持完全一致的克制灰阶，不提前发亮抢戏）；窗口失焦时自动降为 `subtle_text` 传达非活跃态。
     - 最小化与最大化键悬停采用低透明度中性底色；**关闭键悬停固定采用警示红 `#E04F54` 配纯白图标**，按下态加深 `16%`。
     - 按钮容器必须阻断左键 `on_mouse_down` 冒泡，防止点击按钮误触发顶栏拖拽。

### 4.3 关闭按钮、确认弹窗与驻留托盘生命周期

- **无后台常驻职责的纯桌面工具**：点击关闭默认直接退出进程（或提供可选托盘偏好）。
- **含后台守护进程或服务职责的应用**：拦截 `on_window_should_close`，支持隐藏至系统托盘；首次关闭弹出全系列统一的 **`440px` 关闭确认弹窗**（标题 `"关闭 <App>"` / `"Close <App>"`，`22×18px` 内边距，`15px` 圆角，`surface` 底色 + `border_strong` 描边 + `shadow_xl`；复选框文案固定为简洁的 **`"记住我的选择"` / `"Remember my choice"`**，不附加括号补充说明；底部右对齐 `[取消 (Ghost), 退出 <App> (Outline), 收起到托盘 (Primary)]`）。
- **驻留系统托盘菜单三段式精简标准**：所有常驻托盘菜单统一划分为 **上（1–2 行只读核心状态） / 中（高频快捷操作，动态名称强制字符宽度截断防撑宽） / 下（按需新版本提示 + `设置…` + `退出 <App>`）** 三段。
- **隐藏/关闭前的定时器清理红线**：在隐藏或销毁窗口前，**必须调用 `perch_ui::motion::cancel_throttled_refreshes_for_window(window, cx)`** 取消该窗口关联的全部节流刷新任务，杜绝后台驻留期间产生无效前台唤醒。

---

## 5. 圆角体系、平铺自适应与八向缩放手柄

### 5.1 四级标准圆角令牌

| 令牌 | 默认数值 | 适用层级 |
| :--- | :---: | :--- |
| `window_radius` | `14.0px` | 悬浮态桌面主窗口外轮廓（内层容器与遮罩使用 `13.0px` = `window_radius - 1.0`） |
| `radius_lg` | `15.0px` | Hero 顶部横幅、一级内容卡片（`surface_card`）、模态弹窗主体 |
| `radius` | `9.0px` | 标准按钮、输入框（`TextInput`）、侧栏导航项、独立工具图标按钮 |
| `radius_sm` | `7.0px` | 分段控制器内部滑块、窗口控制单键、紧凑徽章与行内快捷键提示 |

### 5.2 平铺桌面自适应直角（Tiling-Aware Corners）

主窗口根容器与全窗遮罩必须统一调用 `window_corner_radii(window, 14.0)` 与 `inner_window_corner_radii(window, 14.0)`：

- 当窗口处于 **最大化（`is_maximized`）** 或 **全屏（`is_fullscreen`）** 时，四角圆角自动归零为 `0px`。
- 当在 Linux Wayland/X11 平铺窗口管理器（Hyprland、Sway、i3、KDE Tile 等）中收到 `Decorations::Client { tiling }` 贴边标记时，**凡贴靠屏幕或相邻窗口的边角自动切为 `0px` 直角**，未贴靠的自由角保留 `14px` 圆角。
- **Canvas 圆角防溢出**：任何在卡片内使用 `gpui::canvas` 绘制的几何图形（如 `hero_card_with_glow` 的雷达扩散圆弧），落笔点必须经 `point_in_rounded_rect(lx, ly, w, h, radius)` 判定，严禁线条刺出圆角边界。

### 5.3 GPUI 圆角容器子层背景防尖角溢出规范（Child Corner Clipping Guard）

在 GPUI `0.3.0` 渲染管线（`gpui::Style::overflow_mask` 与 `Style::paint`）中，`.overflow_hidden()` 生成的 `ContentMask<Pixels>` **仅为轴对齐矩形裁剪框**（按边框宽度向内收缩 `1px`），**不会对子元素的 `.bg(...)` 矩形填充执行圆角几何裁剪**；同时绘制顺序固定为“① 父级圆角背景 → ② 全部子元素 → ③ 父级 `1px` 圆角描边”。若任何触及圆角父容器四角的子元素携带直角非透明 `.bg(...)`，其 `90°` 直角像素会在 `[1px..5px]` 区域刺出父级圆角描边弧线外，形成四角直角尖点。

所有基于 `perch-ui` 的窗口外壳与圆角模态容器必须严格遵守以下三条防尖角约束：

1. **主窗口双栏贴角强制绑定 `inner_window_corner_radii(window, 14.0)`（`13.0px`）**：
   - 外层 `framed` 容器绑定 `outer_corners`（`14.0px`），仅在 `Decorations::Client` 且非最大化/全屏时绘制 `.border_1()`；当合成器高斯模糊激活时，外层 `framed` 底色取 `Color::TRANSPARENT` 防止半透明双层叠色。
   - **左侧通高导航栏（`panel` 底色，触及左上角与左下角）**：必须显式设置 `.rounded_tl(inner.top_left).rounded_bl(inner.bottom_left)`。
   - **右侧主工作区列（`background` 底色，触及右上角与右下角）**：必须显式设置 `.rounded_tr(inner.top_right).rounded_br(inner.bottom_right)` 并统一承载 `.bg(p.background)`。
2. **贴角孙级容器禁止重复铺设直角实底**：
   - 右侧主列内部的 `44px` 顶栏（`perch_ui::components::unified_topbar`）及主从视图内部的子滚动面板（如 `left_rail` / `right_detail`）默认保持透明底色以直接透出右侧主列已圆角化的 `p.background`，**严禁**在触及右上角或右下角的孙级节点上重复添加无圆角的 `.bg(p.background)`。
   - 若圆角复合组件内部确实包含触及外框边角的异色子块（例如 `settings_workbench_modal` `14px` 外框下的左分类轨 `panel` 与右滚动区 `background`，或 `theme_mini_preview` `8px` 外框下的迷你侧栏），必须对触及外角的子块显式设置 `R_outer - 1px`（`13px` / `7px`）的对应单角圆角。
3. **八向缩放手柄与裁剪框同级解耦**：
   - 最外层返回无背景、无边框的透明定位根 `div().size_full().relative().child(framed).children(window_resize_handles(window))`，确保 `5px` 边缘与 `10×10px` 角落拖拽热区完整覆盖最外圈 `1px` 描边而不被 `framed` 的 `overflow_hidden` 内缩裁剪。

### 5.4 无边框八向缩放手柄（`window_resize_handles`）

在 CSD 窗口根视图顶层挂载 `window_resize_handles(window)`：

- 四边缩放热区厚度为 `5px`，四角对角缩放热区为 `10×10px`，开启 `.occlude()` 拦截指针并绑定对应方向缩放光标，按下左键直接调用 `window.start_window_resize(edge)`。
- 最大化、全屏或对应边处于 `tiling` 贴靠态时，自动移除该边/角的缩放热区。

---

## 6. 合成器级高斯背景模糊与实色安全回退

### 6.1 “先验证合成器能力、后启用半透明”铁律

为防止在不支持背景模糊的桌面环境下出现“窗口半透明透出背后杂乱文字导致界面无法阅读”的严重缺陷，Perch 系列严格执行**合成器实测门禁（Compositor-Verified Backdrop Blur）**：

1. **环境变量显式覆盖优先**：检查 `PERCH_WINDOW_BLUR` 或 `<APP>_WINDOW_BLUR`（`1/true/on/force` 强制开启；`0/false/off` 强制关闭；未设置或 `auto` 进入自动探测）。
2. **三端自动探测机制**：
   - **macOS**：原生支持，返回 `true`。
   - **Windows**：未设置 `GPUI_DISABLE_DIRECT_COMPOSITION=1` 时返回 `true`。
   - **Linux**：
     - **Wayland 原生协议探测**：直连当前 Wayland Socket 发送 24 字节 `wl_display.get_registry` + `wl_display.sync` 握手探测（`250ms` 超时保护），核实合成器是否实际广播 `org_kde_kwin_blur_manager` 全局接口。
     - **GNOME Shell 扩展核验**：若桌面环境为 GNOME，进一步核验 `blur-my-shell@aunetx` 扩展已安装、处于活跃启用态（`state = 1`），且其 `dconf` 应用规则覆盖当前窗口 `APP_ID`。
     - 上述任一满足才返回 `true`，否则一律判定为不支持（`false`）。

### 6.2 毛玻璃透明度分层配方与实色回退

- **当用户开启模糊 且 `perch_ui::shell::detect_compositor_window_blur_support(APP_ID, Some(ENV_VAR))` 探测通过时**：
  - 窗口背景通过 `perch_ui::shell::platform_window_background` 设为 `WindowBackgroundAppearance::Blurred`。
  - 直接调用 `ThemePalette::frosted_backdrop()` 仅对背景层注入梯次 Alpha，**前景文字、描边、主按钮与浮层保持高不透明以保障锐利对比度**：
    - **深色模式**：`panel: 0.74` · `background: 0.78` · `console_bg: 0.80` · `surface: 0.82` · `input_bg: 0.82` · `elevated: 0.92`
    - **浅色模式**：`panel: 0.78` · `background: 0.82` · `console_bg: 0.84` · `surface: 0.86` · `input_bg: 0.88` · `elevated: 0.94`
- **当合成器不支持 或 用户关闭模糊时**：
  - 色板保持 `1.0` 完全不透明实色（Linux CSD 下 `WindowBackgroundAppearance` 设为 `Transparent` 仅用于透明裁切 `14px` 窗口圆角四角外侧像素，窗口内根背景必须为 `1.0` 实色；Windows 与 macOS 设为 `Opaque`）。

---

## 7. 主体页面布局范式

### 7.1 标准双栏桌面壳层（Standard Workbench Shell）

```text
┌──────────────────┬──────────────────────────────────────────────────────┐
│ [● ● ●] (macOS)  │ 视图主标题          [可选状态] [🔍 搜索… ⌘K] [中][☀]│[─ □ ×]│ <- 44px 统一轻量顶栏
│ 品牌徽标 + 名称   ├──────────────────────────────────────────────────────┤
│                  │                                                      │
│ ┃ 总览           │   主工作区画布 (自适应滚动 / 主从双栏)                 │
│   业务视图 A     │   - 总览页：Hero 辉光横幅 + 2×2 高内聚业务卡片         │
│   业务视图 B     │   - 主从页：左 276px 检索列表 + 右高内聚操作详情台     │
│                  │                                                      │
│                  │                                                      │
│ ──────────────── │                                                      │
│ ● 运行就绪   [⚙] │                                                      │ <- 独立设置图标按钮
└──────────────────┴──────────────────────────────────────────────────────┘
   204px–216px 通高侧栏 (`panel`)                  主画布 (`background`)
```

- **左侧通高导航栏（`perch_ui::shell::SIDEBAR_WIDTH = 208px`，`panel` 底色 + 右侧 `1px` `border_subtle` + 左上/左下 `inner_window_corner_radii` `13px` 内圆角）**：
  - 中部采用 `sidebar_nav_track`（单行高 `39px`，激活态带左侧 `3×18px` 品牌色发光竖条与 `200ms` 滑动背景胶囊）。
  - 底部直接使用公共组件 `perch_ui::components::sidebar_footer_bar`（左侧安静状态点胶囊 + 右侧 `34×34px` `settings_trigger_button` 独立设置齿轮图标按钮）。
- **右侧主工作区列（`background` 底色 + 右上/右下 `inner_window_corner_radii` `13px` 内圆角）与顶部 `44px` 统一顶栏（`perch_ui::components::unified_topbar` / `UNIFIED_HEADER_HEIGHT = 44.0`）**：
  - `unified_topbar` 本身不铺设直角背景，直接透出右侧主列已带右上内圆角的 `background` 底色，从根源避免右上角直角底色刺出窗口圆角描边；左侧展示当前视图简洁主标题，右侧遵循 §4.2 统一放置 `28px` 微表面工具簇（`topbar_search_trigger`、`topbar_badge_button`、`topbar_icon_button`）、`topbar_window_controls_divider` 与（`perch_ui::shell::uses_custom_window_controls` 判定下的）`window_controls`。

### 7.2 三种标准内容区母版与公共组件映射

1. **总览仪表盘母版（Dashboard Pattern）**：
   - 内容区最大宽度 `1040px`（窗口窄于 `860px` 时自动响应式折行）。
   - 顶部采用 `hero_card_with_glow` 搭配 `inline_kpi_strip` / `inline_kpi_item` + `inline_kpi_numeral`（扁平细线分隔的大字号等宽指标条，遵循 §3.3 光学字面底对齐配方，杜绝盒中盒边框噪音与大小字高低错位）；下方配合 `2` 列高内聚实体卡片网格。
2. **主从精细管理母版（Master-Detail Studio Pattern）**：
   - 左栏（`268px–300px`）：顶部带 `/` 快捷键提示与一键清空的 `TextInput` 搜索框 + 轻量筛选条 + 严格两行式列表。
   - 右栏（主详情工作台，`22px–26px` 充裕内边距）：顶部标题与编辑操作 → **中部 L1 核心焦点采用 `ergonomic_switch_tile`（整卡可点 `>= 54px` 弹簧开关磁贴矩阵）** → 底部 L3 渐进式披露技术凹槽。
3. **多栏专业控制台变体（Multi-Pane Console Pattern）**：
   - 当核心业务以实时流式终端与资源树为中心时，可将左侧拆分为 `58px–80px` 窄图标轨 + `224px–460px` 可调宽资源树侧栏 + 中央画布 + 可选右侧检查器，但色彩语义、顶栏高度、窗口控制与动效令牌保持 100% 同源。

---

## 8. 弹出层、双栏设置工作台与轻提示体系

所有浮层组件必须挂载于窗口根视图顶层，并使用 `inner_window_corner_radii(window, 14.0)` 裁切遮罩四角，严禁半透明遮罩越出窗口圆角外框：

| 组件 (`perch_ui::components`) | 基准几何 | 视觉层级与适用场景 | 交互与人体工学规则 |
| :--- | :---: | :--- | :--- |
| **`settings_workbench_modal`** | `920×640px` | **全系列唯一标准偏好设置容器**（`panel` 顶栏与左分类轨 + `background` 右滚动设置画布 + `surface` 分组设置卡）。专用于**应用全局软件设置** | `Ctrl+,` / `⌘,` 或左下角独立齿轮呼出；左侧分类胶囊平滑滑动切换，右侧面板 `4px -> 0px` 淡入；点击遮罩或按 `Esc` 立即关闭 |
| **`modal_overlay`** | `512px` | `scrim` 半透明遮罩 + `surface/elevated` 圆角面板 + `border_strong` 描边 + 右上角 `28×28px` `X` 按钮。仅用于**单任务新建/编辑表单、单实体批量开关抽屉**（严禁用于应用全局设置页） | 入场带 `8px` 微上浮与透明度过渡；面板内部拦截点击冒泡；点击外部遮罩或按 `Esc` 立即关闭 |
| **`alert_dialog_overlay`** | `440px` | 居中紧凑确认框，右对齐“取消（Outline）+ 确认（Danger / Primary）”双按钮。仅用于**不可逆删除、吊销授权或首次关闭至托盘确认** | 禁止用于普通无风险开关操作；支持键盘 `Esc` 取消 |
| **`toast_overlay`** | `<= 520px` | 锚定于窗口顶部 `52px` 居中（或底部角落）的悬浮轻胶囊，带 `7px` 状态圆点（浅色主题下采用深色高对比胶囊保证醒目度） | 用于即时保存、拷贝成功、握手自检结果等非阻塞反馈；`160ms` 淡入、停留约 `2.4s` 自动消散，不抢夺输入焦点 |

### 8.1 双栏分类设置工作台统一标准（Settings Workbench Standard）

Perch 系列所有桌面应用（Quaker、Waldo、Preen 等）的软件设置界面**必须 100% 统一采用双栏分类设置工作台架构**，彻底杜绝将多领域配置挤压在单列长滚动窄弹窗中：

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ [⚙] 软件设置                                                           [×]   │ <- 60px 顶栏 (`panel`)
│     工作区偏好、主题外观、核心服务与软件更新                                 │
├────────────────────┬─────────────────────────────────────────────────────────┤
│ PREFERENCES        │ 分类主标题 (`settings_page_header`)        [可选状态签] │
│ ┃ 外观与交互       │ 一句话说明当前分类管理的职责边界                        │
│   业务/服务配置    │ ─────────────────────────────────────────────────────── │
│   运行与诊断       │ ┌─ 界面主题 (`settings_section_card`) ────────────────┐ │
│   软件更新      ●  │ │ 主题说明文案                         [全部|深色|浅色]│ │
│                    │ │ ┌───────────────────────┐ ┌───────────────────────┐ │ │
│                    │ │ │[迷你工作台] 默认深色 ✓│ │[迷你工作台] 默认浅色  │ │ │
│                    │ │ └───────────────────────┘ └───────────────────────┘ │ │
│                    │ └─────────────────────────────────────────────────────┘ │
│ ────────────────── │ ┌─ 窗口与交互 (`settings_section_card`) ──────────────┐ │
│ ● 服务运行中  6 项 │ │ [ 窗口背景高斯模糊 (整卡 >=52px 可点热区)      (●) ] │ │
│ AppName v0.x.y     │ └─────────────────────────────────────────────────────┘ │
└────────────────────┴─────────────────────────────────────────────────────────┘
  206px 左分类导航轨 (`panel`)               右侧独立滚动设置画布 (`background`, `p: 24px`)
```

1. **标准外壳与比例（`settings_workbench_modal`）**：
   - 基准尺寸 **`920×640px`**（随 `ui_length` 全局缩放，并在小窗口下受 `20px` 外边距与 `max_w_full / max_h_full` 自适应约束），圆角 `14px`，入场带 `14px -> 0px` 顺滑微上浮与遮罩透明度插值。
   - **`60px` 顶部标题栏**：左侧为 `34×34px`（圆角 `10px`、`accent @ 13%` 浅底 + `accent @ 22%` 描边）齿轮徽标 + 双行标题（`14px Semibold` `"软件设置"` + `12px subtle_text` 职责摘要）；右侧为 `28×28px` 关闭按钮。
2. **左 `206px` 分类导航轨与状态脚标**：
   - 顶部以 `10px Bold` 大写眉标 `"PREFERENCES"` 引导，下方挂载 `settings_nav_track` + `settings_nav_item`（单行高 `36px`，激活态带左侧 `3×18px` 品牌色竖条、`200ms` 跟手胶囊及 `15px` `accent` 矢量图标；支持右侧 `6px` 更新/告警提示圆点）。
   - 底部通过 `1px border_subtle` 分隔出安静脚标：第一行左展示 `status_dot` + 服务运行状态、右展示核心资产计数；第二行以等宽字体展示 `<AppName> v<Version>`。
3. **右侧独立滚动设置画布（`p: 24px`，组间距 `20px`）**：
   - 每个分类顶部固定以 **`settings_page_header`** 开篇（`16px Semibold` 分类标题 + `12px muted` 描述 + `1px border_subtle` 底部分割线 + 可选右侧状态徽章）。
   - 内容按职责拆分为若干 **`settings_section_card`**（`surface` 底色、`1px border_subtle` 描边、`12px` 圆角、`16px` 内边距、`14px Semibold` 卡片小标题）。
   - **“外观与交互”首屏强制一致性**：所有应用的第一个分类固定为 **外观与交互**，顶部提供 `全部 | 深色 | 浅色` 分段筛选器与 **双列主题色卡矩阵（`theme_swatch_card` + `66×44px` `theme_mini_preview` 迷你工作台实景预览）**，直观呈现候选色板的侧栏、激活胶囊、顶栏、Hero 与终端凹槽配色（应用专属默认品牌深/浅色排在首位并标记 `"默认"` 徽章，后接通用中立 IDE 预设，严禁混入其他兄弟产品的专属品牌色），下方紧接语言/缩放、合成器高斯模糊与减弱动画的整卡可点开关磁贴（`min-h >= 52px`）及键盘快捷键速查卡。
   - **“软件更新”尾栏一致性**：支持在线更新的应用将 **软件更新** 置于分类轨末尾（发现新版本或待重启时在导航项右侧点亮 `6px` 状态圆点），卡片内采用 `settings_kv_row` 清晰对齐当前运行版本、安装渠道与检查/升级进度操作。

---

## 9. 图标、输入与动效性能红线

### 9.1 矢量图标与输入规范

- **零 Emoji 图标原则**：界面导航、按钮、状态徽章与工具栏严禁使用 Emoji 充当 UI 图标；一律使用 `perch_ui::icons::IconName` 提供的 `currentColor` 矢量 SVG，应用专属品牌或第三方客户端 Logo 通过 `PerchAssets::new().with_extra_asset(...)` 扩展注入。
- **全功能原生输入（`perch_ui::input::TextInput`）**：所有单行文本输入统一采用 `TextInput` 实体（完整支持中文 UTF-16 IME 候选词合成、前置搜索图标、一键清空按钮、水平滚动、等宽字体模式，以及敏感 Token/密钥字段的密码圆点遮罩与一键显隐切换）。

### 9.2 统一动效时序阶梯（`perch_ui::motion`）

| 级别 | 常量 | 时长 | 典型场景 |
| :--- | :--- | :---: | :--- |
| **Micro** | `DURATION_MICRO` | `100ms` | 按钮按压反馈、窗口控制键悬停、输入框焦点描边 |
| **Fast** | `DURATION_FAST` | `160ms` | 列表行悬停、拷贝成功图标变形、Toast 淡入 |
| **Accordion** | `DURATION_ACCORDION` | `180ms` | `animated_collapse` 实测自然高度平滑展开/收起 |
| **Glide** | `DURATION_GLIDE` | `200ms` | 侧栏激活胶囊与水平分段控制器滑块位移 |
| **Standard** | `DURATION_STANDARD` | `220ms` | `PageTransition` 视图切换、模态弹窗进出场 |
| **Theme / Spring** | `DURATION_THEME` / `DURATION_SPRING` | `240ms` | 全局主题 `PaletteCrossfade`、带 ~5% 轻微回弹的 `toggle_switch` |
| **Spin** | `DURATION_SPIN` | `900ms` | `button_with_spinner` / `spinning_icon` 异步加载旋转 |
| **Ambient Pulse** | `DURATION_PULSE` | `2200ms` | 仅窗口聚焦时运行的 Hero 雷达波与状态呼吸点 |

### 9.3 三条性能红线

1. **首帧 `24ms` 防跳变保护**：所有基于帧间时间差的过渡必须保留 `primed` 首帧限幅，防止重布局或冷启动慢帧导致动画直接跳过前半程。
2. **节流合并刷新（`ThrottledRefreshRegistry`）**：呼吸灯（`33ms`）与光标闪烁（`40ms`）必须走 `schedule_throttled_refresh` 合并同一窗口定时器，严禁为微弱环境动效持续请求 60–144Hz 全速 `request_animation_frame`。
3. **失焦与减弱动态 0 FPS 静止**：当窗口处于非活动焦点或检测到 `PERCH_REDUCE_MOTION=1` / `NO_MOTION=1` 时，`ambient_pulse_window` 必须返回 `None`，一切周期性环境动画立即停摆为静态画面，确保后台零 CPU/GPU 占用。
