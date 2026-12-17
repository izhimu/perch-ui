//! Shared domain-agnostic GPUI desktop components: Radar-Ring Hero surfaces, frameless window
//! chrome & tiling-aware resize handles, gliding sidebar & segmented pill bars, tactile buttons,
//! spring switches/option cards, progress bars, tooltips, and modal/alert/toast overlays.

use std::{
    f32::consts::{PI, TAU},
    rc::Rc,
};

use gpui::{
    AnyElement, AnyView, App, BoxShadow, ClickEvent, Context, Corners, CursorStyle, Decorations,
    Div, ElementId, FontWeight, KeyDownEvent, MouseButton, PathBuilder, Pixels, ResizeEdge,
    SharedString, Stateful, Window, WindowControlArea, canvas, div, linear_color_stop,
    linear_gradient, point, prelude::*, px, relative, size,
};

use crate::{
    color::{Color, palette_color},
    icons::{IconName, svg_icon},
    motion::{
        DURATION_ACCORDION, DURATION_FAST, SegmentedAxis, SlidingSegmentedElement,
        TransitionElement, animated_bool, animated_collapse, animated_spring, animated_transition,
        ease_out_cubic, lerp, sliding_segmented, spinning_icon, with_focus_visible,
    },
    theme::{ThemePalette, active_palette, ui_length},
};

struct TooltipView {
    text: SharedString,
}

impl Render for TooltipView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = active_palette(cx);
        div().pt(ui_length(10.0)).pl(ui_length(6.0)).child(
            div()
                .px(ui_length(10.0))
                .py(ui_length(5.0))
                .rounded(ui_length(8.0))
                .border_1()
                .border_color(p.border_strong.to_hsla())
                .bg(p.tooltip)
                .shadow_md()
                .text_size(ui_length(11.5))
                .text_color(p.tooltip_foreground.to_hsla())
                .whitespace_nowrap()
                .child(self.text.clone()),
        )
    }
}

/// Builds a GPUI tooltip callback displaying a concise hover label.
pub fn text_tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_window, cx| {
        let text = text.clone();
        cx.new(move |_| TooltipView { text }).into()
    }
}

pub fn surface_card(
    p: &ThemePalette,
    radius_px: f32,
    border_color: impl Into<Color>,
    content: impl IntoElement,
) -> Div {
    surface_card_inner(p, radius_px, border_color.into(), false, content)
}

pub fn surface_card_stretch(
    p: &ThemePalette,
    radius_px: f32,
    border_color: impl Into<Color>,
    content: impl IntoElement,
) -> Div {
    surface_card_inner(p, radius_px, border_color.into(), true, content)
}

fn surface_card_inner(
    p: &ThemePalette,
    radius_px: f32,
    border_color: Color,
    stretch_h: bool,
    content: impl IntoElement,
) -> Div {
    let shadow_color = p.theme_color(
        Color::hex_alpha(0x1a241c, 0.04),
        Color::hex_alpha(0x000000, 0.16),
    );
    div()
        .w_full()
        .when(stretch_h, |d| d.h_full())
        .flex()
        .flex_col()
        .bg(p.surface)
        .rounded(ui_length(radius_px))
        .border_1()
        .border_color(border_color.to_hsla())
        .shadow(vec![BoxShadow {
            color: shadow_color.to_hsla(),
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(10.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .child(content)
}

/// Returns `true` if local card coordinate `(lx, ly)` lies strictly inside a rounded rectangle
/// `[0..w] x [0..h]` with corner radius `rad`, preventing `canvas` strokes from bleeding past rounded corners.
#[inline]
pub fn point_in_rounded_rect(lx: f32, ly: f32, w: f32, h: f32, rad: f32) -> bool {
    if lx < 0.0 || lx > w || ly < 0.0 || ly > h {
        return false;
    }
    let r = rad.min(w * 0.5).min(h * 0.5).max(0.0);
    if r <= 0.0 {
        return true;
    }
    let dx = if lx < r {
        r - lx
    } else if lx > w - r {
        lx - (w - r)
    } else {
        0.0
    };
    let dy = if ly < r {
        r - ly
    } else if ly > h - r {
        ly - (h - r)
    } else {
        0.0
    };
    dx * dx + dy * dy <= r * r
}

/// Hero surface card with a soft top-right diagonal corner halo and delicate `1.25px` fading pulse arcs
/// (Waldo `v0.1.4` Scheme C), rendering `0%` idle wakeups when `glow_time_secs` is `None`.
pub fn hero_card_with_glow(
    p: &ThemePalette,
    glow_time_secs: Option<f32>,
    active: bool,
    radius_px: f32,
    content: impl IntoElement,
) -> Div {
    let (hero_bg, hero_border) = p.hero_colors();
    let dt = p.dark_t();
    let shadow_c = p.theme_color(
        Color::hex_alpha(0x1c2b1f, 0.05),
        Color::hex_alpha(0x000000, 0.24),
    );

    let elapsed = glow_time_secs.unwrap_or(0.0);
    let state_mul = if active { 1.0 } else { 0.45 };
    let breath = 0.5 + 0.5 * (elapsed * 1.1).sin();

    let halo_outer = p
        .accent
        .alpha((lerp(0.060, 0.072, dt) + lerp(0.022, 0.024, dt) * breath) * state_mul);
    let halo_inner = p
        .accent
        .alpha((lerp(0.055, 0.068, dt) + lerp(0.020, 0.022, dt) * breath) * state_mul);

    let halo_outer_layer = div()
        .absolute()
        .inset_0()
        .rounded(ui_length(radius_px))
        .bg(linear_gradient(
            224.0,
            linear_color_stop(halo_outer.to_hsla(), 0.0),
            linear_color_stop(Color::TRANSPARENT.to_hsla(), 0.58),
        ));
    let halo_inner_layer = div()
        .absolute()
        .inset_0()
        .rounded(ui_length(radius_px))
        .bg(linear_gradient(
            224.0,
            linear_color_stop(halo_inner.to_hsla(), 0.0),
            linear_color_stop(Color::TRANSPARENT.to_hsla(), 0.30),
        ));

    let arc_base_color = p.accent;
    let arc_peak_alpha = lerp(0.20, 0.24, dt);
    let is_animating = glow_time_secs.is_some();

    let pulse_arcs_canvas = canvas(
        move |bounds, _window, _cx| bounds,
        move |bounds, _, window, _cx| {
            let bx = f32::from(bounds.origin.x);
            let by = f32::from(bounds.origin.y);
            let bw = f32::from(bounds.size.width);
            let bh = f32::from(bounds.size.height);
            if bw <= 1.0 || bh <= 1.0 {
                return;
            }

            let scale = f32::from(window.rem_size()) / crate::theme::BASE_REM_SIZE;
            let cx_local = bw - 68.0 * scale;
            let cy_local = 26.0 * scale;
            let period = 4.6_f32;
            let segments = 96usize;
            let clip_r = (radius_px * scale - 1.0).max(0.0);

            for i in 0..2usize {
                let phase = if is_animating {
                    ((elapsed / period) + (i as f32) * 0.5).rem_euclid(1.0)
                } else {
                    0.28 + (i as f32) * 0.36
                };
                let eased_r = 1.0 - (1.0 - phase).powf(2.2);
                let arc_r = (34.0 + eased_r * 155.0) * scale;
                let env = (phase * PI).sin();
                let alpha = arc_peak_alpha * env * env * state_mul;
                if alpha < 0.004 {
                    continue;
                }

                let mut pb = PathBuilder::stroke(px(1.25));
                let mut pen_down = false;
                let mut has_segments = false;

                for step in 0..=segments {
                    let angle = (step as f32 / segments as f32) * TAU;
                    let lx = cx_local + arc_r * angle.cos();
                    let ly = cy_local + arc_r * angle.sin();
                    if point_in_rounded_rect(lx, ly, bw, bh, clip_r) {
                        let pt = point(px(bx + lx), px(by + ly));
                        if !pen_down {
                            pb.move_to(pt);
                            pen_down = true;
                        } else {
                            pb.line_to(pt);
                            has_segments = true;
                        }
                    } else {
                        pen_down = false;
                    }
                }

                if has_segments
                    && let Ok(path) = pb.build()
                {
                    window.paint_path(path, arc_base_color.alpha(alpha).to_hsla());
                }
            }
        },
    )
    .absolute()
    .inset_0();

    let ambient_glow_layer = div()
        .absolute()
        .inset_0()
        .child(halo_outer_layer)
        .child(halo_inner_layer)
        .child(pulse_arcs_canvas);

    div()
        .relative()
        .w_full()
        .bg(hero_bg)
        .rounded(ui_length(radius_px))
        .border_1()
        .border_color(hero_border.to_hsla())
        .shadow(vec![BoxShadow {
            color: shadow_c.to_hsla(),
            offset: point(px(0.0), px(3.0)),
            blur_radius: px(14.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .overflow_hidden()
        .child(ambient_glow_layer)
        .child(div().relative().w_full().child(content))
}

/// Hero surface card using the soft corner halo & resting pulse arcs by default.
pub fn hero_card(p: &ThemePalette, content: impl IntoElement) -> Div {
    hero_card_with_glow(p, None, false, p.radius_lg, content)
}

/// Hero surface card whose concentric top-right radar rings breathe gently (`radar_breath` in `0.0..=1.0`)
/// when active and window-focused.
pub fn hero_card_with_pulse(
    p: &ThemePalette,
    radar_breath: f32,
    radius_px: f32,
    content: impl IntoElement,
) -> Div {
    let (hero_bg, hero_border) = p.hero_colors();
    let dt = p.dark_t();
    let inner_alpha = lerp(0.060, 0.052, dt);
    let outer_alpha = lerp(0.042, 0.036, dt);
    let ring_inner = p.accent.alpha(inner_alpha);
    let ring_outer = p.accent.alpha(outer_alpha);
    let shadow_c = p.theme_color(
        Color::hex_alpha(0x1c2b1f, 0.05),
        Color::hex_alpha(0x000000, 0.24),
    );
    let r_in_base = 72.0 + radar_breath * 2.8;
    let r_out_base = 132.0 + radar_breath * 4.6;

    let radar_canvas = canvas(
        move |bounds, _window, _cx| bounds,
        move |bounds, _, window, _cx| {
            let scale = f32::from(window.rem_size()) / crate::theme::BASE_REM_SIZE;
            let cx_pt = f32::from(bounds.origin.x) + f32::from(bounds.size.width) - 88.0 * scale;
            let cy_pt = f32::from(bounds.origin.y) + 20.0 * scale;
            let r_in = r_in_base * scale;
            let r_out = r_out_base * scale;
            let stroke_w = px(20.0 * scale);
            let segments = 64usize;
            for (r, color) in [(r_in, ring_inner), (r_out, ring_outer)] {
                let mut pb = PathBuilder::stroke(stroke_w);
                for step in 0..=segments {
                    let angle = (step as f32 / segments as f32) * TAU;
                    let pt = point(
                        px(cx_pt + r * angle.cos()),
                        px(cy_pt + r * angle.sin()),
                    );
                    if step == 0 {
                        pb.move_to(pt);
                    } else {
                        pb.line_to(pt);
                    }
                }
                pb.close();
                if let Ok(path) = pb.build() {
                    window.paint_path(path, color.to_hsla());
                }
            }
        },
    )
    .w(ui_length(370.0))
    .h(ui_length(195.0))
    .absolute()
    .top_0()
    .right_0();

    div()
        .relative()
        .w_full()
        .bg(hero_bg)
        .rounded(ui_length(radius_px))
        .border_1()
        .border_color(hero_border.to_hsla())
        .shadow(vec![BoxShadow {
            color: shadow_c.to_hsla(),
            offset: point(px(0.0), px(3.0)),
            blur_radius: px(14.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .overflow_hidden()
        .child(radar_canvas)
        .child(div().relative().w_full().child(content))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowChromeTone {
    Standard,
    Airlock,
}

#[derive(Debug, Clone, Copy)]
pub struct WindowChromeLabels {
    pub minimize: &'static str,
    pub maximize: &'static str,
    pub restore: &'static str,
    pub close: &'static str,
}

impl WindowChromeLabels {
    pub const ZH: Self = Self {
        minimize: "最小化",
        maximize: "最大化",
        restore: "向下还原",
        close: "关闭",
    };

    pub const EN: Self = Self {
        minimize: "Minimize",
        maximize: "Maximize",
        restore: "Restore",
        close: "Close",
    };
}

impl Default for WindowChromeLabels {
    fn default() -> Self {
        Self::ZH
    }
}

/// Unified cross-platform window control trio (Minimize, Maximize/Restore, `#e04f54` Close).
pub fn window_controls(
    p: &ThemePalette,
    tone: WindowChromeTone,
    labels: WindowChromeLabels,
    focused: bool,
    maximized: bool,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let (idle_fg, hover_fg, neutral_hover_bg) = match tone {
        WindowChromeTone::Airlock => (
            if focused {
                Color::hex(0xa2b8ab)
            } else {
                Color::hex(0x748a7d)
            },
            Color::hex(0xf0f8f3),
            Color::hex_alpha(0xd3ecce, 0.10),
        ),
        WindowChromeTone::Standard => (
            if focused {
                p.muted.mix(p.text, 0.35)
            } else {
                p.subtle_text
            },
            p.text,
            p.theme_color(
                Color::hex_alpha(0x0f1a14, 0.075),
                Color::hex_alpha(0xffffff, 0.08),
            ),
        ),
    };
    let close_hover_bg = Color::hex(0xe04f54);
    let (max_icon, max_tip) = if maximized {
        (IconName::WinRestore, labels.restore)
    } else {
        (IconName::WinMax, labels.maximize)
    };

    div()
        .flex()
        .items_center()
        .gap(ui_length(2.0))
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .child(single_window_control_btn(
            "perch-win-min",
            "perch-grp-min",
            WindowControlArea::Min,
            IconName::WinMin,
            labels.minimize,
            idle_fg,
            hover_fg,
            neutral_hover_bg,
            |_, window, _| window.minimize_window(),
        ))
        .child(single_window_control_btn(
            "perch-win-max",
            "perch-grp-max",
            WindowControlArea::Max,
            max_icon,
            max_tip,
            idle_fg,
            hover_fg,
            neutral_hover_bg,
            |_, window, _| window.zoom_window(),
        ))
        .child(single_window_control_btn(
            "perch-win-close",
            "perch-grp-close",
            WindowControlArea::Close,
            IconName::WinClose,
            labels.close,
            idle_fg,
            Color::WHITE,
            close_hover_bg,
            on_close,
        ))
}

#[allow(clippy::too_many_arguments)]
fn single_window_control_btn(
    id: &'static str,
    group_name: &'static str,
    area: WindowControlArea,
    icon: IconName,
    tooltip_label: &'static str,
    idle_fg: Color,
    hover_fg: Color,
    hover_bg: Color,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let active_bg = hover_bg.mix(Color::BLACK, 0.16);
    div()
        .id(id)
        .group(group_name)
        .w(ui_length(34.0))
        .h(ui_length(28.0))
        .rounded(ui_length(7.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .window_control_area(area)
        .tooltip(text_tooltip(tooltip_label))
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .on_click(on_click)
        .child(
            gpui::svg()
                .path(icon.path())
                .w(ui_length(12.0))
                .h(ui_length(12.0))
                .flex_none()
                .text_color(idle_fg.to_hsla())
                .group_hover(group_name, move |s| s.text_color(hover_fg.to_hsla())),
        )
}

const WINDOW_RESIZE_EDGE_THICKNESS: Pixels = px(5.0);
const WINDOW_RESIZE_CORNER_SIZE: Pixels = px(10.0);

pub fn window_corner_radii_from_state(
    decorations: Decorations,
    maximized: bool,
    fullscreen: bool,
    base_radius: f32,
) -> Corners<Pixels> {
    if maximized || fullscreen || base_radius <= 0.0 {
        return Corners::all(px(0.0));
    }
    let Decorations::Client { tiling } = decorations else {
        return Corners::all(px(0.0));
    };
    Corners {
        top_left: px(if tiling.top || tiling.left {
            0.0
        } else {
            base_radius
        }),
        top_right: px(if tiling.top || tiling.right {
            0.0
        } else {
            base_radius
        }),
        bottom_right: px(if tiling.bottom || tiling.right {
            0.0
        } else {
            base_radius
        }),
        bottom_left: px(if tiling.bottom || tiling.left {
            0.0
        } else {
            base_radius
        }),
    }
}

pub fn window_corner_radii(window: &Window, base_radius: f32) -> Corners<Pixels> {
    window_corner_radii_from_state(
        window.window_decorations(),
        window.is_maximized(),
        window.is_fullscreen(),
        base_radius,
    )
}

pub fn inner_window_corner_radii(window: &Window, base_radius: f32) -> Corners<Pixels> {
    window_corner_radii_from_state(
        window.window_decorations(),
        window.is_maximized(),
        window.is_fullscreen(),
        (base_radius - 1.0).max(0.0),
    )
}

pub fn apply_corners(el: Div, corners: Corners<Pixels>) -> Div {
    el.rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_br(corners.bottom_right)
        .rounded_bl(corners.bottom_left)
}

pub fn apply_stateful_corners(el: Stateful<Div>, corners: Corners<Pixels>) -> Stateful<Div> {
    el.rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_br(corners.bottom_right)
        .rounded_bl(corners.bottom_left)
}

pub fn active_window_resize_edges(
    decorations: Decorations,
    maximized: bool,
    fullscreen: bool,
) -> Vec<ResizeEdge> {
    if maximized || fullscreen {
        return Vec::new();
    }
    let Decorations::Client { tiling } = decorations else {
        return Vec::new();
    };
    let mut edges = Vec::with_capacity(8);
    if !tiling.top {
        edges.push(ResizeEdge::Top);
    }
    if !tiling.bottom {
        edges.push(ResizeEdge::Bottom);
    }
    if !tiling.left {
        edges.push(ResizeEdge::Left);
    }
    if !tiling.right {
        edges.push(ResizeEdge::Right);
    }
    if !tiling.top && !tiling.left {
        edges.push(ResizeEdge::TopLeft);
    }
    if !tiling.top && !tiling.right {
        edges.push(ResizeEdge::TopRight);
    }
    if !tiling.bottom && !tiling.left {
        edges.push(ResizeEdge::BottomLeft);
    }
    if !tiling.bottom && !tiling.right {
        edges.push(ResizeEdge::BottomRight);
    }
    edges
}

pub fn resize_edge_cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

pub fn window_resize_handles(window: &Window) -> Vec<AnyElement> {
    active_window_resize_edges(
        window.window_decorations(),
        window.is_maximized(),
        window.is_fullscreen(),
    )
    .into_iter()
    .map(|edge| {
        let base = div()
            .absolute()
            .occlude()
            .cursor(resize_edge_cursor(edge))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.start_window_resize(edge);
                cx.stop_propagation();
            });
        let positioned = match edge {
            ResizeEdge::Top => base
                .top_0()
                .left_0()
                .right_0()
                .h(WINDOW_RESIZE_EDGE_THICKNESS),
            ResizeEdge::Bottom => base
                .bottom_0()
                .left_0()
                .right_0()
                .h(WINDOW_RESIZE_EDGE_THICKNESS),
            ResizeEdge::Left => base
                .top_0()
                .bottom_0()
                .left_0()
                .w(WINDOW_RESIZE_EDGE_THICKNESS),
            ResizeEdge::Right => base
                .top_0()
                .bottom_0()
                .right_0()
                .w(WINDOW_RESIZE_EDGE_THICKNESS),
            ResizeEdge::TopLeft => base
                .top_0()
                .left_0()
                .w(WINDOW_RESIZE_CORNER_SIZE)
                .h(WINDOW_RESIZE_CORNER_SIZE),
            ResizeEdge::TopRight => base
                .top_0()
                .right_0()
                .w(WINDOW_RESIZE_CORNER_SIZE)
                .h(WINDOW_RESIZE_CORNER_SIZE),
            ResizeEdge::BottomLeft => base
                .bottom_0()
                .left_0()
                .w(WINDOW_RESIZE_CORNER_SIZE)
                .h(WINDOW_RESIZE_CORNER_SIZE),
            ResizeEdge::BottomRight => base
                .bottom_0()
                .right_0()
                .w(WINDOW_RESIZE_CORNER_SIZE)
                .h(WINDOW_RESIZE_CORNER_SIZE),
        };
        positioned.into_any_element()
    })
    .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Outline,
    Ghost,
    Danger,
    Success,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Normal,
    Small,
}

#[allow(clippy::too_many_arguments)]
pub fn button(
    id: impl Into<ElementId>,
    p: &ThemePalette,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    icon_start: Option<IconName>,
    icon_only: bool,
    disabled: bool,
    tooltip: Option<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    button_with_spinner(
        id, p, label, variant, size, icon_start, false, icon_only, disabled, tooltip, on_click,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn button_with_spinner(
    id: impl Into<ElementId>,
    p: &ThemePalette,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    icon_start: Option<IconName>,
    spin_start_icon: bool,
    icon_only: bool,
    disabled: bool,
    tooltip: Option<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let el_id: ElementId = id.into();
    let spin_id = (el_id.clone(), "perch-btn-spin");
    let (h, px_pad, font_size, icon_sz, radius) = match size {
        ButtonSize::Normal => (36.0, 14.0, 13.0, 14.5, p.radius),
        ButtonSize::Small => (30.0, 11.0, 12.0, 13.5, p.radius_sm + 1.0),
    };
    let (bg, hover_bg, press_bg, border, fg, weight) = match variant {
        ButtonVariant::Primary => (
            p.accent,
            p.accent_hover,
            p.accent_active,
            None,
            p.on_accent,
            FontWeight::SEMIBOLD,
        ),
        ButtonVariant::Outline => {
            let base_bg = p.surface;
            let hov = p.hover;
            let act = hov.mix(p.border_strong, 0.28);
            (
                base_bg,
                hov,
                act,
                Some(p.border_strong.mix(p.border, 0.45)),
                p.text,
                FontWeight::MEDIUM,
            )
        }
        ButtonVariant::Ghost => {
            let hov = p.theme_color(
                Color::hex_alpha(0x09090b, 0.055),
                Color::hex_alpha(0xffffff, 0.065),
            );
            let act = p.theme_color(
                Color::hex_alpha(0x09090b, 0.10),
                Color::hex_alpha(0xffffff, 0.11),
            );
            (
                Color::TRANSPARENT,
                hov,
                act,
                None,
                p.muted,
                FontWeight::MEDIUM,
            )
        }
        ButtonVariant::Danger => (
            p.danger,
            p.danger_hover,
            p.danger_active,
            None,
            p.on_danger,
            FontWeight::SEMIBOLD,
        ),
        ButtonVariant::Success => (
            p.success,
            p.success_bright,
            p.success.mix(Color::BLACK, 0.14),
            None,
            p.on_accent,
            FontWeight::SEMIBOLD,
        ),
    };

    let focus_ring = p.accent;
    let label_str: SharedString = label.into();
    let on_click = Rc::new(on_click);

    with_focus_visible(move |show_focus| {
        let on_click = Rc::clone(&on_click);
        div()
            .id(el_id)
            .tab_index(0)
            .flex_none()
            .when(icon_only, |d| d.w(ui_length(h)))
            .when(!icon_only, |d| d.px(ui_length(px_pad)))
            .h(ui_length(h))
            .gap(ui_length(6.5))
            .rounded(ui_length(radius))
            .bg(bg)
            .when_some(border, |d, bc| d.border_1().border_color(bc.to_hsla()))
            .when(show_focus && !disabled, |d| {
                d.focus(move |style| style.border_1().border_color(focus_ring.to_hsla()))
            })
            .flex()
            .items_center()
            .justify_center()
            .when(disabled, |d| d.opacity(0.45))
            .when(!disabled, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .active(move |s| s.bg(press_bg))
                    .on_click(move |ev, win, cx| on_click(ev, win, cx))
            })
            .when_some(tooltip, |d, tip| d.tooltip(text_tooltip(tip)))
            .when_some(icon_start, |d, ic| {
                if spin_start_icon {
                    d.child(spinning_icon(spin_id, true, ic.path(), icon_sz, fg))
                } else {
                    d.child(svg_icon(ic, icon_sz, fg))
                }
            })
            .when(!icon_only, |d| {
                d.child(
                    div()
                        .text_size(ui_length(font_size))
                        .font_weight(weight)
                        .text_color(fg.to_hsla())
                        .whitespace_nowrap()
                        .child(label_str),
                )
            })
            .into_any_element()
    })
}

pub fn icon_button(
    id: impl Into<ElementId>,
    p: &ThemePalette,
    icon: IconName,
    tooltip: Option<SharedString>,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    button(
        id,
        p,
        "",
        ButtonVariant::Ghost,
        ButtonSize::Small,
        Some(icon),
        true,
        disabled,
        tooltip,
        on_click,
    )
}

pub fn inline_link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    color: impl Into<Color>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let color = color.into();
    let label: SharedString = label.into();
    div()
        .id(id)
        .px(ui_length(5.0))
        .py(ui_length(2.0))
        .rounded(ui_length(6.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |s| s.bg(color.alpha(0.10)))
        .active(move |s| s.bg(color.alpha(0.18)))
        .on_click(on_click)
        .child(
            div()
                .text_size(ui_length(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color.to_hsla())
                .whitespace_nowrap()
                .child(label),
        )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavBadgeTone {
    Accent,
    Success,
    Amber,
}

/// Vertical sidebar navigation track with a gliding active capsule and glowing `3x18px` left accent bar.
pub fn sidebar_nav_track(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    selected_idx: usize,
    items: Vec<AnyElement>,
) -> SlidingSegmentedElement {
    let (pill_bg, pill_border, pill_bar, _) = p.nav_capsule_colors();
    sliding_segmented(
        id,
        selected_idx,
        SegmentedAxis::Vertical,
        Color::TRANSPARENT,
        Color::TRANSPARENT,
        0.0,
        pill_bg,
        pill_border,
        11.0,
        Some(pill_bar),
        true,
        0.0,
        4.0,
        items,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn sidebar_nav_item(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: IconName,
    active: bool,
    badge: Option<(String, NavBadgeTone)>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let el_id: ElementId = id.into();
    let anim_id = (el_id.clone(), "perch-sidebar-item-t");
    let (_, _, _, active_icon) = p.nav_capsule_colors();
    let idle_icon = p.muted;
    let idle_text = p.muted;
    let active_text = p.text;
    let accent = p.accent;
    let success = p.success;
    let success_bright = p.success_bright;
    let hover_bg = p.theme_color(
        Color::hex_alpha(0x09090b, 0.045),
        Color::hex_alpha(0xffffff, 0.048),
    );
    let press_bg = p.theme_color(
        Color::hex_alpha(0x09090b, 0.075),
        Color::hex_alpha(0xffffff, 0.08),
    );
    let label: SharedString = label.into();
    let on_click = Rc::new(on_click);

    animated_bool(
        anim_id,
        active,
        DURATION_FAST,
        ease_out_cubic,
        move |item_t| {
            let icon_color = palette_color(item_t, idle_icon, active_icon);
            let text_color = palette_color(item_t, idle_text, active_text);
            let on_click = Rc::clone(&on_click);
            let badge = badge.clone();
            let label = label.clone();
            let el_id = el_id.clone();

            with_focus_visible(move |show_focus| {
                let on_click = Rc::clone(&on_click);
                div()
                    .id(el_id)
                    .tab_index(0)
                    .w_full()
                    .h(ui_length(39.0))
                    .pr(ui_length(10.5))
                    .rounded(ui_length(11.0))
                    .border_1()
                    .border_color(Color::TRANSPARENT.to_hsla())
                    .when(show_focus, |el| {
                        el.focus(move |s| s.border_color(accent.to_hsla()))
                    })
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(hover_bg) })
                    .active(move |s| s.bg(press_bg))
                    .on_click(move |ev, win, cx| on_click(ev, win, cx))
                    .child(
                        div()
                            .pl(ui_length(4.5))
                            .flex()
                            .items_center()
                            .gap(ui_length(8.5))
                            .min_w_0()
                            .child(div().w(ui_length(3.0)).h(ui_length(18.0)).flex_none())
                            .child(
                                div()
                                    .relative()
                                    .left(ui_length(item_t * 1.5))
                                    .flex()
                                    .items_center()
                                    .gap(ui_length(9.5))
                                    .min_w_0()
                                    .child(svg_icon(icon, 15.5, icon_color))
                                    .child(
                                        div()
                                            .text_size(ui_length(13.0))
                                            .font_weight(if active {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::MEDIUM
                                            })
                                            .text_color(text_color.to_hsla())
                                            .truncate()
                                            .child(label),
                                    ),
                            ),
                    )
                    .when_some(badge, |row, (text, tone)| {
                        let (b_bg, b_fg) = match tone {
                            NavBadgeTone::Amber => (Color::hex(0xd99b3e), Color::hex(0x1a1308)),
                            NavBadgeTone::Success => (success.alpha(0.18), success_bright),
                            NavBadgeTone::Accent => (accent.alpha(0.16), accent),
                        };
                        row.child(
                            div()
                                .min_w(ui_length(20.0))
                                .h(ui_length(19.0))
                                .px(ui_length(6.0))
                                .rounded(ui_length(6.0))
                                .bg(b_bg)
                                .flex()
                                .items_center()
                                .justify_center()
                                .font_family("monospace")
                                .text_size(ui_length(11.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(b_fg.to_hsla())
                                .child(text),
                        )
                    })
                    .into_any_element()
            })
            .into_any_element()
        },
    )
    .into_any_element()
}

/// Horizontal gliding segmented pill group (`full_width = true` for equal columns, `false` for compact inline bars).
pub fn segmented_pill_group(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    active_idx: usize,
    full_width: bool,
    items: Vec<AnyElement>,
) -> SlidingSegmentedElement {
    let (track_bg, track_border, active_bg, active_border) = p.segmented_pill_colors();
    sliding_segmented(
        id,
        active_idx,
        SegmentedAxis::Horizontal,
        track_bg,
        track_border,
        10.0,
        active_bg,
        active_border,
        7.0,
        None,
        full_width,
        3.5,
        3.5,
        items,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn segmented_pill_item(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Option<IconName>,
    active: bool,
    badge: Option<usize>,
    equal_flex: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    segmented_pill_item_sized(
        p, id, label, icon, active, badge, equal_flex, 11.0, 5.5, 12.5, on_click,
    )
}

/// Horizontal segmented pill item with explicit horizontal/vertical padding and font size
/// (e.g. for compact 5-column narrow-window sub-navigation bars).
#[allow(clippy::too_many_arguments)]
pub fn segmented_pill_item_sized(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Option<IconName>,
    active: bool,
    badge: Option<usize>,
    equal_flex: bool,
    px_pad: f32,
    py_pad: f32,
    font_size: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let el_id: ElementId = id.into();
    let anim_id = (el_id.clone(), "perch-pill-item-t");
    let hover_bg = p.theme_color(
        Color::hex_alpha(0x09090b, 0.04),
        Color::hex_alpha(0xffffff, 0.045),
    );
    let press_bg = p.theme_color(
        Color::hex_alpha(0x09090b, 0.075),
        Color::hex_alpha(0xffffff, 0.085),
    );
    let muted_fg = p.muted;
    let active_fg = p.text;
    let warn_c = p.warning;
    let label: SharedString = label.into();
    let on_click = Rc::new(on_click);

    div()
        .when(equal_flex, |d| d.flex_1().min_w_0())
        .child(animated_bool(
            anim_id,
            active,
            DURATION_FAST,
            ease_out_cubic,
            move |item_t| {
                let text_color = palette_color(item_t, muted_fg, active_fg);
                let on_click = Rc::clone(&on_click);
                let label = label.clone();
                let el_id = el_id.clone();

                div()
                    .id(el_id)
                    .w_full()
                    .px(ui_length(px_pad))
                    .py(ui_length(py_pad))
                    .gap(ui_length(6.0))
                    .rounded(ui_length(7.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| if active { s } else { s.bg(hover_bg) })
                    .active(move |s| s.bg(press_bg))
                    .on_click(move |ev, win, cx| on_click(ev, win, cx))
                    .when_some(icon, |row, ic| row.child(svg_icon(ic, 13.5, text_color)))
                    .child(
                        div()
                            .text_size(ui_length(font_size))
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(text_color.to_hsla())
                            .whitespace_nowrap()
                            .child(label),
                    )
                    .when_some(badge, |row, count| {
                        row.child(
                            div()
                                .px(ui_length(5.5))
                                .py(ui_length(1.0))
                                .rounded(ui_length(6.0))
                                .bg(warn_c)
                                .font_family("monospace")
                                .text_size(ui_length(10.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(Color::hex(0x1a1308).to_hsla())
                                .child(format!("{count}")),
                        )
                    })
                    .into_any_element()
            },
        ))
        .into_any_element()
}

/// Standalone tactile `240ms` spring toggle switch (`40x22px`) with keyboard `Tab` focus-ring support.
pub fn toggle_switch(
    id: impl Into<ElementId>,
    p: &ThemePalette,
    is_on: bool,
    disabled: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> TransitionElement {
    let el_id: ElementId = id.into();
    let anim_id = (el_id.clone(), "perch-switch-spring");
    let off_track = p.border_strong;
    let accent = p.accent;
    let on_accent = p.on_accent;
    let on_toggle = Rc::new(on_toggle);

    animated_spring(anim_id, is_on, move |on_t| {
        let blend_t = on_t.clamp(0.0, 1.0);
        let track = palette_color(blend_t, off_track, accent);
        let thumb = palette_color(blend_t, Color::WHITE, on_accent);
        let thumb_x = (3.0 + on_t * 18.0).clamp(1.8, 22.2);
        let on_toggle = Rc::clone(&on_toggle);
        let switch_id = el_id.clone();

        with_focus_visible(move |show_focus| {
            let on_toggle = Rc::clone(&on_toggle);
            div()
                .id(switch_id)
                .tab_index(0)
                .when(show_focus && !disabled, |el| {
                    el.focus(move |style| style.border_1().border_color(accent.to_hsla()))
                })
                .flex_none()
                .relative()
                .w(ui_length(40.0))
                .h(ui_length(22.0))
                .rounded(ui_length(11.0))
                .bg(track)
                .when(disabled, |d| d.opacity(0.45))
                .when(!disabled, |d| {
                    d.cursor_pointer()
                        .on_click(move |ev, win, cx| on_toggle(ev, win, cx))
                })
                .child(
                    div()
                        .absolute()
                        .top(ui_length(3.0))
                        .left(ui_length(thumb_x))
                        .w(ui_length(16.0))
                        .h(ui_length(16.0))
                        .rounded(ui_length(8.0))
                        .bg(thumb),
                )
                .into_any_element()
        })
        .into_any_element()
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleBadgeTone {
    Accent,
    Success,
    Amber,
}

/// Structured option toggle card with spring-animated pill switch, optional badge,
/// description text, and smooth natural-height expandable drawer body when switched ON.
#[allow(clippy::too_many_arguments)]
pub fn toggle_option_card(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    is_on: bool,
    title: impl Into<SharedString>,
    badge: Option<(SharedString, ToggleBadgeTone)>,
    description: impl Into<SharedString>,
    expanded_body: Option<AnyElement>,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let el_id: ElementId = id.into();
    let spring_id = (el_id.clone(), "perch-toggle-card-spring");
    let drawer_id = (el_id.clone(), "perch-toggle-card-drawer");
    let idle_bg = p.panel.mix(p.surface, 0.5);
    let active_bg = p.surface.mix(p.accent, 0.08);
    let idle_border = p.border;
    let active_border = p.border.mix(p.accent, 0.42);
    let card_bg = if is_on { active_bg } else { idle_bg };
    let card_border = if is_on { active_border } else { idle_border };
    let hover_bg = p.theme_color(
        Color::hex_alpha(0x09090b, 0.028),
        Color::hex_alpha(0xffffff, 0.03),
    );
    let press_bg = p.theme_color(
        Color::hex_alpha(0x09090b, 0.055),
        Color::hex_alpha(0xffffff, 0.055),
    );
    let off_track = p.border_strong;
    let accent = p.accent;
    let on_accent = p.on_accent;
    let success = p.success;
    let success_bright = p.success_bright;
    let warning = p.warning;
    let fg = p.text;
    let muted_fg = p.muted;
    let title: SharedString = title.into();
    let description: SharedString = description.into();
    let on_toggle = Rc::new(on_toggle);
    let has_expanded = expanded_body.is_some();

    div()
        .w_full()
        .rounded(ui_length(12.0))
        .bg(card_bg)
        .border_1()
        .border_color(card_border.to_hsla())
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(animated_spring(spring_id, is_on, move |on_t| {
            let blend_t = on_t.clamp(0.0, 1.0);
            let switch_track = palette_color(blend_t, off_track, accent);
            let switch_thumb = palette_color(blend_t, Color::WHITE, on_accent);
            let thumb_x = (3.0 + on_t * 18.0).clamp(1.8, 22.2);
            let on_toggle = Rc::clone(&on_toggle);
            let header_round_bottom = !has_expanded || (!is_on && blend_t <= 0.01);
            let badge = badge.clone();
            let title = title.clone();
            let description = description.clone();
            let header_id = el_id.clone();

            div()
                .id(header_id)
                .w_full()
                .px(ui_length(15.0))
                .py(ui_length(13.0))
                .gap(ui_length(14.0))
                .rounded_t(ui_length(11.0))
                .when(header_round_bottom, |d| d.rounded_b(ui_length(11.0)))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .active(move |s| s.bg(press_bg))
                .on_click(move |ev, win, cx| on_toggle(ev, win, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(ui_length(4.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(ui_length(8.0))
                                .flex_wrap()
                                .child(
                                    div()
                                        .text_size(ui_length(13.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg.to_hsla())
                                        .child(title),
                                )
                                .when_some(badge, |row, (badge_text, tone)| {
                                    let (b_bg, b_fg) = match tone {
                                        ToggleBadgeTone::Accent => (accent.alpha(0.16), accent),
                                        ToggleBadgeTone::Success => {
                                            (success.alpha(0.18), success_bright)
                                        }
                                        ToggleBadgeTone::Amber => (warning.alpha(0.18), warning),
                                    };
                                    row.child(
                                        div()
                                            .px(ui_length(7.0))
                                            .py(ui_length(2.0))
                                            .rounded(ui_length(5.0))
                                            .bg(b_bg)
                                            .text_size(ui_length(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(b_fg.to_hsla())
                                            .child(badge_text),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(ui_length(12.0))
                                .line_height(ui_length(18.0))
                                .text_color(muted_fg.to_hsla())
                                .child(description),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .relative()
                        .w(ui_length(40.0))
                        .h(ui_length(22.0))
                        .rounded(ui_length(11.0))
                        .bg(switch_track)
                        .child(
                            div()
                                .absolute()
                                .top(ui_length(3.0))
                                .left(ui_length(thumb_x))
                                .w(ui_length(16.0))
                                .h(ui_length(16.0))
                                .rounded(ui_length(8.0))
                                .bg(switch_thumb),
                        ),
                )
                .into_any_element()
        }))
        .when_some(expanded_body, |card, body| {
            card.child(animated_collapse(
                drawer_id,
                is_on,
                DURATION_ACCORDION,
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(
                        div().w_full().px(ui_length(15.0)).child(
                            div()
                                .w_full()
                                .h(px(1.0))
                                .bg(card_border.alpha(0.65)),
                        ),
                    )
                    .child(
                        div()
                            .w_full()
                            .px(ui_length(15.0))
                            .pt(ui_length(11.0))
                            .pb(ui_length(13.0))
                            .gap(ui_length(6.0))
                            .flex()
                            .flex_col()
                            .child(body),
                    ),
            ))
        })
}

/// Spring-animated radio selection card with title and subtitle.
pub fn radio_option_card(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let el_id: ElementId = id.into();
    let spring_id = (el_id.clone(), "perch-radio-card-spring");
    let dt = p.dark_t();
    let idle_bg = p.surface;
    let sel_bg = p.surface.mix(p.accent, 0.11);
    let idle_hover = p.hover;
    let sel_hover = sel_bg.mix(p.accent, 0.05);
    let idle_border = p.border;
    let sel_border = p.border.mix(p.accent, 0.55);
    let sel_title = p.accent.mix(p.text, 0.25);
    let idle_ring = p.subtle_text;
    let sel_ring = p.accent;
    let fg = p.text;
    let muted_fg = p.muted;
    let title: SharedString = title.into();
    let subtitle: SharedString = subtitle.into();
    let on_click = Rc::new(on_click);

    animated_spring(spring_id, selected, move |sel_t| {
        let blend_t = sel_t.clamp(0.0, 1.0);
        let bg = palette_color(blend_t, idle_bg, sel_bg);
        let hover_bg = palette_color(blend_t, idle_hover, sel_hover);
        let press_bg = hover_bg.mix(Color::BLACK, lerp(0.06, 0.14, dt));
        let border_c = palette_color(blend_t, idle_border, sel_border);
        let title_c = palette_color(blend_t, fg, sel_title);
        let ring_c = palette_color(blend_t, idle_ring, sel_ring);
        let dot_d = (8.0 * sel_t).clamp(0.0, 9.6);
        let on_click = Rc::clone(&on_click);
        let title = title.clone();
        let subtitle = subtitle.clone();
        let card_id = el_id.clone();

        div()
            .id(card_id)
                .w_full()
                .px(ui_length(16.0))
                .py(ui_length(14.0))
                .gap(ui_length(13.0))
                .rounded(ui_length(15.0))
                .bg(bg)
                .border(px(lerp(1.0, 1.5, blend_t)))
                .border_color(border_c.to_hsla())
                .flex()
                .items_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .active(move |s| s.bg(press_bg))
                .on_click(move |ev, win, cx| on_click(ev, win, cx))
                .child(
                    div()
                        .flex_none()
                        .w(ui_length(18.0))
                        .h(ui_length(18.0))
                        .rounded_full()
                        .border(px(lerp(1.5, 1.8, blend_t)))
                        .border_color(ring_c.to_hsla())
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(sel_t > 0.02, |ring| {
                            ring.child(
                                div()
                                    .w(ui_length(dot_d))
                                    .h(ui_length(dot_d))
                                    .rounded_full()
                                    .bg(ring_c.alpha(blend_t)),
                            )
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(ui_length(3.0))
                        .child(
                            div()
                                .text_size(ui_length(13.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(title_c.to_hsla())
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(ui_length(12.0))
                                .text_color(muted_fg.to_hsla())
                                .child(subtitle),
                        ),
                )
                .into_any_element()
        },
    )
}

pub fn toggle_chip(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (chip_bg, chip_border, chip_fg) = if enabled {
        (
            p.surface.mix(p.accent, 0.16),
            p.border.mix(p.accent, 0.45),
            p.accent,
        )
    } else {
        (p.panel, p.border, p.muted)
    };
    let hover_bg = chip_bg.mix(p.text, 0.06);
    let press_bg = chip_bg.mix(p.text, 0.12);
    let label: SharedString = label.into();

    div()
        .id(id)
        .px(ui_length(8.0))
        .py(ui_length(3.0))
        .gap(ui_length(4.0))
        .rounded(ui_length(7.0))
        .bg(chip_bg)
        .border_1()
        .border_color(chip_border.to_hsla())
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(press_bg))
        .on_click(on_click)
        .when(enabled, |d| d.child(svg_icon(IconName::Check, 11.0, chip_fg)))
        .child(
            div()
                .text_size(ui_length(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(chip_fg.to_hsla())
                .whitespace_nowrap()
                .child(label),
        )
}

pub fn status_dot(
    color: impl Into<Color>,
    pulse: Option<f32>,
    breathing_halo: bool,
) -> AnyElement {
    let color = color.into();
    if breathing_halo {
        let halo_alpha = pulse.map(|b| lerp(0.11, 0.28, b)).unwrap_or(0.18);
        let halo_d = pulse.map(|b| lerp(9.6, 13.6, b)).unwrap_or(11.6);
        let core_alpha = pulse.map(|b| lerp(0.84, 1.0, b)).unwrap_or(1.0);
        div()
            .flex_none()
            .relative()
            .w(ui_length(14.0))
            .h(ui_length(14.0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .absolute()
                    .w(ui_length(halo_d))
                    .h(ui_length(halo_d))
                    .rounded_full()
                    .bg(color.alpha(halo_alpha)),
            )
            .child(
                div()
                    .w(ui_length(7.4))
                    .h(ui_length(7.4))
                    .rounded_full()
                    .bg(color.alpha(core_alpha)),
            )
            .into_any_element()
    } else {
        div()
            .flex_none()
            .w(ui_length(8.0))
            .h(ui_length(8.0))
            .rounded_full()
            .bg(color)
            .into_any_element()
    }
}

pub fn progress_bar(
    track_bg: impl Into<Color>,
    bar_fg: impl Into<Color>,
    ratio: f32,
) -> impl IntoElement {
    let track_bg = track_bg.into();
    let bar_fg = bar_fg.into();
    let ratio = ratio.clamp(0.0, 1.0);
    canvas(
        move |bounds, _window, _cx| bounds,
        move |bounds, _, window, _cx| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            let r = px(h * 0.5);
            window.paint_quad(gpui::fill(bounds, track_bg.to_hsla()).corner_radii(Corners::all(r)));
            let fill_w = (w * ratio).max(if ratio > 0.0 { h } else { 0.0 }).min(w);
            if fill_w > 0.0 {
                let fill_bounds = gpui::Bounds::new(bounds.origin, size(px(fill_w), px(h)));
                window.paint_quad(
                    gpui::fill(fill_bounds, bar_fg.to_hsla()).corner_radii(Corners::all(r)),
                );
            }
        },
    )
    .w_full()
    .h(ui_length(7.0))
}

pub fn animated_progress_bar(
    id: impl Into<ElementId>,
    track_bg: impl Into<Color>,
    bar_fg: impl Into<Color>,
    ratio: f32,
) -> impl IntoElement {
    let track_bg = track_bg.into();
    let bar_fg = bar_fg.into();
    let target = ratio.clamp(0.0, 1.0);
    animated_transition(
        id,
        target,
        DURATION_ACCORDION,
        ease_out_cubic,
        move |anim_r| progress_bar(track_bg, bar_fg, anim_r).into_any_element(),
    )
}

pub fn key_hint(
    p: &ThemePalette,
    keys: impl Into<SharedString>,
    label: impl Into<SharedString>,
) -> Div {
    let border_subtle = p.border_subtle;
    let panel = p.panel;
    let muted = p.muted;
    let subtle_text = p.subtle_text;
    let keys: SharedString = keys.into();
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .gap(ui_length(5.0))
        .child(
            div()
                .px(ui_length(5.5))
                .py(ui_length(1.5))
                .rounded(ui_length(5.0))
                .border_1()
                .border_color(border_subtle.to_hsla())
                .bg(panel)
                .font_family("monospace")
                .text_size(ui_length(10.5))
                .text_color(muted.to_hsla())
                .whitespace_nowrap()
                .child(keys),
        )
        .when(!label.is_empty(), |row| {
            row.child(
                div()
                    .text_size(ui_length(11.5))
                    .text_color(subtle_text.to_hsla())
                    .whitespace_nowrap()
                    .child(label),
            )
        })
}

pub fn separator_v(p: &ThemePalette) -> impl IntoElement {
    div()
        .w(px(1.0))
        .h(ui_length(16.0))
        .flex_none()
        .bg(p.border_subtle)
}

pub fn section_card_header(
    p: &ThemePalette,
    icon: IconName,
    title: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(ui_length(8.0))
        .child(svg_icon(icon, 15.0, p.accent))
        .child(
            div()
                .text_size(ui_length(13.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text.to_hsla())
                .child(title.into()),
        )
}

pub fn empty_state(
    p: &ThemePalette,
    icon: IconName,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
) -> Div {
    div()
        .w_full()
        .py(ui_length(36.0))
        .px(ui_length(20.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(ui_length(8.0))
        .child(
            div()
                .w(ui_length(40.0))
                .h(ui_length(40.0))
                .rounded(ui_length(12.0))
                .bg(p.panel)
                .border_1()
                .border_color(p.border_subtle.to_hsla())
                .flex()
                .items_center()
                .justify_center()
                .child(svg_icon(icon, 18.0, p.muted)),
        )
        .child(
            div()
                .text_size(ui_length(13.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text.to_hsla())
                .child(title.into()),
        )
        .child(
            div()
                .text_size(ui_length(12.0))
                .text_color(p.muted.to_hsla())
                .child(subtitle.into()),
        )
}

/// Centered modal overlay (`512px` base width) clipped cleanly inside the rounded main window frame.
#[allow(clippy::too_many_arguments)]
pub fn modal_overlay(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    body: impl IntoElement,
    progress: f32,
    interactive: bool,
    scrim_corners: Corners<Pixels>,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let el_id: ElementId = id.into();
    let scrim_id = (el_id.clone(), "perch-scrim");
    let close_x_id = (el_id.clone(), "perch-close-x");
    let title: SharedString = title.into();
    let prog = progress.clamp(0.0, 1.0);
    let on_close = Rc::new(on_close);
    let on_close_backdrop = Rc::clone(&on_close);
    let on_close_btn = Rc::clone(&on_close);
    let close_hover = p.theme_color(
        Color::hex_alpha(0x09090b, 0.06),
        Color::hex_alpha(0xffffff, 0.08),
    );
    let scrim_c = p.scrim.alpha(p.scrim.a * prog);

    apply_stateful_corners(div().id(scrim_id), scrim_corners)
        .absolute()
        .inset_0()
        .p(ui_length(20.0))
        .bg(scrim_c)
        .when(interactive, |d| {
            d.occlude()
                .on_click(move |ev, win, cx| on_close_backdrop(ev, win, cx))
        })
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .id(el_id)
                .relative()
                .top(ui_length((1.0 - prog) * 8.0))
                .opacity(prog)
                .w(ui_length(512.0))
                .max_w_full()
                .px(ui_length(22.0))
                .py(ui_length(18.0))
                .gap(ui_length(14.0))
                .rounded(ui_length(p.radius_lg))
                .bg(p.surface)
                .border_1()
                .border_color(p.border_strong.to_hsla())
                .shadow_xl()
                .flex()
                .flex_col()
                .when(interactive, |d| {
                    d.on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| {
                        cx.stop_propagation();
                    })
                })
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(ui_length(12.0))
                        .child(
                            div()
                                .text_size(ui_length(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.text.to_hsla())
                                .truncate()
                                .child(title),
                        )
                        .child(
                            div()
                                .id(close_x_id)
                                .w(ui_length(28.0))
                                .h(ui_length(28.0))
                                .rounded(ui_length(7.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(close_hover))
                                .on_click(move |ev, win, cx| on_close_btn(ev, win, cx))
                                .child(svg_icon(IconName::X, 14.5, p.muted)),
                        ),
                )
                .child(body),
        )
}

/// Centered danger/confirmation alert dialog (`440px` base width).
#[allow(clippy::too_many_arguments)]
pub fn alert_dialog_overlay(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    cancel_label: impl Into<SharedString>,
    confirm_label: impl Into<SharedString>,
    danger: bool,
    progress: f32,
    interactive: bool,
    scrim_corners: Corners<Pixels>,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_confirm: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let el_id: ElementId = id.into();
    let scrim_id = (el_id.clone(), "perch-alert-scrim");
    let cancel_id = (el_id.clone(), "cancel");
    let confirm_id = (el_id.clone(), "confirm");
    let title: SharedString = title.into();
    let description: SharedString = description.into();
    let prog = progress.clamp(0.0, 1.0);
    let on_cancel = Rc::new(on_cancel);
    let on_cancel_backdrop = Rc::clone(&on_cancel);
    let on_cancel_btn = Rc::clone(&on_cancel);
    let scrim_c = p.scrim.alpha(p.scrim.a * prog);

    apply_stateful_corners(div().id(scrim_id), scrim_corners)
        .absolute()
        .inset_0()
        .p(ui_length(20.0))
        .bg(scrim_c)
        .when(interactive, |d| {
            d.occlude()
                .on_click(move |ev, win, cx| on_cancel_backdrop(ev, win, cx))
        })
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .id(el_id)
                .relative()
                .top(ui_length((1.0 - prog) * 8.0))
                .opacity(prog)
                .w(ui_length(440.0))
                .max_w_full()
                .p(ui_length(22.0))
                .gap(ui_length(14.0))
                .rounded(ui_length(p.radius_lg))
                .bg(p.surface)
                .border_1()
                .border_color(p.border_strong.to_hsla())
                .shadow_xl()
                .flex()
                .flex_col()
                .when(interactive, |d| {
                    d.on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| {
                        cx.stop_propagation();
                    })
                })
                .child(
                    div()
                        .text_size(ui_length(16.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.text.to_hsla())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(ui_length(13.0))
                        .line_height(ui_length(19.0))
                        .text_color(p.muted.to_hsla())
                        .child(description),
                )
                .child(
                    div()
                        .w_full()
                        .pt(ui_length(4.0))
                        .flex()
                        .justify_end()
                        .gap(ui_length(8.0))
                        .child(button(
                            cancel_id,
                            p,
                            cancel_label,
                            ButtonVariant::Outline,
                            ButtonSize::Normal,
                            None,
                            false,
                            false,
                            None,
                            move |ev, win, cx| on_cancel_btn(ev, win, cx),
                        ))
                        .child(button(
                            confirm_id,
                            p,
                            confirm_label,
                            if danger {
                                ButtonVariant::Danger
                            } else {
                                ButtonVariant::Primary
                            },
                            ButtonSize::Normal,
                            None,
                            false,
                            false,
                            None,
                            on_confirm,
                        )),
                ),
        )
}

/// Top floating toast notification anchored at `top: 52px`.
pub fn toast_overlay(p: &ThemePalette, message: &str, alpha: f32) -> impl IntoElement {
    let alpha = alpha.clamp(0.0, 1.0);
    let light_toast_bg = Color::hex(0x1f282e).mix(p.accent, 0.10);
    let light_toast_border = Color::hex(0x324049).mix(p.accent, 0.18);
    let toast_bg = p.theme_color(light_toast_bg, p.elevated);
    let toast_border = p.theme_color(light_toast_border, p.border_strong);
    let toast_fg = Color::hex(0xf2f7f8);
    let dot_c = p.success_bright;

    div()
        .absolute()
        .top(ui_length(52.0 - (1.0 - alpha) * 8.0))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .opacity(alpha)
        .child(
            div()
                .max_w(ui_length(520.0))
                .px(ui_length(14.0))
                .py(ui_length(9.0))
                .gap(ui_length(9.0))
                .rounded(ui_length(10.0))
                .bg(toast_bg)
                .border_1()
                .border_color(toast_border.to_hsla())
                .shadow_lg()
                .flex()
                .items_center()
                .child(
                    div()
                        .w(ui_length(7.0))
                        .h(ui_length(7.0))
                        .flex_none()
                        .rounded_full()
                        .bg(dot_c),
                )
                .child(
                    div()
                        .text_size(ui_length(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(toast_fg.to_hsla())
                        .child(message.to_string()),
                ),
        )
}

/// Standalone `34x34px` Settings gear trigger button (`9px` radius) designed for the bottom-left
/// sidebar utility footer or header bar to launch an independent Settings `modal_overlay`.
pub fn settings_trigger_button(
    id: impl Into<ElementId>,
    p: &ThemePalette,
    tooltip_label: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let el_id: ElementId = id.into();
    let accent = p.accent;
    let idle_bg = p.surface;
    let hover_bg = p.elevated;
    let press_bg = p.hover;
    let idle_border = p.border_subtle;
    let hover_border = p.border_strong;
    let icon_fg = p.muted;
    let on_click = Rc::new(on_click);

    with_focus_visible(move |show_focus| {
        let on_click = Rc::clone(&on_click);
        div()
            .id(el_id.clone())
            .tab_index(0)
            .w(ui_length(34.0))
            .h(ui_length(34.0))
            .flex_none()
            .rounded(ui_length(9.0))
            .border_1()
            .border_color(idle_border.to_hsla())
            .bg(idle_bg)
            .when(show_focus, |el| {
                el.focus(move |s| s.border_color(accent.to_hsla()))
            })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .tooltip(text_tooltip(tooltip_label))
            .hover(move |s| s.bg(hover_bg).border_color(hover_border.to_hsla()))
            .active(move |s| s.bg(press_bg))
            .on_click(move |ev, win, cx| on_click(ev, win, cx))
            .child(svg_icon(IconName::Settings, 15.5, icon_fg))
            .into_any_element()
    })
}

/// Shared click callback type for optional interactive sub-elements.
pub type ClickCallback = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Ergonomic left-sidebar bottom utility strip combining a quiet live-status indicator pill on the
/// left with a standalone Settings gear trigger button on the right.
#[allow(clippy::too_many_arguments)]
pub fn sidebar_footer_bar(
    p: &ThemePalette,
    status_id: impl Into<ElementId>,
    dot_color: impl Into<Color>,
    status_label: impl Into<SharedString>,
    status_tooltip: Option<&'static str>,
    on_status_click: Option<ClickCallback>,
    settings_id: impl Into<ElementId>,
    settings_tooltip: &'static str,
    on_open_settings: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let status_id: ElementId = status_id.into();
    let dot_c: Color = dot_color.into();
    let label: SharedString = status_label.into();
    let hover_bg = p.hover;
    let border_sub = p.border_subtle;
    let muted_fg = p.muted;
    let active_fg = p.text;

    let mut status_pill = div()
        .id(status_id)
        .flex_1()
        .min_w_0()
        .h(ui_length(34.0))
        .px(ui_length(10.0))
        .rounded(ui_length(9.0))
        .border_1()
        .border_color(Color::TRANSPARENT.to_hsla())
        .flex()
        .items_center()
        .gap(ui_length(8.0))
        .child(
            div()
                .w(ui_length(7.0))
                .h(ui_length(7.0))
                .flex_none()
                .rounded_full()
                .bg(dot_c),
        )
        .child(
            div()
                .text_size(ui_length(12.0))
                .text_color(muted_fg.to_hsla())
                .truncate()
                .child(label),
        );

    if let Some(tip) = status_tooltip {
        status_pill = status_pill.tooltip(text_tooltip(tip));
    }
    if let Some(cb) = on_status_click {
        status_pill = status_pill
            .cursor_pointer()
            .hover(move |s| {
                s.bg(hover_bg)
                    .border_color(border_sub.to_hsla())
                    .text_color(active_fg.to_hsla())
            })
            .on_click(move |ev, win, cx| cb(ev, win, cx));
    }

    div()
        .w_full()
        .pt(ui_length(10.0))
        .border_t_1()
        .border_color(p.border_subtle.to_hsla())
        .flex()
        .items_center()
        .justify_between()
        .gap(ui_length(6.0))
        .child(status_pill)
        .child(settings_trigger_button(
            settings_id,
            p,
            settings_tooltip,
            on_open_settings,
        ))
}

/// Fitts's-law whole-card clickable toggle tile (`min-h: 54px`, `11px` radius) with an integrated
/// `240ms` spring switch visual. Designed for high-cohesion 2x2 enable/disable matrices without
/// requiring precision aiming at the switch thumb.
#[allow(clippy::too_many_arguments)]
pub fn ergonomic_switch_tile(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    is_on: bool,
    disabled: bool,
    title: impl Into<SharedString>,
    state_subtitle: impl Into<SharedString>,
    hover_tooltip: Option<SharedString>,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let el_id: ElementId = id.into();
    let spring_id = (el_id.clone(), "perch-ergo-tile-spring");
    let idle_bg = p.surface;
    let active_bg = p.surface.mix(p.accent, 0.12);
    let hover_bg = p.elevated;
    let idle_border = p.border;
    let hover_border = p.border_strong;
    let active_border = p.border.mix(p.accent, 0.48);
    let off_track = p.border_strong;
    let accent = p.accent;
    let on_accent = p.on_accent;
    let title_fg = p.text;
    let idle_sub_fg = p.subtle_text;
    let title: SharedString = title.into();
    let state_subtitle: SharedString = state_subtitle.into();
    let on_toggle = Rc::new(on_toggle);

    animated_spring(spring_id, is_on, move |on_t| {
        let blend_t = on_t.clamp(0.0, 1.0);
        let card_bg = palette_color(blend_t, idle_bg, active_bg);
        let card_border = palette_color(blend_t, idle_border, active_border);
        let sub_fg = palette_color(blend_t, idle_sub_fg, accent);
        let switch_track = palette_color(blend_t, off_track, accent);
        let switch_thumb = palette_color(blend_t, Color::WHITE, on_accent);
        let thumb_x = (3.0 + on_t * 18.0).clamp(1.8, 22.2);
        let on_toggle = Rc::clone(&on_toggle);
        let tile_id = el_id.clone();
        let title = title.clone();
        let state_subtitle = state_subtitle.clone();
        let tip = hover_tooltip.clone();

        with_focus_visible(move |show_focus| {
            let on_toggle = Rc::clone(&on_toggle);
            let mut tile = div()
                .id(tile_id)
                .tab_index(0)
                .w_full()
                .min_h(ui_length(54.0))
                .px(ui_length(14.0))
                .py(ui_length(10.0))
                .gap(ui_length(10.0))
                .rounded(ui_length(11.0))
                .border_1()
                .border_color(card_border.to_hsla())
                .bg(card_bg)
                .when(show_focus && !disabled, |el| {
                    el.focus(move |s| s.border_color(accent.to_hsla()))
                })
                .when(disabled, |d| d.opacity(0.45))
                .when(!disabled, |d| {
                    d.cursor_pointer()
                        .hover(move |s| {
                            if is_on {
                                s.border_color(accent.alpha(0.65).to_hsla())
                            } else {
                                s.bg(hover_bg).border_color(hover_border.to_hsla())
                            }
                        })
                        .on_click(move |ev, win, cx| on_toggle(ev, win, cx))
                })
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(ui_length(2.0))
                        .child(
                            div()
                                .text_size(ui_length(13.2))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(title_fg.to_hsla())
                                .truncate()
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(ui_length(11.2))
                                .text_color(sub_fg.to_hsla())
                                .truncate()
                                .child(state_subtitle),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .relative()
                        .w(ui_length(40.0))
                        .h(ui_length(22.0))
                        .rounded(ui_length(11.0))
                        .bg(switch_track)
                        .child(
                            div()
                                .absolute()
                                .top(ui_length(3.0))
                                .left(ui_length(thumb_x))
                                .w(ui_length(16.0))
                                .h(ui_length(16.0))
                                .rounded(ui_length(8.0))
                                .bg(switch_thumb),
                        ),
                );
            if let Some(tip_text) = tip {
                tile = tile.tooltip(text_tooltip(tip_text));
            }
            tile.into_any_element()
        })
        .into_any_element()
    })
}

/// Styles a `22px` bold monospace KPI numeral with a locked `22px` line-height so its visual
/// digit bottom sits at a deterministic offset for optical bottom alignment inside [`inline_kpi_item`].
pub fn inline_kpi_numeral(value: impl Into<SharedString>, color: Color) -> Div {
    div()
        .font_family("monospace")
        .text_size(ui_length(22.0))
        .line_height(ui_length(22.0))
        .font_weight(FontWeight::BOLD)
        .text_color(color.to_hsla())
        .child(value.into())
}

/// Optical-bottom-aligned KPI cell pairing a `22px` numeral element (such as [`inline_kpi_numeral`]
/// or an animated numeral transition) with a `12.2px` label.
///
/// Note: GPUI `0.3.0` does not pass font `first_baselines` to Taffy, so `.items_baseline()`
/// falls back to raw box-bottom alignment. Locking `line_height(22px)` on the numeral and
/// `line_height(14px) + pb(2.5px)` on the label inside `.items_end()` aligns the visual bottom
/// pixels of digits (`0-9`) and CJK/Latin caption glyphs onto the same horizontal pixel row.
pub fn inline_kpi_item(
    p: &ThemePalette,
    value_element: impl IntoElement,
    label: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .items_end()
        .gap(ui_length(8.0))
        .child(value_element)
        .child(
            div()
                .text_size(ui_length(12.2))
                .line_height(ui_length(14.0))
                .pb(ui_length(2.5))
                .text_color(p.muted.to_hsla())
                .child(label.into()),
        )
}

/// Flat, hairline-divided large-numeral KPI strip designed to sit inside `hero_card_with_glow`
/// without nested box-in-box border clutter.
pub fn inline_kpi_strip(
    p: &ThemePalette,
    metrics: &[(SharedString, SharedString)],
) -> Div {
    let divider_c = p.accent.alpha(0.16);
    let mut row = div()
        .w_full()
        .pt(ui_length(16.0))
        .border_t_1()
        .border_color(p.accent.alpha(0.14).to_hsla())
        .flex()
        .flex_wrap()
        .items_center()
        .gap(ui_length(24.0));

    for (idx, (val, label)) in metrics.iter().enumerate() {
        if idx > 0 {
            row = row.child(
                div()
                    .w(px(1.0))
                    .h(ui_length(18.0))
                    .flex_none()
                    .bg(divider_c),
            );
        }
        row = row.child(inline_kpi_item(
            p,
            inline_kpi_numeral(val.clone(), p.text),
            label.clone(),
        ));
    }
    row
}

/// Standard `1px × 16px` vertical hairline separator placed between topbar trailing tools
/// and custom window controls (`—` `□` `×`), ensuring identical spacing across all Perch apps.
pub fn topbar_window_controls_divider(p: &ThemePalette) -> Div {
    div()
        .px(ui_length(3.0))
        .flex()
        .items_center()
        .child(div().w(px(1.0)).h(ui_length(16.0)).bg(p.border_subtle))
}

/// Unified `28×28px` micro-surface square icon utility button (`surface` bg, `1px border_subtle`,
/// `8px` radius, `13.5px` icon, `elevated` hover) for the `44px` topbar trailing cluster.
pub fn topbar_icon_button(
    id: impl Into<ElementId>,
    p: &ThemePalette,
    icon: IconName,
    tooltip: Option<SharedString>,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let base_bg = if active { p.elevated } else { p.surface };
    let hover_bg = p.elevated;
    let press_bg = p.hover;
    let border_c = if active { p.accent } else { p.border_subtle };
    let hover_border = p.border;
    let accent_c = p.accent;
    let icon_fg = if active { p.text } else { p.muted };
    let icon_hover_fg = p.text;
    let el_id: ElementId = id.into();
    let grp_id: SharedString = format!("{el_id:?}-topbar-ic-grp").into();

    with_focus_visible(move |show_focus| {
        let grp_for_hover = grp_id.clone();
        div()
            .id(el_id.clone())
            .group(grp_id.clone())
            .tab_index(0)
            .w(ui_length(28.0))
            .h(ui_length(28.0))
            .rounded(ui_length(8.0))
            .bg(base_bg)
            .border_1()
            .border_color(border_c.to_hsla())
            .when(show_focus, |d| {
                d.focus(move |s| s.border_color(accent_c.to_hsla()))
            })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).border_color(hover_border.to_hsla()))
            .active(move |s| s.bg(press_bg))
            .when_some(tooltip, |d, tip| d.tooltip(text_tooltip(tip)))
            .on_click(on_click)
            .child(
                gpui::svg()
                    .path(icon.path())
                    .w(ui_length(13.5))
                    .h(ui_length(13.5))
                    .flex_none()
                    .text_color(icon_fg.to_hsla())
                    .group_hover(grp_for_hover, move |s| {
                        s.text_color(icon_hover_fg.to_hsla())
                    }),
            )
            .into_any_element()
    })
}

/// Unified `28px`-tall micro-surface badge utility button (e.g. `中` / `EN` language switch)
/// matching [`topbar_icon_button`] geometry (`min_w: 28px`, `h: 28px`, `rounded: 8px`,
/// `surface` bg, `1px border_subtle`).
pub fn topbar_badge_button(
    id: impl Into<ElementId>,
    p: &ThemePalette,
    badge_text: impl Into<SharedString>,
    tooltip: Option<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let badge_text: SharedString = badge_text.into();
    let base_bg = p.surface;
    let hover_bg = p.elevated;
    let press_bg = p.hover;
    let border_c = p.border_subtle;
    let hover_border = p.border;
    let accent_c = p.accent;
    let fg = p.muted;
    let hover_fg = p.text;
    let el_id: ElementId = id.into();
    let grp_id: SharedString = format!("{el_id:?}-topbar-bdg-grp").into();

    with_focus_visible(move |show_focus| {
        let grp_for_hover = grp_id.clone();
        let txt = badge_text.clone();
        div()
            .id(el_id.clone())
            .group(grp_id.clone())
            .tab_index(0)
            .min_w(ui_length(28.0))
            .h(ui_length(28.0))
            .px(ui_length(7.0))
            .rounded(ui_length(8.0))
            .bg(base_bg)
            .border_1()
            .border_color(border_c.to_hsla())
            .when(show_focus, |d| {
                d.focus(move |s| s.border_color(accent_c.to_hsla()))
            })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).border_color(hover_border.to_hsla()))
            .active(move |s| s.bg(press_bg))
            .when_some(tooltip, |d, tip| d.tooltip(text_tooltip(tip)))
            .on_click(on_click)
            .child(
                div()
                    .text_size(ui_length(11.0))
                    .line_height(ui_length(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg.to_hsla())
                    .group_hover(grp_for_hover, move |s| s.text_color(hover_fg.to_hsla()))
                    .child(txt),
            )
            .into_any_element()
    })
}

/// Unified `28px`-tall compact search / command palette trigger pill (`surface` bg,
/// `1px border_subtle`, `8px` radius, left `13px` Search icon + `12px` placeholder +
/// optional trailing `⌘K` / `/` shortcut keycap) shared across all Perch Suite topbars.
pub fn topbar_search_trigger(
    id: impl Into<ElementId>,
    p: &ThemePalette,
    placeholder: impl Into<SharedString>,
    shortcut_key: Option<&'static str>,
    use_cmd_icon: bool,
    tooltip: Option<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let placeholder: SharedString = placeholder.into();
    let base_bg = p.surface;
    let hover_bg = p.elevated;
    let press_bg = p.hover;
    let border_c = p.border_subtle;
    let hover_border = p.border;
    let accent_c = p.accent;
    let kbd_bg = p.panel;
    let kbd_border = p.border_subtle;
    let subtle_fg = p.subtle_text;
    let fg = p.muted;
    let hover_fg = p.text;
    let el_id: ElementId = id.into();
    let grp_id: SharedString = format!("{el_id:?}-topbar-srch-grp").into();

    with_focus_visible(move |show_focus| {
        let grp_icon = grp_id.clone();
        let grp_txt = grp_id.clone();
        let ph = placeholder.clone();
        div()
            .id(el_id.clone())
            .group(grp_id.clone())
            .tab_index(0)
            .h(ui_length(28.0))
            .pl(ui_length(9.0))
            .pr(ui_length(if shortcut_key.is_some() { 6.0 } else { 10.0 }))
            .gap(ui_length(10.0))
            .rounded(ui_length(8.0))
            .bg(base_bg)
            .border_1()
            .border_color(border_c.to_hsla())
            .when(show_focus, |d| {
                d.focus(move |s| s.border_color(accent_c.to_hsla()))
            })
            .flex()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).border_color(hover_border.to_hsla()))
            .active(move |s| s.bg(press_bg))
            .when_some(tooltip, |d, tip| d.tooltip(text_tooltip(tip)))
            .on_click(on_click)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(ui_length(6.0))
                    .child(
                        gpui::svg()
                            .path(IconName::Search.path())
                            .w(ui_length(13.0))
                            .h(ui_length(13.0))
                            .flex_none()
                            .text_color(fg.to_hsla())
                            .group_hover(grp_icon, move |s| s.text_color(hover_fg.to_hsla())),
                    )
                    .child(
                        div()
                            .text_size(ui_length(12.0))
                            .line_height(ui_length(14.0))
                            .text_color(fg.to_hsla())
                            .group_hover(grp_txt, move |s| s.text_color(hover_fg.to_hsla()))
                            .whitespace_nowrap()
                            .child(ph),
                    ),
            )
            .when_some(shortcut_key, |d, key_label| {
                d.child(
                    div()
                        .h(ui_length(18.0))
                        .px(ui_length(4.5))
                        .gap(ui_length(2.5))
                        .rounded(ui_length(4.5))
                        .bg(kbd_bg)
                        .border_1()
                        .border_color(kbd_border.to_hsla())
                        .flex()
                        .items_center()
                        .when(use_cmd_icon, |k| {
                            k.child(svg_icon(IconName::CmdClover, 8.5, subtle_fg))
                        })
                        .child(
                            div()
                                .font_family("monospace")
                                .text_size(ui_length(9.5))
                                .line_height(ui_length(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(subtle_fg.to_hsla())
                                .child(key_label),
                        ),
                )
            })
            .into_any_element()
    })
}

/// Unified `44px` frameless right-column header bar with title, high-frequency trailing actions,
/// drag/double-click zoom dispatch, and optional platform-aware `window_controls`.
pub fn unified_topbar(
    p: &ThemePalette,
    title: impl Into<SharedString>,
    trailing_actions: Vec<AnyElement>,
    csd_window_controls: Option<Div>,
) -> Div {
    let right_pad = if csd_window_controls.is_some() {
        10.0
    } else {
        18.0
    };
    let mut actions_row = div()
        .flex()
        .items_center()
        .gap(ui_length(6.0))
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        });
    for act in trailing_actions {
        actions_row = actions_row.child(act);
    }
    if let Some(controls) = csd_window_controls {
        actions_row = actions_row
            .child(topbar_window_controls_divider(p))
            .child(controls);
    }

    div()
        .w_full()
        .h(ui_length(crate::shell::UNIFIED_HEADER_HEIGHT))
        .flex_none()
        .pl(ui_length(22.0))
        .pr(ui_length(right_pad))
        .border_b_1()
        .border_color(p.border_subtle.to_hsla())
        .window_control_area(WindowControlArea::Drag)
        .on_mouse_down(MouseButton::Left, |ev, window, _| {
            crate::shell::handle_csd_titlebar_mouse_down(ev, window);
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(ui_length(10.0))
        .child(
            div()
                .text_size(ui_length(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text.to_hsla())
                .truncate()
                .child(title.into()),
        )
        .child(actions_row)
}

// =============================================================================
// Unified Master-Detail Settings Workbench (`920x640px`, Quaker-Standard)
// =============================================================================

/// Status and version footer data displayed at the bottom of the `206px` left category rail
/// inside [`settings_workbench_modal`].
#[derive(Clone, Debug)]
pub struct SettingsWorkbenchFooter {
    pub status_color: Color,
    pub status_pulse: Option<f32>,
    pub status_text: SharedString,
    pub summary_text: SharedString,
    pub version_text: SharedString,
}

/// Category navigation item (`36px` height) for the left rail of [`settings_workbench_modal`],
/// designed to be wrapped inside [`settings_nav_track`].
pub fn settings_nav_item(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    icon: IconName,
    label: impl Into<SharedString>,
    selected: bool,
    dot_color: Option<Color>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let el_id: ElementId = id.into();
    let anim_id = (el_id.clone(), "perch-settings-nav-anim");
    let (_, _, _, active_icon) = p.nav_capsule_colors();
    let idle_icon = p.muted;
    let idle_text = p.muted;
    let active_text = p.text;
    let accent = p.accent;
    let hover_bg = p.hover.alpha(0.55);
    let label: SharedString = label.into();
    let on_click = Rc::new(on_click);

    animated_bool(
        anim_id,
        selected,
        DURATION_FAST,
        ease_out_cubic,
        move |t| {
            let icon_color = palette_color(t, idle_icon, active_icon);
            let text_color = palette_color(t, idle_text, active_text);
            let on_click = Rc::clone(&on_click);
            let el_id = el_id.clone();
            let label = label.clone();

            with_focus_visible(move |show_focus| {
                let on_click = Rc::clone(&on_click);
                div()
                    .id(el_id)
                    .tab_index(0)
                    .w_full()
                    .h(ui_length(36.0))
                    .pl(ui_length(13.0))
                    .pr(ui_length(10.0))
                    .rounded(ui_length(8.0))
                    .border_1()
                    .border_color(Color::TRANSPARENT.to_hsla())
                    .when(show_focus, |el| {
                        el.focus(move |s| s.border_color(accent.to_hsla()))
                    })
                    .flex()
                    .items_center()
                    .gap(ui_length(10.0))
                    .cursor_pointer()
                    .text_size(ui_length(13.0))
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(text_color.to_hsla())
                    .hover(move |s| {
                        if selected {
                            s
                        } else {
                            s.bg(hover_bg)
                        }
                    })
                    .active(|s| s.opacity(0.88))
                    .on_click(move |ev, win, cx| on_click(ev, win, cx))
                    .child(svg_icon(icon, 15.0, icon_color))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(label.clone()),
                    )
                    .when_some(dot_color, |row, color| {
                        row.child(
                            div()
                                .w(ui_length(6.0))
                                .h(ui_length(6.0))
                                .rounded_full()
                                .flex_none()
                                .bg(color),
                        )
                    })
                    .into_any_element()
            })
            .into_any_element()
        },
    )
    .into_any_element()
}

/// Gliding vertical track for [`settings_nav_item`] tabs inside [`settings_workbench_modal`].
pub fn settings_nav_track(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    selected_idx: usize,
    items: Vec<AnyElement>,
) -> SlidingSegmentedElement {
    let (pill_bg, pill_border, pill_bar, _) = p.nav_capsule_colors();
    sliding_segmented(
        id,
        selected_idx,
        SegmentedAxis::Vertical,
        Color::TRANSPARENT,
        Color::TRANSPARENT,
        0.0,
        pill_bg,
        pill_border,
        8.0,
        Some(pill_bar),
        true,
        0.0,
        6.0,
        items,
    )
}

/// Right-pane category header (`16px Semibold` title + `12px muted` description + hairline divider)
/// for [`settings_workbench_modal`].
pub fn settings_page_header(
    p: &ThemePalette,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    trailing: Option<AnyElement>,
) -> Div {
    div()
        .w_full()
        .pb(ui_length(12.0))
        .border_b_1()
        .border_color(p.border_subtle.to_hsla())
        .flex()
        .items_start()
        .justify_between()
        .gap(ui_length(16.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(ui_length(4.0))
                .child(
                    div()
                        .text_size(ui_length(16.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text.to_hsla())
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(ui_length(12.0))
                        .text_color(p.muted.to_hsla())
                        .child(description.into()),
                ),
        )
        .when_some(trailing, |header, el| {
            header.child(div().flex_none().child(el))
        })
}

/// Grouped `surface` card (`16px` padding, `12px` radius, `1px border_subtle`) inside a
/// [`settings_workbench_modal`] detail pane, pre-populated with a `14px Semibold` section heading.
pub fn settings_section_card(p: &ThemePalette, title: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(ui_length(14.0))
        .p(ui_length(16.0))
        .rounded(ui_length(12.0))
        .bg(p.surface)
        .border_1()
        .border_color(p.border_subtle.to_hsla())
        .child(
            div()
                .text_size(ui_length(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text.to_hsla())
                .child(title.into()),
        )
}

/// Key-value metadata row for diagnostic paths, endpoints, and version details inside [`settings_section_card`].
pub fn settings_kv_row(
    p: &ThemePalette,
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    monospace: bool,
    trailing: Option<AnyElement>,
) -> Div {
    let mut val_el = div()
        .text_size(ui_length(12.5))
        .text_color(p.text.to_hsla())
        .truncate()
        .child(value.into());
    if monospace {
        val_el = val_el.font_family("monospace");
    }

    div()
        .w_full()
        .py(ui_length(3.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(ui_length(12.0))
        .child(
            div()
                .flex_none()
                .text_size(ui_length(12.5))
                .text_color(p.muted.to_hsla())
                .child(label.into()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .justify_end()
                .gap(ui_length(8.0))
                .child(val_el)
                .when_some(trailing, |row, el| row.child(div().flex_none().child(el))),
        )
}

/// `66x44px` miniature Perch Suite workbench preview rendering a candidate [`ThemePalette`]'s
/// actual sidebar, active nav capsule, topbar, hero surface, accent CTA, and console recess.
pub fn theme_mini_preview(preview: &ThemePalette) -> Div {
    let (hero_bg, hero_border) = preview.hero_colors();
    let (nav_bg, _, nav_bar, _) = preview.nav_capsule_colors();

    div()
        .w(ui_length(66.0))
        .h(ui_length(44.0))
        .flex_none()
        .rounded(ui_length(8.0))
        .overflow_hidden()
        .border_1()
        .border_color(preview.border.to_hsla())
        .bg(preview.background)
        .flex()
        .child(
            div()
                .w(ui_length(20.0))
                .h_full()
                .rounded_tl(ui_length(7.0))
                .rounded_bl(ui_length(7.0))
                .p(ui_length(4.0))
                .bg(preview.panel)
                .border_r_1()
                .border_color(preview.border_subtle.to_hsla())
                .flex()
                .flex_col()
                .gap(ui_length(4.0))
                .child(
                    div()
                        .h(px(4.0))
                        .w(px(11.0))
                        .rounded(px(1.5))
                        .bg(preview.text),
                )
                .child(
                    div()
                        .h(px(7.0))
                        .rounded(px(2.5))
                        .bg(nav_bg)
                        .flex()
                        .items_center()
                        .pl(px(1.5))
                        .child(
                            div()
                                .w(px(1.5))
                                .h(px(4.5))
                                .rounded_full()
                                .bg(nav_bar),
                        ),
                )
                .child(
                    div()
                        .h(px(4.0))
                        .w(px(10.0))
                        .rounded(px(1.5))
                        .bg(preview.subtle_text),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .h(px(5.0))
                        .rounded(px(2.0))
                        .bg(preview.surface)
                        .border_1()
                        .border_color(preview.border_subtle.to_hsla()),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(8.0))
                        .px(ui_length(4.0))
                        .border_b_1()
                        .border_color(preview.border_subtle.to_hsla())
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .w(px(4.0))
                                .h(px(4.0))
                                .rounded_full()
                                .bg(preview.success_bright),
                        )
                        .child(
                            div()
                                .w(px(8.0))
                                .h(px(3.0))
                                .rounded(px(1.5))
                                .bg(preview.elevated),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .p(ui_length(4.0))
                        .flex()
                        .flex_col()
                        .gap(ui_length(4.0))
                        .child(
                            div()
                                .h(px(11.0))
                                .px(ui_length(4.0))
                                .rounded(px(3.0))
                                .bg(hero_bg)
                                .border_1()
                                .border_color(hero_border.to_hsla())
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .h(px(3.5))
                                        .w(px(13.0))
                                        .rounded(px(1.5))
                                        .bg(preview.text),
                                )
                                .child(
                                    div()
                                        .h(px(5.0))
                                        .w(px(9.0))
                                        .rounded(px(2.0))
                                        .bg(preview.accent),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p(ui_length(2.0))
                                .rounded(px(3.0))
                                .bg(preview.console_bg)
                                .border_1()
                                .border_color(preview.border_subtle.to_hsla())
                                .flex()
                                .flex_col()
                                .justify_center()
                                .gap(ui_length(2.0))
                                .child(
                                    div()
                                        .h(px(2.5))
                                        .w(px(15.0))
                                        .rounded(px(1.0))
                                        .bg(preview.success_bright),
                                )
                                .child(
                                    div()
                                        .h(px(2.5))
                                        .w(px(22.0))
                                        .rounded(px(1.0))
                                        .bg(preview.muted),
                                ),
                        ),
                ),
        )
}

/// Interactive 2-column theme selection swatch card pairing [`theme_mini_preview`] with title,
/// optional default badge, subtitle, and active check indicator.
#[allow(clippy::too_many_arguments)]
pub fn theme_swatch_card(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    swatch_palette: &ThemePalette,
    name: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    default_badge: Option<SharedString>,
    selected: bool,
    on_select: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let el_id: ElementId = id.into();
    let swatch = *swatch_palette;
    let accent = p.accent;
    let accent_hover = p.accent_hover;
    let border_subtle = p.border_subtle;
    let border = p.border;
    let hover = p.hover;
    let bg_idle = p.background;
    let bg_selected = p.accent.alpha(0.10);
    let badge_bg = p.accent.alpha(0.14);
    let text_c = p.text;
    let muted_c = p.muted;
    let name: SharedString = name.into();
    let subtitle: SharedString = subtitle.into();
    let on_select = Rc::new(on_select);

    div()
        .flex_1()
        .min_w_0()
        .child(with_focus_visible(move |show_focus| {
            let on_click = Rc::clone(&on_select);
            let on_key = Rc::clone(&on_select);
            let el_id = el_id.clone();
            let name = name.clone();
            let subtitle = subtitle.clone();
            let default_badge = default_badge.clone();
            let preview = theme_mini_preview(&swatch);

            div()
                .id(el_id)
                .tab_index(0)
                .when(show_focus, |el| {
                    el.focus(move |s| s.border_1().border_color(accent.to_hsla()))
                })
                .w_full()
                .p(ui_length(10.0))
                .rounded(ui_length(9.0))
                .border_1()
                .border_color(if selected {
                    accent.to_hsla()
                } else {
                    border_subtle.to_hsla()
                })
                .bg(if selected { bg_selected } else { bg_idle })
                .cursor_pointer()
                .hover(move |s| {
                    if selected {
                        s.border_color(accent_hover.to_hsla())
                    } else {
                        s.bg(hover).border_color(border.to_hsla())
                    }
                })
                .active(|s| s.opacity(0.88))
                .on_click(move |ev, win, cx| on_click(ev, win, cx))
                .on_key_down(move |ev: &KeyDownEvent, win, cx| {
                    if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                        on_key(&ClickEvent::default(), win, cx);
                        cx.stop_propagation();
                    }
                })
                .flex()
                .items_center()
                .gap(ui_length(12.0))
                .child(preview)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(ui_length(3.5))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(ui_length(6.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(ui_length(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(text_c.to_hsla())
                                        .truncate()
                                        .child(name),
                                )
                                .when_some(default_badge, |row, badge_text| {
                                    row.child(
                                        div()
                                            .flex_none()
                                            .px(ui_length(6.0))
                                            .py(ui_length(1.5))
                                            .rounded(ui_length(4.5))
                                            .bg(badge_bg)
                                            .text_size(ui_length(10.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(accent.to_hsla())
                                            .child(badge_text),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(ui_length(11.5))
                                .text_color(muted_c.to_hsla())
                                .truncate()
                                .child(subtitle),
                        ),
                )
                .when(selected, |card| {
                    card.child(svg_icon(IconName::Check, 14.0, accent))
                })
                .into_any_element()
        }))
}

/// Unified `920x640px` Master-Detail Settings Workbench Modal across all Perch Suite desktop apps
/// (standardized from Quaker's two-column Preferences architecture).
#[allow(clippy::too_many_arguments)]
pub fn settings_workbench_modal(
    p: &ThemePalette,
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    nav_eyebrow: impl Into<SharedString>,
    selected_nav_idx: usize,
    nav_items: Vec<AnyElement>,
    rail_footer: SettingsWorkbenchFooter,
    pane_content: impl IntoElement,
    bottom_feedback: Option<AnyElement>,
    progress: f32,
    interactive: bool,
    scrim_corners: Corners<Pixels>,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let el_id: ElementId = id.into();
    let scrim_id = (el_id.clone(), "perch-settings-scrim");
    let close_x_id = (el_id.clone(), "perch-settings-close-x");
    let nav_scroll_id = (el_id.clone(), "perch-settings-nav-scroll");
    let nav_track_id = (el_id.clone(), "perch-settings-nav-track");
    let content_scroll_id = (el_id.clone(), "perch-settings-content-scroll");

    let title: SharedString = title.into();
    let subtitle: SharedString = subtitle.into();
    let nav_eyebrow: SharedString = nav_eyebrow.into();
    let prog = progress.clamp(0.0, 1.0);
    let has_bottom_feedback = bottom_feedback.is_some();
    let on_close = Rc::new(on_close);
    let on_close_backdrop = Rc::clone(&on_close);
    let on_close_btn = Rc::clone(&on_close);
    let close_hover = p.theme_color(
        Color::hex_alpha(0x09090b, 0.06),
        Color::hex_alpha(0xffffff, 0.08),
    );
    let scrim_c = p.scrim.alpha(p.scrim.a * prog);

    apply_stateful_corners(div().id(scrim_id), scrim_corners)
        .absolute()
        .inset_0()
        .p(ui_length(20.0))
        .bg(scrim_c)
        .when(interactive, |d| {
            d.occlude()
                .on_mouse_down(MouseButton::Left, move |_, win, cx| {
                    on_close_backdrop(&ClickEvent::default(), win, cx);
                })
        })
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .id(el_id)
                .relative()
                .top(ui_length((1.0 - prog) * 14.0))
                .opacity(prog)
                .w(ui_length(920.0))
                .h(ui_length(640.0))
                .max_w_full()
                .max_h_full()
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(ui_length(14.0))
                .border_1()
                .border_color(p.border.to_hsla())
                .bg(p.panel)
                .shadow_xl()
                .when(interactive, |modal| {
                    modal
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(|_, _, cx| {
                            cx.stop_propagation();
                        })
                })
                // 1. Top 60px Header Bar
                .child(
                    div()
                        .h(ui_length(60.0))
                        .px(ui_length(20.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_between()
                        .border_b_1()
                        .border_color(p.border_subtle.to_hsla())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(ui_length(12.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .w(ui_length(34.0))
                                        .h(ui_length(34.0))
                                        .flex_none()
                                        .rounded(ui_length(10.0))
                                        .bg(p.accent.alpha(0.13))
                                        .border_1()
                                        .border_color(p.accent.alpha(0.22).to_hsla())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(svg_icon(IconName::Settings, 16.0, p.accent)),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(ui_length(2.0))
                                        .child(
                                            div()
                                                .text_size(ui_length(14.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.text.to_hsla())
                                                .truncate()
                                                .child(title),
                                        )
                                        .child(
                                            div()
                                                .text_size(ui_length(12.0))
                                                .text_color(p.subtle_text.to_hsla())
                                                .truncate()
                                                .child(subtitle),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id(close_x_id)
                                .w(ui_length(28.0))
                                .h(ui_length(28.0))
                                .flex_none()
                                .rounded(ui_length(7.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(close_hover))
                                .on_click(move |ev, win, cx| on_close_btn(ev, win, cx))
                                .child(svg_icon(IconName::X, 15.0, p.muted)),
                        ),
                )
                // 2. Two-Column Split Body (206px Category Rail + Scrollable Settings Canvas)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .child(
                            div()
                                .w(ui_length(206.0))
                                .max_w(relative(0.35))
                                .flex_none()
                                .when(!has_bottom_feedback, |d| d.rounded_bl(ui_length(13.0)))
                                .bg(p.panel)
                                .border_r_1()
                                .border_color(p.border_subtle.to_hsla())
                                .p(ui_length(12.0))
                                .flex()
                                .flex_col()
                                .justify_between()
                                .child(
                                    div()
                                        .id(nav_scroll_id)
                                        .min_h_0()
                                        .overflow_y_scroll()
                                        .flex()
                                        .flex_col()
                                        .gap(ui_length(6.0))
                                        .child(
                                            div()
                                                .px(ui_length(12.0))
                                                .pb(ui_length(4.0))
                                                .text_size(ui_length(10.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(p.subtle_text.to_hsla())
                                                .child(nav_eyebrow),
                                        )
                                        .child(settings_nav_track(
                                            p,
                                            nav_track_id,
                                            selected_nav_idx,
                                            nav_items,
                                        )),
                                )
                                .child(
                                    div()
                                        .flex_none()
                                        .pt(ui_length(12.0))
                                        .border_t_1()
                                        .border_color(p.border_subtle.to_hsla())
                                        .px(ui_length(8.0))
                                        .flex()
                                        .flex_col()
                                        .gap(ui_length(6.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .items_center()
                                                .justify_between()
                                                .gap(ui_length(6.0))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap(ui_length(6.0))
                                                        .child(status_dot(
                                                            rail_footer.status_color,
                                                            rail_footer.status_pulse,
                                                            rail_footer.status_pulse.is_some(),
                                                        ))
                                                        .child(
                                                            div()
                                                                .text_size(ui_length(11.8))
                                                                .text_color(p.muted.to_hsla())
                                                                .child(rail_footer.status_text),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(ui_length(11.5))
                                                        .text_color(p.subtle_text.to_hsla())
                                                        .child(rail_footer.summary_text),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .font_family("monospace")
                                                .text_size(ui_length(11.5))
                                                .text_color(p.subtle_text.to_hsla())
                                                .child(rail_footer.version_text),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id(content_scroll_id)
                                .flex_1()
                                .min_w_0()
                                .min_h_0()
                                .when(!has_bottom_feedback, |d| d.rounded_br(ui_length(13.0)))
                                .overflow_y_scroll()
                                .bg(p.background)
                                .p(ui_length(24.0))
                                .child(pane_content),
                        ),
                )
                .when_some(bottom_feedback, |modal, bar| modal.child(bar)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Tiling;

    #[test]
    fn frameless_client_resize_edges_respect_maximized_and_tiling_states() {
        assert!(active_window_resize_edges(Decorations::Server, false, false).is_empty());
        let client = Decorations::Client {
            tiling: Tiling::default(),
        };
        assert_eq!(active_window_resize_edges(client, false, false).len(), 8);
        assert!(active_window_resize_edges(client, true, false).is_empty());
        assert!(active_window_resize_edges(client, false, true).is_empty());

        let left_tiled = Decorations::Client {
            tiling: Tiling {
                top: true,
                bottom: true,
                left: true,
                right: false,
            },
        };
        assert_eq!(
            active_window_resize_edges(left_tiled, false, false),
            vec![ResizeEdge::Right]
        );

        let floating_corners = window_corner_radii_from_state(client, false, false, 14.0);
        assert_eq!(floating_corners, Corners::all(px(14.0)));
        assert_eq!(
            window_corner_radii_from_state(client, true, false, 14.0),
            Corners::all(px(0.0))
        );

        // Rounded corner interior clipping check for hero pulse arcs
        assert!(point_in_rounded_rect(50.0, 50.0, 200.0, 100.0, 16.0));
        assert!(!point_in_rounded_rect(1.0, 1.0, 200.0, 100.0, 16.0));
        assert!(point_in_rounded_rect(1.0, 1.0, 200.0, 100.0, 0.0));
    }
}
