//! `perch-ui` — Shared GPUI theme abstraction, RGBA palette crossfades, interruptible motion
//! engine, vector icon catalog, UTF-16 IME `TextInput`, cross-platform frameless window shell,
//! and ergonomic desktop components for the Perch Suite.

#![forbid(unsafe_code)]

pub mod color;
pub mod components;
pub mod icons;
pub mod input;
pub mod motion;
pub mod shell;
pub mod theme;

pub use color::Color;
pub use gpui;
pub use icons::{IconName, PerchAssets};
pub use input::{InputChanged, InputSubmitted, TextInput};
pub use theme::{
    ActiveTheme, HexPaletteSpec, PaletteValidationError, ThemeDescriptor, ThemeInfo, ThemeMode,
    ThemePalette, set_theme, set_theme_palette, ui_length, validate_palette,
};

/// Initializes `perch-ui` globals (`ActiveTheme`, `MotionSettings`, `FocusVisibility`,
/// `ThrottledRefreshRegistry`) with an upper-layer [`ThemeDescriptor`] implementation, installs
/// global `Tab` keystroke focus-ring detection, and binds `TextInput` keyboard shortcuts.
pub fn init<T: ThemeDescriptor>(cx: &mut gpui::App, initial_theme: T) {
    init_with_palette(cx, initial_theme.id(), initial_theme.palette());
}

/// Initializes `perch-ui` globals directly from a theme identifier and [`ThemePalette`].
pub fn init_with_palette(
    cx: &mut gpui::App,
    initial_id: impl Into<gpui::SharedString>,
    initial_palette: ThemePalette,
) {
    motion::init_throttled_refresh_registry(cx);
    motion::set_reduced(cx, motion::env_reduce_motion());
    motion::install_focus_visibility_tracker(cx);
    theme::set_theme_palette(cx, initial_id, initial_palette);
    input::bind_text_input_keys(cx);
}
