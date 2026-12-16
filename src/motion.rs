//! Unified motion timing tokens, precision easing curves, keyboard focus-ring gating,
//! and interruptible GPUI transition choreographers with first-frame spike protection.
//!
//! Timing ladder:
//! - Micro (`100ms`): tactile button presses, window controls, focus borders
//! - Fast (`160ms`): hover highlights, copy confirmation morph, quick reveals
//! - Accordion (`180ms`): dynamic measured natural-height drawer expansion
//! - Glide (`200ms`): sliding sidebar capsules & segmented pill tracks
//! - Standard (`220ms`): directional view/tab transitions, drawers, banners
//! - Theme (`240ms`): full-window RGBA palette crossfade
//! - Spring (`240ms`): tactile switches & radio cards with gentle ~5% overshoot
//! - Airlock (`280ms`): security pairing curtain & staggered digits
//! - Spin (`900ms`): continuous loading / refresh indicator rotation
//! - Ambient Pulse (`2200ms`): focused-only breathing live beacons & radar rings (0% unfocused wakeup)

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
    rc::Rc,
    sync::OnceLock,
    time::{Duration, Instant},
};

use gpui::{
    AlignItems, AnyElement, App, BorderStyle, Bounds, ContentMask, Corners, Display, Edges,
    Element, ElementId, FlexDirection, Global, GlobalElementId, Hsla, InspectorElementId,
    IntoElement, LayoutId, Overflow, Pixels, Style, Task, Transformation, Window, WindowId, div,
    point, prelude::*, px, quad, radians, size, svg,
};

use crate::{
    color::{Color, lerp_color},
    icons::IconName,
    theme::{ThemePalette, ui_length},
};

pub const DURATION_MICRO: Duration = Duration::from_millis(100);
pub const DURATION_FAST: Duration = Duration::from_millis(160);
pub const DURATION_ACCORDION: Duration = Duration::from_millis(180);
pub const DURATION_GLIDE: Duration = Duration::from_millis(200);
pub const DURATION_STANDARD: Duration = Duration::from_millis(220);
pub const DURATION_THEME: Duration = Duration::from_millis(240);
pub const DURATION_SPRING: Duration = Duration::from_millis(240);
pub const DURATION_AIRLOCK: Duration = Duration::from_millis(280);
pub const DURATION_SLOW: Duration = Duration::from_millis(300);
pub const DURATION_SPIN: Duration = Duration::from_millis(900);
pub const DURATION_PULSE: Duration = Duration::from_millis(2200);

pub const PULSE_PERIOD_SECS: f32 = 2.20;
pub const PULSE_FRAME_INTERVAL: Duration = Duration::from_millis(33);
pub const COPY_FEEDBACK_HOLD: Duration = Duration::from_millis(1600);

#[derive(Clone, Copy, Debug, Default)]
pub struct MotionSettings {
    pub reduced: bool,
}

impl Global for MotionSettings {}

#[inline]
fn parse_reduce_motion_value(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed == "1" || trimmed.eq_ignore_ascii_case("true")
}

/// Checks `PERCH_REDUCE_MOTION`, `WALDO_REDUCE_MOTION`, `QUAKER_REDUCE_MOTION`, or `NO_MOTION` (`1` / `true`).
/// Cached once in a process-wide `OnceLock` so per-frame `is_reduced` checks never contend on libc `getenv`.
pub fn env_reduce_motion() -> bool {
    static CACHED: OnceLock<bool> = OnceLock::new();
    *CACHED.get_or_init(|| {
        [
            "PERCH_REDUCE_MOTION",
            "WALDO_REDUCE_MOTION",
            "QUAKER_REDUCE_MOTION",
            "NO_MOTION",
        ]
        .into_iter()
        .any(|var| {
            std::env::var(var)
                .ok()
                .is_some_and(|val| parse_reduce_motion_value(&val))
        })
    })
}

/// Per-window coalesced timer registry for low-frequency ambient animations (e.g. `33ms` ~30 FPS
/// breathing beacons and `40ms` caret blink), avoiding 60-144 Hz full-window VSync redraws and
/// holding owned `Task<()>` handles so in-flight timers cancel cleanly when a window closes.
#[derive(Default)]
pub struct ThrottledRefreshRegistry {
    in_flight: RefCell<HashMap<(WindowId, u32), Task<()>>>,
}

impl Global for ThrottledRefreshRegistry {}

/// Initializes the coalesced throttled-refresh timer registry on `App`.
pub fn init_throttled_refresh_registry(cx: &mut App) {
    cx.set_global(ThrottledRefreshRegistry::default());
}

/// Coalesces periodic window refreshes onto at most one timer per `(WindowId, interval_ms)` bucket.
pub fn schedule_throttled_refresh(window: &mut Window, cx: &App, interval: Duration) {
    if interval.is_zero() {
        window.request_animation_frame();
        return;
    }
    let Some(registry) = cx.try_global::<ThrottledRefreshRegistry>() else {
        window.request_animation_frame();
        return;
    };
    let bucket_ms = interval.as_millis().clamp(1, u128::from(u32::MAX)) as u32;
    let window_id = window.window_handle().window_id();
    let key = (window_id, bucket_ms);
    if registry.in_flight.borrow().contains_key(&key) {
        return;
    }
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(interval).await;
        let _ = cx.update(|window, cx| {
            if let Some(reg) = cx.try_global::<ThrottledRefreshRegistry>() {
                reg.in_flight.borrow_mut().remove(&key);
            }
            window.refresh();
        });
    });
    if let Some(reg) = cx.try_global::<ThrottledRefreshRegistry>() {
        reg.in_flight.borrow_mut().insert(key, task);
    }
}

/// Cancels and drops any in-flight throttled refresh timers for `window` before closing it,
/// preventing post-close foreground wakeups on Linux/Windows tray transitions.
pub fn cancel_throttled_refreshes_for_window(window: &Window, cx: &App) {
    if let Some(reg) = cx.try_global::<ThrottledRefreshRegistry>() {
        let target_id = window.window_handle().window_id();
        reg.in_flight
            .borrow_mut()
            .retain(|&(wid, _), _| wid != target_id);
    }
}

#[inline]
pub fn is_reduced(cx: &App) -> bool {
    env_reduce_motion()
        || cx
            .try_global::<MotionSettings>()
            .is_some_and(|settings| settings.reduced)
}

pub fn set_reduced(cx: &mut App, reduced: bool) {
    cx.set_global(MotionSettings { reduced });
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FocusVisibility {
    pub keyboard_active: bool,
}

impl Global for FocusVisibility {}

#[inline]
pub fn is_keyboard_focus_visible(cx: &App) -> bool {
    cx.try_global::<FocusVisibility>()
        .is_some_and(|state| state.keyboard_active)
}

pub fn set_keyboard_focus_visible(cx: &mut App, keyboard_active: bool) {
    if is_keyboard_focus_visible(cx) != keyboard_active {
        cx.set_global(FocusVisibility { keyboard_active });
    }
}

/// Registers a global keystroke observer that enables keyboard focus rings whenever `Tab` is pressed.
pub fn install_focus_visibility_tracker(cx: &mut App) {
    set_keyboard_focus_visible(cx, false);
    cx.observe_keystrokes(|event, window, cx| {
        if event.keystroke.key.eq_ignore_ascii_case("tab") && !is_keyboard_focus_visible(cx) {
            set_keyboard_focus_visible(cx, true);
            window.refresh();
        }
    })
    .detach();
}

/// Attaches a root mouse-down capture listener that clears keyboard `Tab` focus rings on pointer input.
pub fn track_focus_visibility(el: gpui::Div) -> gpui::Div {
    el.capture_any_mouse_down(|_, window, cx| {
        if is_keyboard_focus_visible(cx) {
            set_keyboard_focus_visible(cx, false);
            window.refresh();
        }
    })
}

/// Evaluates `builder` during `request_layout` with whether keyboard `Tab` focus
/// rings should be visible, hiding focus outlines after pointer clicks.
pub fn with_focus_visible(
    builder: impl FnOnce(bool) -> AnyElement + 'static,
) -> FocusVisibleElement {
    FocusVisibleElement {
        builder: Some(Box::new(builder)),
    }
}

pub struct FocusVisibleElement {
    builder: Option<Box<dyn FnOnce(bool) -> AnyElement + 'static>>,
}

impl IntoElement for FocusVisibleElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for FocusVisibleElement {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut element = (self.builder.take().expect("focus visible builder consumed"))(
            is_keyboard_focus_visible(cx),
        );
        let layout_id = element.request_layout(window, cx);
        (layout_id, element)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// Clamps first-frame elapsed spikes (`> 24ms` due to cold layout/paint) back to `16ms` so animations never skip.
#[inline]
fn prime_start_time(start: &mut Instant, primed: &mut bool) {
    if !*primed {
        *primed = true;
        if start.elapsed() > Duration::from_millis(24) {
            *start = Instant::now() - Duration::from_millis(16);
        }
    }
}

#[inline]
pub fn linear(t: f32) -> f32 {
    t.clamp(0.0, 1.0)
}

#[inline]
pub fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t.clamp(0.0, 1.0)
}

#[inline]
pub fn lerp_px(from: f32, to: f32, t: f32) -> Pixels {
    px(lerp(from, to, t))
}

#[inline]
pub fn ease_in_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t
}

#[inline]
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[inline]
pub fn ease_out_quart(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(4)
}

/// Quintic ease-out (`1 - (1 - t)^5`) for smooth directional page deceleration.
#[inline]
pub fn ease_out_quint(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(5)
}

#[inline]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
    }
}

/// Tactile spring ease with gentle overshoot (`~5%`) settling cleanly to `1.0` for switches & radio cards.
#[inline]
pub fn ease_spring(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        let c1 = 1.15;
        let c3 = c1 + 1.0;
        1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
    }
}

/// Smooth cosine breathing wave in `[0.0, 1.0]` over one `0.0..1.0` cycle.
#[inline]
pub fn breathe(cycle: f32) -> f32 {
    let c = cycle.rem_euclid(1.0);
    0.5 - 0.5 * (c * TAU).cos()
}

/// Damped oscillation (`[-1, 1]` decaying to `0.0`) for attention badges over `t in 0..1`.
#[inline]
pub fn damped_pulse(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (t * PI * 3.0).sin() * (1.0 - t).powi(2)
}

/// Focused-only ambient breathing value in `Some(0.0..=1.0)`.
///
/// Requests an animation frame ONLY while `active` is true, the window is focused,
/// and reduced motion is off — dropping immediately to `0%` background CPU/GPU wakeup when unfocused.
pub fn ambient_pulse_window(
    window: &mut Window,
    cx: &App,
    origin: Instant,
    active: bool,
) -> Option<f32> {
    if !active || !window.is_window_active() || is_reduced(cx) {
        return None;
    }
    let phase = (origin.elapsed().as_secs_f32() / PULSE_PERIOD_SECS).rem_euclid(1.0);
    schedule_throttled_refresh(window, cx, PULSE_FRAME_INTERVAL);
    Some(breathe(phase))
}

/// Interruptible `240ms` full-window RGBA `ThemePalette` crossfade choreographer.
#[derive(Debug, Clone)]
pub struct PaletteCrossfade {
    from: ThemePalette,
    target: ThemePalette,
    current: ThemePalette,
    started_at: Option<Instant>,
    primed: bool,
}

impl PaletteCrossfade {
    pub fn new(initial: ThemePalette) -> Self {
        Self {
            from: initial,
            target: initial,
            current: initial,
            started_at: None,
            primed: true,
        }
    }

    /// Steps the palette crossfade towards `next_target`, returning `(blended_palette, is_animating)`.
    pub fn step(&mut self, next_target: ThemePalette, enabled: bool) -> (ThemePalette, bool) {
        if !enabled {
            self.from = next_target;
            self.target = next_target;
            self.current = next_target;
            self.started_at = None;
            self.primed = true;
            return (next_target, false);
        }

        if self.target != next_target {
            self.from = self.current;
            self.target = next_target;
            self.started_at = Some(Instant::now());
            self.primed = false;
            return (self.current, true);
        }

        let Some(mut since) = self.started_at else {
            return (self.current, false);
        };

        prime_start_time(&mut since, &mut self.primed);
        self.started_at = Some(since);

        let raw_t = (since.elapsed().as_secs_f32() / DURATION_THEME.as_secs_f32()).clamp(0.0, 1.0);
        if raw_t >= 1.0 {
            self.from = self.target;
            self.current = self.target;
            self.started_at = None;
            (self.current, false)
        } else {
            let eased = ease_in_out_cubic(raw_t);
            self.current = self.from.blend(&self.target, eased);
            (self.current, true)
        }
    }
}

/// Interruptible directional view / tab transition choreographer.
#[derive(Debug, Clone)]
pub struct PageTransition {
    current_index: usize,
    direction: f32,
    started_at: Option<Instant>,
    primed: bool,
    duration_secs: f32,
    travel_px: f32,
}

impl PageTransition {
    pub fn new(initial_index: usize, duration: Duration, travel_px: f32) -> Self {
        Self {
            current_index: initial_index,
            direction: 1.0,
            started_at: None,
            primed: true,
            duration_secs: duration.as_secs_f32().max(0.01),
            travel_px,
        }
    }

    /// Steps the transition for this frame, returning `(opacity, signed_offset_px, is_animating)`.
    pub fn step(&mut self, target_index: usize, enabled: bool) -> (f32, f32, bool) {
        if !enabled {
            self.current_index = target_index;
            self.started_at = None;
            self.primed = true;
            return (1.0, 0.0, false);
        }

        if target_index != self.current_index {
            self.direction = if target_index >= self.current_index {
                1.0
            } else {
                -1.0
            };
            self.current_index = target_index;
            self.started_at = Some(Instant::now());
            self.primed = false;
            return (0.36, self.direction * self.travel_px, true);
        }

        let Some(mut since) = self.started_at else {
            return (1.0, 0.0, false);
        };

        prime_start_time(&mut since, &mut self.primed);
        self.started_at = Some(since);

        let raw_t = (since.elapsed().as_secs_f32() / self.duration_secs).clamp(0.0, 1.0);
        if raw_t >= 1.0 {
            self.started_at = None;
            return (1.0, 0.0, false);
        }

        let eased = ease_out_quint(raw_t);
        let opacity = lerp(0.36, 1.0, eased);
        let offset = self.direction * (1.0 - eased) * self.travel_px;
        (opacity, offset, true)
    }
}

/// Keyed entrance choreographer with staggered child support (e.g. pairing digits, banners).
#[derive(Debug, Clone, Default)]
pub struct KeyedEntrance {
    active_key: Option<String>,
    started_at: Option<Instant>,
    primed: bool,
}

impl KeyedEntrance {
    pub fn step(
        &mut self,
        key: Option<&str>,
        duration: Duration,
        enabled: bool,
        animate_on_first_seen: bool,
    ) -> (f32, bool) {
        let Some(k) = key else {
            self.active_key = None;
            self.started_at = None;
            self.primed = true;
            return (1.0, false);
        };

        let duration_secs = duration.as_secs_f32();
        if !enabled || duration_secs <= 0.0 {
            self.active_key = Some(k.to_string());
            self.started_at = None;
            self.primed = true;
            return (1.0, false);
        }

        if self.active_key.as_deref() != Some(k) {
            let had_prev = self.active_key.is_some();
            self.active_key = Some(k.to_string());
            if had_prev || animate_on_first_seen {
                self.started_at = Some(Instant::now());
                self.primed = false;
                return (0.0, true);
            }
        }

        let Some(mut since) = self.started_at else {
            return (1.0, false);
        };

        prime_start_time(&mut since, &mut self.primed);
        self.started_at = Some(since);

        let raw_t = (since.elapsed().as_secs_f32() / duration_secs).clamp(0.0, 1.0);
        if raw_t >= 1.0 {
            self.started_at = None;
            (1.0, false)
        } else {
            (ease_out_cubic(raw_t), true)
        }
    }

    /// Staggered progress `[0.0, 1.0]` for child `index` out of `total` given overall `progress`.
    #[inline]
    pub fn staggered(progress: f32, index: usize, total: usize) -> f32 {
        if progress >= 0.999 || total <= 1 {
            return 1.0;
        }
        let span = 0.36;
        let delay = span * (index as f32 / (total.saturating_sub(1)) as f32);
        let local = ((progress - delay) / (1.0 - span)).clamp(0.0, 1.0);
        ease_out_cubic(local)
    }
}

/// Interruptible multi-channel color transition keyed by `ElementId`.
pub fn animated_colors<const N: usize>(
    id: impl Into<ElementId>,
    targets: [Hsla; N],
    duration: Duration,
    easing: fn(f32) -> f32,
    builder: impl Fn([Hsla; N]) -> AnyElement + 'static,
) -> ColorTransitionElement<N> {
    ColorTransitionElement {
        id: id.into(),
        targets,
        duration,
        easing,
        builder: Box::new(builder),
    }
}

struct ColorTransitionState<const N: usize> {
    from: [Hsla; N],
    to: [Hsla; N],
    current: [Hsla; N],
    start: Instant,
    primed: bool,
}

pub struct ColorTransitionElement<const N: usize> {
    id: ElementId,
    targets: [Hsla; N],
    duration: Duration,
    easing: fn(f32) -> f32,
    builder: Box<dyn Fn([Hsla; N]) -> AnyElement + 'static>,
}

impl<const N: usize> IntoElement for ColorTransitionElement<N> {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl<const N: usize> Element for ColorTransitionElement<N> {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reduced = is_reduced(cx);
        let colors = window.with_element_state(global_id.unwrap(), |state, window| {
            let mut state = state.unwrap_or_else(|| ColorTransitionState {
                from: self.targets,
                to: self.targets,
                current: self.targets,
                start: Instant::now(),
                primed: true,
            });

            if reduced || self.duration.is_zero() {
                state.from = self.targets;
                state.to = self.targets;
                state.current = self.targets;
                state.primed = true;
                return (self.targets, state);
            }

            if state.to != self.targets {
                state.from = state.current;
                state.to = self.targets;
                state.start = Instant::now();
                state.primed = false;
                window.request_animation_frame();
                return (state.current, state);
            }

            prime_start_time(&mut state.start, &mut state.primed);

            let raw_t = (state.start.elapsed().as_secs_f32() / self.duration.as_secs_f32())
                .clamp(0.0, 1.0);
            let eased = (self.easing)(raw_t).clamp(0.0, 1.0);
            let mut next = state.current;
            for (idx, item) in next.iter_mut().enumerate() {
                *item = lerp_color(state.from[idx], state.to[idx], eased);
            }
            state.current = next;

            if raw_t < 1.0 && state.from != state.to {
                window.request_animation_frame();
            }

            (next, state)
        });

        let mut element = (self.builder)(colors);
        let layout_id = element.request_layout(window, cx);
        (layout_id, element)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// Interruptible stateful float transition keyed by `ElementId`.
pub fn animated_transition(
    id: impl Into<ElementId>,
    target: f32,
    duration: Duration,
    easing: fn(f32) -> f32,
    builder: impl Fn(f32) -> AnyElement + 'static,
) -> TransitionElement {
    TransitionElement {
        id: id.into(),
        target,
        duration,
        easing,
        builder: Box::new(builder),
    }
}

/// Interruptible boolean state transition (`false` -> `0.0`, `true` -> `1.0`).
pub fn animated_bool(
    id: impl Into<ElementId>,
    active: bool,
    duration: Duration,
    easing: fn(f32) -> f32,
    builder: impl Fn(f32) -> AnyElement + 'static,
) -> TransitionElement {
    animated_transition(
        id,
        if active { 1.0 } else { 0.0 },
        duration,
        easing,
        builder,
    )
}

/// Tactile spring transition (`240ms`, slight ~5% overshoot) for switches and radio dots.
pub fn animated_spring(
    id: impl Into<ElementId>,
    active: bool,
    builder: impl Fn(f32) -> AnyElement + 'static,
) -> TransitionElement {
    animated_bool(id, active, DURATION_SPRING, ease_spring, builder)
}

struct TransitionState {
    from: f32,
    to: f32,
    current: f32,
    start: Instant,
    primed: bool,
}

pub struct TransitionElement {
    id: ElementId,
    target: f32,
    duration: Duration,
    easing: fn(f32) -> f32,
    builder: Box<dyn Fn(f32) -> AnyElement + 'static>,
}

impl IntoElement for TransitionElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TransitionElement {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reduced = is_reduced(cx);
        let value = window.with_element_state(global_id.unwrap(), |state, window| {
            let mut state = state.unwrap_or_else(|| TransitionState {
                from: self.target,
                to: self.target,
                current: self.target,
                start: Instant::now(),
                primed: true,
            });

            if reduced || self.duration.is_zero() {
                state.from = self.target;
                state.to = self.target;
                state.current = self.target;
                state.primed = true;
                return (self.target, state);
            }

            if (state.to - self.target).abs() > 1e-4 {
                state.from = state.current;
                state.to = self.target;
                state.start = Instant::now();
                state.primed = false;
                window.request_animation_frame();
                return (state.current, state);
            }

            prime_start_time(&mut state.start, &mut state.primed);

            let raw_t = (state.start.elapsed().as_secs_f32() / self.duration.as_secs_f32())
                .clamp(0.0, 1.0);
            let eased = (self.easing)(raw_t);
            let current = state.from + (state.to - state.from) * eased;
            state.current = current;

            if raw_t < 1.0 && (state.to - state.from).abs() > 1e-4 {
                window.request_animation_frame();
            }

            (current, state)
        });

        let mut element = (self.builder)(value);
        let layout_id = element.request_layout(window, cx);
        (layout_id, element)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// Mount/keyed entrance animation (`0.0 -> 1.0`).
pub fn animated_enter(
    id: impl Into<ElementId>,
    duration: Duration,
    easing: fn(f32) -> f32,
    builder: impl Fn(f32) -> AnyElement + 'static,
) -> EnterElement {
    EnterElement {
        id: id.into(),
        duration,
        easing,
        builder: Box::new(builder),
    }
}

struct EnterState {
    start: Instant,
    primed: bool,
}

pub struct EnterElement {
    id: ElementId,
    duration: Duration,
    easing: fn(f32) -> f32,
    builder: Box<dyn Fn(f32) -> AnyElement + 'static>,
}

impl IntoElement for EnterElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for EnterElement {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reduced = is_reduced(cx);
        let delta = window.with_element_state(global_id.unwrap(), |state, window| {
            let mut is_mount = false;
            let mut state = state.unwrap_or_else(|| {
                is_mount = true;
                EnterState {
                    start: Instant::now(),
                    primed: false,
                }
            });
            if reduced || self.duration.is_zero() {
                state.primed = true;
                return (1.0, state);
            }
            if is_mount {
                window.request_animation_frame();
                return (0.0, state);
            }
            prime_start_time(&mut state.start, &mut state.primed);
            let raw_t = (state.start.elapsed().as_secs_f32() / self.duration.as_secs_f32())
                .clamp(0.0, 1.0);
            if raw_t < 1.0 {
                window.request_animation_frame();
            }
            ((self.easing)(raw_t).clamp(0.0, 1.0), state)
        });

        let mut element = (self.builder)(delta);
        let layout_id = element.request_layout(window, cx);
        (layout_id, element)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// Overlay presence transition: smoothly animates both opening (`0 -> 1`) and
/// non-blocking closing (`1 -> 0`) without dropping state or blocking pointer clicks on exit.
pub fn animated_presence(
    id: impl Into<ElementId>,
    open: bool,
    enter_duration: Duration,
    exit_duration: Duration,
    builder: impl Fn(f32, bool) -> AnyElement + 'static,
) -> PresenceElement {
    animated_presence_with_cx(
        id,
        open,
        enter_duration,
        exit_duration,
        move |progress, is_open, _window, _cx| builder(progress, is_open),
    )
}

/// Overlay presence transition variant passing `(&mut Window, &mut App)` to `builder`.
pub fn animated_presence_with_cx(
    id: impl Into<ElementId>,
    open: bool,
    enter_duration: Duration,
    exit_duration: Duration,
    builder: impl Fn(f32, bool, &mut Window, &mut App) -> AnyElement + 'static,
) -> PresenceElement {
    PresenceElement {
        id: id.into(),
        open,
        enter_duration,
        exit_duration,
        active_tracker: None,
        builder: Box::new(builder),
    }
}

struct PresenceState {
    from: f32,
    to: f32,
    current: f32,
    start: Instant,
    primed: bool,
}

type PresenceBuilder = Box<dyn Fn(f32, bool, &mut Window, &mut App) -> AnyElement + 'static>;

pub struct PresenceElement {
    id: ElementId,
    open: bool,
    enter_duration: Duration,
    exit_duration: Duration,
    active_tracker: Option<Rc<Cell<bool>>>,
    builder: PresenceBuilder,
}

impl PresenceElement {
    /// Tracks whether this presence element is still visible or animating out.
    pub fn track_active(mut self, tracker: Rc<Cell<bool>>) -> Self {
        self.active_tracker = Some(tracker);
        self
    }
}

impl IntoElement for PresenceElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for PresenceElement {
    type RequestLayoutState = Option<AnyElement>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reduced = is_reduced(cx);
        let target = if self.open { 1.0 } else { 0.0 };
        let progress = window.with_element_state(global_id.unwrap(), |state, window| {
            let mut state = state.unwrap_or_else(|| PresenceState {
                from: 0.0,
                to: 0.0,
                current: 0.0,
                start: Instant::now(),
                primed: true,
            });

            if reduced {
                state.from = target;
                state.to = target;
                state.current = target;
                state.primed = true;
                return (target, state);
            }

            if (state.to - target).abs() > 1e-4 {
                state.from = state.current;
                state.to = target;
                state.start = Instant::now();
                state.primed = false;
                window.request_animation_frame();
                return (state.current, state);
            }

            prime_start_time(&mut state.start, &mut state.primed);

            let duration = if self.open {
                self.enter_duration
            } else {
                self.exit_duration
            };

            let raw_t = if duration.is_zero() {
                1.0
            } else {
                (state.start.elapsed().as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0)
            };
            let eased = ease_out_cubic(raw_t);
            let current = state.from + (state.to - state.from) * eased;
            state.current = current;

            if raw_t < 1.0 && (state.to - state.from).abs() > 1e-4 {
                window.request_animation_frame();
            }

            (current, state)
        });

        let active = self.open || progress > 0.001;
        if let Some(tracker) = &self.active_tracker {
            tracker.set(active);
        }

        if !active {
            let layout_id = window.request_layout(Style::default(), [], cx);
            return (layout_id, None);
        }

        let mut element = (self.builder)(progress, self.open, window, cx);
        let layout_id = element.request_layout(window, cx);
        (layout_id, Some(element))
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(element) = element {
            element.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(element) = element {
            element.paint(window, cx);
        }
    }
}

/// Smooth measured natural-height + opacity accordion collapse/expand container.
pub fn animated_collapse(
    id: impl Into<ElementId>,
    open: bool,
    duration: Duration,
    child: impl IntoElement,
) -> CollapseElement {
    CollapseElement {
        id: id.into(),
        open,
        duration,
        child: Some(child.into_any_element()),
    }
}

struct CollapseState {
    from: f32,
    to: f32,
    current: f32,
    start: Instant,
    primed: bool,
    measured_height: Option<Pixels>,
}

pub struct CollapseElement {
    id: ElementId,
    open: bool,
    duration: Duration,
    child: Option<AnyElement>,
}

pub enum CollapseLayoutState {
    Hidden,
    Full(AnyElement),
    Animating {
        inner: AnyElement,
        inner_layout_id: LayoutId,
    },
}

impl IntoElement for CollapseElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for CollapseElement {
    type RequestLayoutState = CollapseLayoutState;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reduced = is_reduced(cx);
        let target = if self.open { 1.0 } else { 0.0 };
        let (progress, measured_height) =
            window.with_element_state(global_id.unwrap(), |state, window| {
                let mut state = state.unwrap_or_else(|| CollapseState {
                    from: target,
                    to: target,
                    current: target,
                    start: Instant::now(),
                    primed: true,
                    measured_height: None,
                });

                if reduced || self.duration.is_zero() {
                    state.from = target;
                    state.to = target;
                    state.current = target;
                    state.primed = true;
                    let height = state.measured_height;
                    return ((target, height), state);
                }

                if (state.to - target).abs() > 1e-4 {
                    state.from = state.current;
                    state.to = target;
                    state.start = Instant::now();
                    state.primed = false;
                    window.request_animation_frame();
                    let height = state.measured_height;
                    return ((state.current, height), state);
                }

                prime_start_time(&mut state.start, &mut state.primed);

                let raw_t = (state.start.elapsed().as_secs_f32() / self.duration.as_secs_f32())
                    .clamp(0.0, 1.0);
                let eased = if self.open {
                    ease_out_cubic(raw_t)
                } else {
                    ease_in_out_cubic(raw_t)
                };
                let current = state.from + (state.to - state.from) * eased;
                state.current = current;

                if raw_t < 1.0 && (state.to - state.from).abs() > 1e-4 {
                    window.request_animation_frame();
                }

                let height = state.measured_height;
                ((current, height), state)
            });

        let mut child = self.child.take().expect("collapse child already consumed");

        if progress <= 0.001 && !self.open {
            let layout_id = window.request_layout(Style::default(), [], cx);
            return (layout_id, CollapseLayoutState::Hidden);
        }

        if progress >= 0.999 && self.open {
            let layout_id = child.request_layout(window, cx);
            return (layout_id, CollapseLayoutState::Full(child));
        }

        let opacity = (0.25 + 0.75 * progress).clamp(0.0, 1.0);
        let mut inner = div()
            .flex_none()
            .opacity(opacity)
            .child(child)
            .into_any_element();
        let inner_layout_id = inner.request_layout(window, cx);

        let visible_height = measured_height.map(|h| h * progress).unwrap_or(px(0.0));
        let outer_style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            overflow: gpui::Point {
                x: Overflow::Hidden,
                y: Overflow::Hidden,
            },
            size: size(gpui::Length::Auto, visible_height.into()),
            ..Style::default()
        };
        let layout_id = window.request_layout(outer_style, [inner_layout_id], cx);

        (
            layout_id,
            CollapseLayoutState::Animating {
                inner,
                inner_layout_id,
            },
        )
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        match state {
            CollapseLayoutState::Hidden => {}
            CollapseLayoutState::Full(child) => {
                if let Some(global_id) = global_id {
                    window.with_element_state::<CollapseState, _>(global_id, |el_state, _| {
                        let mut el_state = el_state.unwrap_or_else(|| CollapseState {
                            from: 1.0,
                            to: 1.0,
                            current: 1.0,
                            start: Instant::now(),
                            primed: true,
                            measured_height: Some(bounds.size.height),
                        });
                        el_state.measured_height = Some(bounds.size.height);
                        ((), el_state)
                    });
                }
                child.prepaint(window, cx);
            }
            CollapseLayoutState::Animating {
                inner,
                inner_layout_id,
            } => {
                let natural_height = window.layout_bounds(*inner_layout_id).size.height;
                if let Some(global_id) = global_id {
                    window.with_element_state::<CollapseState, _>(global_id, |el_state, window| {
                        let mut el_state = el_state.unwrap_or_else(|| CollapseState {
                            from: 0.0,
                            to: 1.0,
                            current: 0.0,
                            start: Instant::now(),
                            primed: true,
                            measured_height: None,
                        });
                        let was_none = el_state.measured_height.is_none();
                        el_state.measured_height = Some(natural_height);
                        if was_none && natural_height > px(0.0) {
                            window.request_animation_frame();
                        }
                        ((), el_state)
                    });
                }
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    inner.prepaint(window, cx);
                });
            }
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        match state {
            CollapseLayoutState::Hidden => {}
            CollapseLayoutState::Full(child) => child.paint(window, cx),
            CollapseLayoutState::Animating { inner, .. } => {
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    inner.paint(window, cx);
                });
            }
        }
    }
}

/// Smoothly rotating chevron (`0deg` when collapsed, `90deg` when expanded).
pub fn rotating_chevron(
    id: impl Into<ElementId>,
    expanded: bool,
    size_px: f32,
    color: impl Into<Color>,
) -> impl IntoElement {
    let color = color.into().to_hsla();
    animated_bool(
        id,
        expanded,
        DURATION_FAST,
        ease_in_out_cubic,
        move |progress| {
            svg()
                .path(IconName::ChevronRight.path())
                .w(ui_length(size_px))
                .h(ui_length(size_px))
                .flex_none()
                .text_color(color)
                .with_transformation(Transformation::rotate(radians(progress * FRAC_PI_2)))
                .into_any_element()
        },
    )
}

/// Continuous `900ms` spinning SVG icon while `active` is true (e.g. refresh / loading / scanning).
pub fn spinning_icon(
    id: impl Into<ElementId>,
    active: bool,
    path: &'static str,
    size_px: f32,
    color: impl Into<Color>,
) -> SpinningIconElement {
    SpinningIconElement {
        id: id.into(),
        active,
        path,
        size_px,
        color: color.into(),
    }
}

struct SpinningState {
    start: Instant,
}

pub struct SpinningIconElement {
    id: ElementId,
    active: bool,
    path: &'static str,
    size_px: f32,
    color: Color,
}

impl IntoElement for SpinningIconElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for SpinningIconElement {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reduced = is_reduced(cx);
        let angle = window.with_element_state(global_id.unwrap(), |state, window| {
            let mut state = state.unwrap_or_else(|| SpinningState {
                start: Instant::now(),
            });
            if !self.active || reduced {
                state.start = Instant::now();
                return (0.0, state);
            }
            let elapsed = state.start.elapsed().as_secs_f32();
            let cycle = (elapsed / DURATION_SPIN.as_secs_f32()) % 1.0;
            window.request_animation_frame();
            (cycle * 2.0 * PI, state)
        });

        let mut icon = svg()
            .path(self.path)
            .w(ui_length(self.size_px))
            .h(ui_length(self.size_px))
            .flex_none()
            .text_color(self.color.to_hsla())
            .when(angle > 0.0, |el| {
                el.with_transformation(Transformation::rotate(radians(angle)))
            })
            .into_any_element();
        let layout_id = icon.request_layout(window, cx);
        (layout_id, icon)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// Focused-only breathing status indicator dot with soft outer halo when `active` is true.
pub fn pulse_dot(
    id: impl Into<ElementId>,
    color: impl Into<Color>,
    active: bool,
    size_px: f32,
) -> PulseDotElement {
    PulseDotElement {
        id: id.into(),
        color: color.into(),
        active,
        size_px,
    }
}

struct PulseState {
    start: Instant,
}

pub struct PulseDotElement {
    id: ElementId,
    color: Color,
    active: bool,
    size_px: f32,
}

impl IntoElement for PulseDotElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for PulseDotElement {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reduced = is_reduced(cx);
        let focused = window.is_window_active();
        let breath = window.with_element_state(global_id.unwrap(), |state, _window| {
            let state = state.unwrap_or_else(|| PulseState {
                start: Instant::now(),
            });
            if !self.active || reduced || !focused {
                return (None, state);
            }
            let elapsed = state.start.elapsed().as_secs_f32();
            let cycle = (elapsed / DURATION_PULSE.as_secs_f32()).rem_euclid(1.0);
            (Some(breathe(cycle)), state)
        });
        if breath.is_some() {
            schedule_throttled_refresh(window, cx, PULSE_FRAME_INTERVAL);
        }

        let base_opacity = breath.map(|b| 0.52 + 0.48 * b).unwrap_or(1.0);
        let halo_opacity = breath.map(|b| 0.08 + 0.24 * (1.0 - b)).unwrap_or(0.0);
        let halo_size = self.size_px + breath.map(|b| 2.0 + 4.0 * b).unwrap_or(0.0);

        let mut dot = div()
            .w(ui_length(self.size_px))
            .h(ui_length(self.size_px))
            .flex_none()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .when(self.active && !reduced && focused, |container| {
                container.child(
                    div()
                        .absolute()
                        .w(ui_length(halo_size))
                        .h(ui_length(halo_size))
                        .rounded_full()
                        .bg(self.color.alpha(halo_opacity)),
                )
            })
            .child(
                div()
                    .w(ui_length(self.size_px))
                    .h(ui_length(self.size_px))
                    .rounded_full()
                    .bg(self.color.alpha(base_opacity)),
            )
            .into_any_element();

        let layout_id = dot.request_layout(window, cx);
        (layout_id, dot)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// Subtle damped ring wiggle on notification icon when `trigger_id` advances.
pub fn attention_icon(
    id: impl Into<ElementId>,
    trigger_id: u64,
    active: bool,
    path: &'static str,
    size_px: f32,
    color: impl Into<Color>,
) -> AttentionIconElement {
    AttentionIconElement {
        id: id.into(),
        trigger_id,
        active,
        path,
        size_px,
        color: color.into(),
    }
}

struct AttentionState {
    last_trigger: u64,
    start: Option<Instant>,
}

pub struct AttentionIconElement {
    id: ElementId,
    trigger_id: u64,
    active: bool,
    path: &'static str,
    size_px: f32,
    color: Color,
}

impl IntoElement for AttentionIconElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for AttentionIconElement {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reduced = is_reduced(cx);
        let angle = window.with_element_state(global_id.unwrap(), |state, window| {
            let mut state = state.unwrap_or(AttentionState {
                last_trigger: self.trigger_id,
                start: None,
            });
            if reduced || !self.active {
                state.last_trigger = self.trigger_id;
                state.start = None;
                return (0.0, state);
            }
            if self.trigger_id != state.last_trigger {
                state.last_trigger = self.trigger_id;
                if self.trigger_id > 0 {
                    state.start = Some(Instant::now());
                }
            }
            let Some(start) = state.start else {
                return (0.0, state);
            };
            let duration = DURATION_SLOW.as_secs_f32();
            let t = (start.elapsed().as_secs_f32() / duration).clamp(0.0, 1.0);
            if t < 1.0 {
                window.request_animation_frame();
                (damped_pulse(t) * 0.22, state)
            } else {
                state.start = None;
                (0.0, state)
            }
        });

        let mut icon = svg()
            .path(self.path)
            .w(ui_length(self.size_px))
            .h(ui_length(self.size_px))
            .flex_none()
            .text_color(self.color.to_hsla())
            .when(angle.abs() > 1e-4, |el| {
                el.with_transformation(Transformation::rotate(radians(angle)))
            })
            .into_any_element();
        let layout_id = icon.request_layout(window, cx);
        (layout_id, icon)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SegmentedAxis {
    Horizontal,
    Vertical,
}

/// Gliding selection capsule container (`200ms` `DURATION_GLIDE`) supporting both vertical sidebars
/// (with optional `3x18px` glowing left accent bar) and horizontal segmented pill groups.
#[allow(clippy::too_many_arguments)]
pub fn sliding_segmented(
    id: impl Into<ElementId>,
    selected_index: usize,
    axis: SegmentedAxis,
    track_bg: impl Into<Color>,
    track_border: impl Into<Color>,
    track_radius_px: f32,
    pill_bg: impl Into<Color>,
    pill_border: impl Into<Color>,
    pill_radius_px: f32,
    left_accent_bar: Option<Color>,
    full_width: bool,
    padding_px: f32,
    gap_px: f32,
    items: Vec<AnyElement>,
) -> SlidingSegmentedElement {
    SlidingSegmentedElement {
        id: id.into(),
        selected_index,
        axis,
        track_bg: track_bg.into(),
        track_border: track_border.into(),
        track_radius_px,
        pill_bg: pill_bg.into(),
        pill_border: pill_border.into(),
        pill_radius_px,
        left_accent_bar,
        full_width,
        padding_px,
        gap_px,
        items,
    }
}

struct SegmentedState {
    selected_index: usize,
    from_pos: f32,
    from_len: f32,
    to_pos: f32,
    to_len: f32,
    current_pos: f32,
    current_len: f32,
    start: Instant,
    primed: bool,
    initialized: bool,
}

pub struct SlidingSegmentedElement {
    id: ElementId,
    selected_index: usize,
    axis: SegmentedAxis,
    track_bg: Color,
    track_border: Color,
    track_radius_px: f32,
    pill_bg: Color,
    pill_border: Color,
    pill_radius_px: f32,
    left_accent_bar: Option<Color>,
    full_width: bool,
    padding_px: f32,
    gap_px: f32,
    items: Vec<AnyElement>,
}

pub struct SlidingSegmentedLayoutState {
    item_layout_ids: Vec<LayoutId>,
    pill_bounds: Bounds<Pixels>,
}

impl IntoElement for SlidingSegmentedElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for SlidingSegmentedElement {
    type RequestLayoutState = SlidingSegmentedLayoutState;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut item_layout_ids = Vec::with_capacity(self.items.len());
        for item in &mut self.items {
            item_layout_ids.push(item.request_layout(window, cx));
        }

        let mut style = Style {
            display: Display::Flex,
            flex_direction: match self.axis {
                SegmentedAxis::Horizontal => FlexDirection::Row,
                SegmentedAxis::Vertical => FlexDirection::Column,
            },
            align_items: Some(match self.axis {
                SegmentedAxis::Horizontal => AlignItems::Center,
                SegmentedAxis::Vertical => AlignItems::Stretch,
            }),
            padding: Edges::all(ui_length(self.padding_px).into()),
            gap: match self.axis {
                SegmentedAxis::Horizontal => size(ui_length(self.gap_px).into(), px(0.0).into()),
                SegmentedAxis::Vertical => size(px(0.0).into(), ui_length(self.gap_px).into()),
            },
            ..Style::default()
        };
        if self.full_width {
            style.size = size(gpui::relative(1.0).into(), gpui::Length::Auto);
        }

        let layout_id = window.request_layout(style, item_layout_ids.iter().copied(), cx);
        (
            layout_id,
            SlidingSegmentedLayoutState {
                item_layout_ids,
                pill_bounds: Bounds::default(),
            },
        )
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let reduced = is_reduced(cx);
        let selected_bounds = state
            .item_layout_ids
            .get(self.selected_index)
            .map(|layout_id| window.layout_bounds(*layout_id));

        if let (Some(global_id), Some(item_bounds)) = (global_id, selected_bounds) {
            let (target_pos, target_len) = match self.axis {
                SegmentedAxis::Horizontal => (
                    f32::from(item_bounds.origin.x - bounds.origin.x),
                    f32::from(item_bounds.size.width),
                ),
                SegmentedAxis::Vertical => (
                    f32::from(item_bounds.origin.y - bounds.origin.y),
                    f32::from(item_bounds.size.height),
                ),
            };

            let (pos, len) = window.with_element_state(global_id, |el_state, window| {
                let mut el_state = el_state.unwrap_or_else(|| SegmentedState {
                    selected_index: self.selected_index,
                    from_pos: target_pos,
                    from_len: target_len,
                    to_pos: target_pos,
                    to_len: target_len,
                    current_pos: target_pos,
                    current_len: target_len,
                    start: Instant::now(),
                    primed: true,
                    initialized: true,
                });

                if !el_state.initialized || reduced {
                    el_state.selected_index = self.selected_index;
                    el_state.from_pos = target_pos;
                    el_state.from_len = target_len;
                    el_state.to_pos = target_pos;
                    el_state.to_len = target_len;
                    el_state.current_pos = target_pos;
                    el_state.current_len = target_len;
                    el_state.primed = true;
                    el_state.initialized = true;
                    return ((target_pos, target_len), el_state);
                }

                if el_state.selected_index != self.selected_index {
                    el_state.from_pos = el_state.current_pos;
                    el_state.from_len = el_state.current_len;
                    el_state.to_pos = target_pos;
                    el_state.to_len = target_len;
                    el_state.selected_index = self.selected_index;
                    el_state.start = Instant::now();
                    el_state.primed = false;
                    window.request_animation_frame();
                    return ((el_state.from_pos, el_state.from_len), el_state);
                }

                prime_start_time(&mut el_state.start, &mut el_state.primed);

                if (el_state.to_pos - target_pos).abs() > 0.5
                    || (el_state.to_len - target_len).abs() > 0.5
                {
                    el_state.to_pos = target_pos;
                    el_state.to_len = target_len;
                }

                let raw_t = (el_state.start.elapsed().as_secs_f32()
                    / DURATION_GLIDE.as_secs_f32())
                .clamp(0.0, 1.0);
                let eased = ease_out_cubic(raw_t);
                let pos = lerp(el_state.from_pos, el_state.to_pos, eased);
                let len = lerp(el_state.from_len, el_state.to_len, eased);
                el_state.current_pos = pos;
                el_state.current_len = len;

                if raw_t < 1.0
                    && ((el_state.to_pos - el_state.from_pos).abs() > 0.25
                        || (el_state.to_len - el_state.from_len).abs() > 0.25)
                {
                    window.request_animation_frame();
                }

                ((pos, len), el_state)
            });

            state.pill_bounds = match self.axis {
                SegmentedAxis::Horizontal => Bounds::new(
                    point(bounds.origin.x + px(pos), item_bounds.origin.y),
                    size(px(len), item_bounds.size.height),
                ),
                SegmentedAxis::Vertical => Bounds::new(
                    point(item_bounds.origin.x, bounds.origin.y + px(pos)),
                    size(item_bounds.size.width, px(len)),
                ),
            };
        }

        for item in &mut self.items {
            item.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let scale = f32::from(window.rem_size()) / crate::theme::BASE_REM_SIZE;
        if self.track_bg.a > 0.0 || self.track_border.a > 0.0 {
            let bw = if self.track_border.a > 0.0 {
                px(1.0)
            } else {
                px(0.0)
            };
            window.paint_quad(quad(
                bounds,
                Corners::all(px(self.track_radius_px * scale)),
                self.track_bg.to_hsla(),
                Edges::all(bw),
                self.track_border.to_hsla(),
                BorderStyle::Solid,
            ));
        }

        if state.pill_bounds.size.width > px(0.0) && state.pill_bounds.size.height > px(0.0) {
            let pbw = if self.pill_border.a > 0.0 {
                px(1.0)
            } else {
                px(0.0)
            };
            window.paint_quad(quad(
                state.pill_bounds,
                Corners::all(px(self.pill_radius_px * scale)),
                self.pill_bg.to_hsla(),
                Edges::all(pbw),
                self.pill_border.to_hsla(),
                BorderStyle::Solid,
            ));

            if let Some(bar_color) = self.left_accent_bar {
                let bar_h = 18.0 * scale;
                let pill_h = f32::from(state.pill_bounds.size.height);
                let bar_y = state.pill_bounds.origin.y + px(((pill_h - bar_h) * 0.5).max(0.0));
                window.paint_quad(quad(
                    Bounds::new(
                        point(state.pill_bounds.origin.x + px(4.5 * scale), bar_y),
                        size(px(3.0), px(bar_h)),
                    ),
                    Corners::all(px(1.5)),
                    bar_color.to_hsla(),
                    Edges::all(px(0.0)),
                    Color::TRANSPARENT.to_hsla(),
                    BorderStyle::Solid,
                ));
            }
        }

        for item in &mut self.items {
            item.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{HexPaletteSpec, ThemeMode};

    #[test]
    fn easing_curves_settle_cleanly_at_endpoints_and_spring_overshoots() {
        for f in [
            linear,
            ease_in_cubic,
            ease_out_cubic,
            ease_out_quart,
            ease_out_quint,
            ease_in_out_cubic,
            ease_spring,
        ] {
            assert!((f(0.0) - 0.0).abs() < 1e-6);
            assert!((f(1.0) - 1.0).abs() < 1e-6);
        }
        assert!(ease_spring(0.65) > 1.0);
        assert!(ease_spring(0.65) < 1.08);
        assert!((breathe(0.0) - 0.0).abs() < 1e-6);
        assert!((breathe(0.5) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn choreographers_handle_interruption_direction_and_staggering() {
        let dark = ThemePalette::default();
        let light = ThemePalette::from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Light,
            console_bg: 0xf2f2f7,
            panel: 0xecedf4,
            background: 0xf6f6fa,
            surface: 0xfdfdff,
            elevated: 0xffffff,
            input_bg: 0xffffff,
            input_focus_bg: 0xffffff,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0xe1e2ec,
            border: 0xcfd1df,
            border_strong: 0xbac0d2,
            selection: 0xe4defb,
            hover: 0xe7e8f2,
            text: 0x1d1e2b,
            muted: 0x5e6278,
            subtle_text: 0x777c92,
            on_accent: 0xfaf8ff,
            on_danger: 0xffffff,
            accent: 0x5b3cc4,
            accent_hover: 0x6b4bd6,
            accent_active: 0x4a2ea8,
            secondary: 0xe8e9f3,
            secondary_foreground: 0x4a2ea8,
            success: 0x2f7d55,
            success_bright: 0x2f7d55,
            warning: 0xb07228,
            danger: 0xc94a4a,
            danger_hover: 0xb33b3b,
            danger_active: 0x962d2d,
        });
        let mut crossfade = PaletteCrossfade::new(dark);
        assert_eq!(crossfade.step(dark, true), (dark, false));
        let (first_frame, animating) = crossfade.step(light, true);
        assert!(animating);
        assert_eq!(first_frame, dark);
        assert_eq!(crossfade.step(light, false), (light, false));

        let mut page = PageTransition::new(0, DURATION_STANDARD, 14.0);
        assert_eq!(page.step(0, true), (1.0, 0.0, false));
        let (op_fwd, off_fwd, anim_fwd) = page.step(2, true);
        assert!(anim_fwd && op_fwd < 1.0 && off_fwd > 0.0);
        let (_, off_back, anim_back) = page.step(1, true);
        assert!(anim_back && off_back < 0.0);
        assert_eq!(page.step(1, false), (1.0, 0.0, false));

        let mut entrance = KeyedEntrance::default();
        assert_eq!(
            entrance.step(Some("k1"), DURATION_AIRLOCK, true, false),
            (1.0, false)
        );
        let (p_change, anim_change) = entrance.step(Some("k2"), DURATION_AIRLOCK, true, false);
        assert!(anim_change && p_change == 0.0);
        assert!(KeyedEntrance::staggered(0.45, 0, 4) >= KeyedEntrance::staggered(0.45, 3, 4));
        assert_eq!(KeyedEntrance::staggered(1.0, 2, 4), 1.0);
        assert!(parse_reduce_motion_value("1"));
        assert!(parse_reduce_motion_value(" TRUE "));
        assert!(!parse_reduce_motion_value("0"));
        assert!(!parse_reduce_motion_value("false"));
    }
}
