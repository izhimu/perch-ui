//! `perch-ui` — Shared GPUI design tokens, RGBA palette crossfades, interruptible motion
//! engine, vector icon catalog, UTF-16 IME `TextInput`, and frameless desktop components
//! unifying UI/UX across Waldo and Quaker.

#![forbid(unsafe_code)]

pub mod color;
pub mod components;
pub mod icons;
pub mod input;
pub mod motion;
pub mod theme;

pub use color::Color;
pub use gpui;
pub use icons::{IconName, PerchAssets};
pub use input::{InputChanged, InputSubmitted, TextInput};
pub use theme::{
    ActiveTheme, ThemeDefinition, ThemeId, ThemeMode, ThemePalette, default_theme_id,
    set_default_theme, ui_length,
};

/// Initializes `perch-ui` globals (`ActiveTheme`, `MotionSettings`, `FocusVisibility`),
/// registers `initial_theme` as the application's default theme family, installs global
/// `Tab` keystroke focus-ring detection, and binds `TextInput` keyboard shortcuts.
pub fn init(cx: &mut gpui::App, initial_theme: ThemeId) {
    theme::set_default_theme(initial_theme);
    motion::init_throttled_refresh_registry(cx);
    motion::set_reduced(cx, motion::env_reduce_motion());
    motion::install_focus_visibility_tracker(cx);
    theme::set_theme(cx, initial_theme);
    input::bind_text_input_keys(cx);
}
