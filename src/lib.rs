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
pub use theme::{ActiveTheme, ThemeDefinition, ThemeId, ThemeMode, ThemePalette, ui_length};

/// Initializes `perch-ui` globals (`ActiveTheme`, `MotionSettings`, `FocusVisibility`)
/// and binds `TextInput` keyboard shortcuts in a single call at GPUI application startup.
pub fn init(cx: &mut gpui::App, initial_theme: ThemeId) {
    motion::set_reduced(cx, motion::env_reduce_motion());
    motion::set_keyboard_focus_visible(cx, false);
    theme::set_theme(cx, initial_theme);
    input::bind_text_input_keys(cx);
}
