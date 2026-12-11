//! Unified design tokens, `Rems` dynamic layout scaling, and continuous RGBA palette
//! blending across Waldo (Emerald), Quaker (Sapphire), and monotonic-luminance IDE presets.

use std::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
};

use gpui::{App, Global, Rems, rems};
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::color::{Color, palette_color};

pub const BASE_REM_SIZE: f32 = 16.0;

/// Converts a logical pixel dimension (designed at `16px` base rem) into scalable `Rems`.
#[inline]
pub fn ui_length(pixels_at_default_size: f32) -> Rems {
    rems(pixels_at_default_size / BASE_REM_SIZE)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ThemeId {
    #[default]
    WaldoDark,
    WaldoLight,
    QuakerDark,
    QuakerLight,
    IdeaDarcula,
    IdeaLight,
    VscodeDark,
    VscodeLight,
    GithubDark,
    GithubLight,
    OneDark,
    Nord,
}

impl ThemeId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WaldoDark => "waldo-dark",
            Self::WaldoLight => "waldo-light",
            Self::QuakerDark => "quaker-dark",
            Self::QuakerLight => "quaker-light",
            Self::IdeaDarcula => "idea-darcula",
            Self::IdeaLight => "idea-light",
            Self::VscodeDark => "vscode-dark",
            Self::VscodeLight => "vscode-light",
            Self::GithubDark => "github-dark",
            Self::GithubLight => "github-light",
            Self::OneDark => "one-dark",
            Self::Nord => "nord",
        }
    }

    /// Parses a persisted theme identifier, including Quaker's legacy `"default-dark"` / `"default-light"` IDs.
    pub fn from_id(value: &str) -> Option<Self> {
        let normalized = value.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "default-dark" => return Some(Self::QuakerDark),
            "default-light" => return Some(Self::QuakerLight),
            _ => {}
        }
        BUILTIN_THEMES
            .iter()
            .find(|theme| theme.id.as_str() == normalized)
            .map(|theme| theme.id)
    }

    /// Parses a persisted theme identifier, falling back to `fallback` when missing or unrecognized.
    pub fn from_id_or(value: Option<&str>, fallback: Self) -> Self {
        value.and_then(Self::from_id).unwrap_or(fallback)
    }

    /// Returns the paired Light/Dark counterpart, using `app_default`'s family for dark-only themes (`OneDark`, `Nord`).
    pub const fn toggled_mode_pair_for(self, app_default: Self) -> Self {
        let fallback_light = match app_default {
            Self::WaldoDark | Self::WaldoLight => Self::WaldoLight,
            _ => Self::QuakerLight,
        };
        match self {
            Self::WaldoDark => Self::WaldoLight,
            Self::WaldoLight => Self::WaldoDark,
            Self::QuakerDark => Self::QuakerLight,
            Self::QuakerLight => Self::QuakerDark,
            Self::IdeaDarcula => Self::IdeaLight,
            Self::IdeaLight => Self::IdeaDarcula,
            Self::VscodeDark => Self::VscodeLight,
            Self::VscodeLight => Self::VscodeDark,
            Self::GithubDark => Self::GithubLight,
            Self::GithubLight => Self::GithubDark,
            Self::OneDark | Self::Nord => fallback_light,
        }
    }

    /// Returns the paired Light/Dark counterpart within the active application's default theme family.
    pub fn toggled_mode_pair(self) -> Self {
        self.toggled_mode_pair_for(default_theme_id())
    }

    pub const fn index(self) -> usize {
        match self {
            Self::WaldoDark => 0,
            Self::WaldoLight => 1,
            Self::QuakerDark => 2,
            Self::QuakerLight => 3,
            Self::IdeaDarcula => 4,
            Self::IdeaLight => 5,
            Self::VscodeDark => 6,
            Self::VscodeLight => 7,
            Self::GithubDark => 8,
            Self::GithubLight => 9,
            Self::OneDark => 10,
            Self::Nord => 11,
        }
    }

    pub fn definition(self) -> &'static ThemeDefinition {
        &BUILTIN_THEMES[self.index()]
    }

    pub fn palette(self) -> ThemePalette {
        self.definition().palette
    }
}

#[cfg(feature = "serde")]
impl Serialize for ThemeId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for ThemeId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ThemeIdVisitor;

        impl<'de> serde::de::Visitor<'de> for ThemeIdVisitor {
            type Value = ThemeId;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a theme identifier string or null")
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(ThemeId::from_id_or(Some(value), default_theme_id()))
            }

            fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(default_theme_id())
            }

            fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(default_theme_id())
            }

            fn visit_some<D2: Deserializer<'de>>(
                self,
                deserializer: D2,
            ) -> Result<Self::Value, D2::Error> {
                deserializer.deserialize_any(self)
            }
        }

        deserializer.deserialize_any(ThemeIdVisitor)
    }
}

/// Unified semantic palette tokens supporting continuous floating-point RGBA crossfades.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemePalette {
    pub mode: ThemeMode,

    // Monotonic surface elevation ladder
    pub console_bg: Color,
    pub panel: Color,
    pub background: Color,
    pub surface: Color,
    pub elevated: Color,
    pub input_bg: Color,
    pub input_focus_bg: Color,
    pub hero_bg: Color,
    pub hero_border: Color,

    // Borders, selection & overlays
    pub border_subtle: Color,
    pub border: Color,
    pub border_strong: Color,
    pub selection: Color,
    pub hover: Color,
    pub ring: Color,
    pub shadow: Color,
    pub scrim: Color,
    pub tooltip: Color,
    pub tooltip_foreground: Color,

    // Typography
    pub text: Color,
    pub muted: Color,
    pub subtle_text: Color,
    pub white: Color,
    pub on_accent: Color,
    pub on_danger: Color,

    // Brand & status accents
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_active: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    pub success: Color,
    pub success_bright: Color,
    pub warning: Color,
    pub danger: Color,
    pub danger_hover: Color,
    pub danger_active: Color,

    // Standard corner radii (logical px at 16px base rem)
    pub radius_sm: f32,
    pub radius: f32,
    pub radius_lg: f32,
    pub window_radius: f32,
}

#[derive(Clone, Copy, Debug)]
struct HexPaletteSpec {
    mode: ThemeMode,
    console_bg: u32,
    panel: u32,
    background: u32,
    surface: u32,
    elevated: u32,
    input_bg: u32,
    input_focus_bg: u32,
    hero_bg: Option<u32>,
    hero_border: Option<u32>,
    border_subtle: u32,
    border: u32,
    border_strong: u32,
    selection: u32,
    hover: u32,
    text: u32,
    muted: u32,
    subtle_text: u32,
    on_accent: u32,
    on_danger: u32,
    accent: u32,
    accent_hover: u32,
    accent_active: u32,
    secondary: u32,
    secondary_foreground: u32,
    success: u32,
    success_bright: u32,
    warning: u32,
    danger: u32,
    danger_hover: u32,
    danger_active: u32,
}

const fn mix_const(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

const fn from_hex_spec(s: HexPaletteSpec) -> ThemePalette {
    let is_dark = matches!(s.mode, ThemeMode::Dark);
    let background = Color::hex(s.background);
    let surface = Color::hex(s.surface);
    let border = Color::hex(s.border);
    let accent = Color::hex(s.accent);
    let hero_bg = match s.hero_bg {
        Some(hex) => Color::hex(hex),
        None => mix_const(if is_dark { surface } else { background }, accent, 0.065),
    };
    let hero_border = match s.hero_border {
        Some(hex) => Color::hex(hex),
        None => mix_const(border, accent, if is_dark { 0.24 } else { 0.22 }),
    };
    ThemePalette {
        mode: s.mode,
        console_bg: Color::hex(s.console_bg),
        panel: Color::hex(s.panel),
        background,
        surface,
        elevated: Color::hex(s.elevated),
        input_bg: Color::hex(s.input_bg),
        input_focus_bg: Color::hex(s.input_focus_bg),
        hero_bg,
        hero_border,
        border_subtle: Color::hex(s.border_subtle),
        border,
        border_strong: Color::hex(s.border_strong),
        selection: Color::hex(s.selection),
        hover: Color::hex(s.hover),
        ring: Color::hex_alpha(s.accent, if is_dark { 0.36 } else { 0.24 }),
        shadow: Color::hex_alpha(0x000000, if is_dark { 0.22 } else { 0.06 }),
        scrim: Color::hex_alpha(if is_dark { 0x000000 } else { 0x131c18 }, if is_dark { 0.66 } else { 0.42 }),
        tooltip: Color::hex(s.elevated),
        tooltip_foreground: Color::hex(s.text),
        text: Color::hex(s.text),
        muted: Color::hex(s.muted),
        subtle_text: Color::hex(s.subtle_text),
        white: Color::WHITE,
        on_accent: Color::hex(s.on_accent),
        on_danger: Color::hex(s.on_danger),
        accent: Color::hex(s.accent),
        accent_hover: Color::hex(s.accent_hover),
        accent_active: Color::hex(s.accent_active),
        secondary: Color::hex(s.secondary),
        secondary_foreground: Color::hex(s.secondary_foreground),
        success: Color::hex(s.success),
        success_bright: Color::hex(s.success_bright),
        warning: Color::hex(s.warning),
        danger: Color::hex(s.danger),
        danger_hover: Color::hex(s.danger_hover),
        danger_active: Color::hex(s.danger_active),
        radius_sm: 7.0,
        radius: 9.0,
        radius_lg: 15.0,
        window_radius: 14.0,
    }
}

impl ThemePalette {
    #[inline]
    pub fn is_dark(&self) -> bool {
        matches!(self.mode, ThemeMode::Dark)
    }

    /// Continuous `[0.0, 1.0]` Light (`0.0`) -> Dark (`1.0`) factor derived from background luminance,
    /// allowing custom `(light, dark)` color pairs to interpolate seamlessly during `240ms` crossfades.
    #[inline]
    pub fn dark_t(&self) -> f32 {
        let luma = 0.2126 * self.background.r + 0.7152 * self.background.g + 0.0722 * self.background.b;
        ((0.96 - luma) / (0.96 - 0.11)).clamp(0.0, 1.0)
    }

    /// Interpolates a custom `(light, dark)` color pair in lockstep with the palette's luminance.
    #[inline]
    pub fn theme_color(&self, light: Color, dark: Color) -> Color {
        palette_color(self.dark_t(), light, dark)
    }

    /// Returns `(hero_bg, hero_border)` for Hero cards.
    #[inline]
    pub fn hero_colors(&self) -> (Color, Color) {
        (self.hero_bg, self.hero_border)
    }

    /// Returns `(pill_bg, pill_border, pill_bar, active_icon)` for sidebar navigation capsules.
    #[inline]
    pub fn nav_capsule_colors(&self) -> (Color, Color, Color, Color) {
        let dt = self.dark_t();
        let pill_bg = self.panel.mix(self.accent, 0.12 + 0.04 * dt);
        let pill_border = self.border.mix(self.accent, 0.34 + 0.04 * dt);
        let active_icon = self.accent.mix(Color::WHITE, 0.22 * dt);
        (pill_bg, pill_border, self.accent, active_icon)
    }

    /// Returns `(track_bg, track_border, active_bg, active_border)` for gliding segmented pill groups.
    #[inline]
    pub fn segmented_pill_colors(&self) -> (Color, Color, Color, Color) {
        let dt = self.dark_t();
        let track_bg = self.panel.mix(self.console_bg, 0.45 * dt);
        let active_bg = self.elevated.mix(self.accent, 0.09 + 0.07 * dt);
        let active_border = self.border.mix(self.accent, 0.30 + 0.04 * dt);
        (track_bg, self.border_subtle, active_bg, active_border)
    }

    /// Smoothly blends all semantic palette tokens between `self` (`0.0`) and `other` (`1.0`).
    pub fn blend(&self, other: &Self, t: f32) -> Self {
        if t <= 0.0005 {
            return *self;
        }
        if t >= 0.9995 {
            return *other;
        }
        let t = t.clamp(0.0, 1.0);
        let lerp_f = |a: f32, b: f32| a + (b - a) * t;
        Self {
            mode: if t >= 0.5 { other.mode } else { self.mode },
            console_bg: self.console_bg.mix(other.console_bg, t),
            panel: self.panel.mix(other.panel, t),
            background: self.background.mix(other.background, t),
            surface: self.surface.mix(other.surface, t),
            elevated: self.elevated.mix(other.elevated, t),
            input_bg: self.input_bg.mix(other.input_bg, t),
            input_focus_bg: self.input_focus_bg.mix(other.input_focus_bg, t),
            hero_bg: self.hero_bg.mix(other.hero_bg, t),
            hero_border: self.hero_border.mix(other.hero_border, t),
            border_subtle: self.border_subtle.mix(other.border_subtle, t),
            border: self.border.mix(other.border, t),
            border_strong: self.border_strong.mix(other.border_strong, t),
            selection: self.selection.mix(other.selection, t),
            hover: self.hover.mix(other.hover, t),
            ring: self.ring.mix(other.ring, t),
            shadow: self.shadow.mix(other.shadow, t),
            scrim: self.scrim.mix(other.scrim, t),
            tooltip: self.tooltip.mix(other.tooltip, t),
            tooltip_foreground: self.tooltip_foreground.mix(other.tooltip_foreground, t),
            text: self.text.mix(other.text, t),
            muted: self.muted.mix(other.muted, t),
            subtle_text: self.subtle_text.mix(other.subtle_text, t),
            white: self.white.mix(other.white, t),
            on_accent: self.on_accent.mix(other.on_accent, t),
            on_danger: self.on_danger.mix(other.on_danger, t),
            accent: self.accent.mix(other.accent, t),
            accent_hover: self.accent_hover.mix(other.accent_hover, t),
            accent_active: self.accent_active.mix(other.accent_active, t),
            secondary: self.secondary.mix(other.secondary, t),
            secondary_foreground: self.secondary_foreground.mix(other.secondary_foreground, t),
            success: self.success.mix(other.success, t),
            success_bright: self.success_bright.mix(other.success_bright, t),
            warning: self.warning.mix(other.warning, t),
            danger: self.danger.mix(other.danger, t),
            danger_hover: self.danger_hover.mix(other.danger_hover, t),
            danger_active: self.danger_active.mix(other.danger_active, t),
            radius_sm: lerp_f(self.radius_sm, other.radius_sm),
            radius: lerp_f(self.radius, other.radius),
            radius_lg: lerp_f(self.radius_lg, other.radius_lg),
            window_radius: lerp_f(self.window_radius, other.window_radius),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeDefinition {
    pub id: ThemeId,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub palette: ThemePalette,
}

/// GPUI global storing both the target `ThemeId` and the live (potentially mid-crossfade) `ThemePalette`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActiveTheme {
    pub id: ThemeId,
    pub palette: ThemePalette,
}

impl Default for ActiveTheme {
    fn default() -> Self {
        let id = ThemeId::default();
        Self {
            id,
            palette: id.palette(),
        }
    }
}

impl Global for ActiveTheme {}

pub const BUILTIN_THEMES: [ThemeDefinition; 12] = [
    ThemeDefinition {
        id: ThemeId::WaldoDark,
        name: "Waldo Emerald Dark",
        subtitle: "Waldo · 翡翠深色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Dark,
            console_bg: 0x0f1519,
            panel: 0x131a1f,
            background: 0x171f24,
            surface: 0x1c252c,
            elevated: 0x222d35,
            input_bg: 0x141c22,
            input_focus_bg: 0x12191f,
            hero_bg: Some(0x1a2626),
            hero_border: Some(0x293c3c),
            border_subtle: 0x202a31,
            border: 0x26313a,
            border_strong: 0x34434e,
            selection: 0x1d3b33,
            hover: 0x222d35,
            text: 0xecf2f4,
            muted: 0x8ea0aa,
            subtle_text: 0x6c7e88,
            on_accent: 0x0b281e,
            on_danger: 0x240909,
            accent: 0x78ddb9,
            accent_hover: 0x8ee5c6,
            accent_active: 0x61cba6,
            secondary: 0x202a32,
            secondary_foreground: 0xcbd7dd,
            success: 0x4cc998,
            success_bright: 0x57d6a6,
            warning: 0xe8a64b,
            danger: 0xef6b6b,
            danger_hover: 0xdc5252,
            danger_active: 0xb93c3c,
        }),
    },
    ThemeDefinition {
        id: ThemeId::WaldoLight,
        name: "Waldo Emerald Light",
        subtitle: "Waldo · 森林浅色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Light,
            console_bg: 0xf1f3ed,
            panel: 0xecefe7,
            background: 0xf6f7f2,
            surface: 0xfdfdfa,
            elevated: 0xffffff,
            input_bg: 0xf8f9f5,
            input_focus_bg: 0xffffff,
            hero_bg: Some(0xe3ede1),
            hero_border: Some(0xd0dfcd),
            border_subtle: 0xe2e6dd,
            border: 0xd6ddd0,
            border_strong: 0xc5cfc0,
            selection: 0xdcead9,
            hover: 0xe7ece2,
            text: 0x1e2821,
            muted: 0x5d6b5f,
            subtle_text: 0x727f73,
            on_accent: 0xf5faf4,
            on_danger: 0xffffff,
            accent: 0x2f583b,
            accent_hover: 0x3b6b49,
            accent_active: 0x24462e,
            secondary: 0xe7ece3,
            secondary_foreground: 0x2c5236,
            success: 0x2f7d55,
            success_bright: 0x2f7d55,
            warning: 0xb87d3b,
            danger: 0xc94f4f,
            danger_hover: 0xb91c1c,
            danger_active: 0x991b1b,
        }),
    },
    ThemeDefinition {
        id: ThemeId::QuakerDark,
        name: "Quaker Sapphire Dark",
        subtitle: "Quaker · 蓝宝石深色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Dark,
            console_bg: 0x10161c,
            panel: 0x131920,
            background: 0x171f26,
            surface: 0x1b252e,
            elevated: 0x222e39,
            input_bg: 0x121820,
            input_focus_bg: 0x18212b,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0x232f3a,
            border: 0x2b3947,
            border_strong: 0x38495a,
            selection: 0x1c3249,
            hover: 0x222e39,
            text: 0xecf2f6,
            muted: 0x8fa1ae,
            subtle_text: 0x677987,
            on_accent: 0x081c33,
            on_danger: 0x240909,
            accent: 0x6eb2ff,
            accent_hover: 0x86c0ff,
            accent_active: 0x549ef2,
            secondary: 0x1e2934,
            secondary_foreground: 0xcdd8e1,
            success: 0x4cc998,
            success_bright: 0x57d6a6,
            warning: 0xe8a64b,
            danger: 0xef6b6b,
            danger_hover: 0xdc5252,
            danger_active: 0xbf3f3f,
        }),
    },
    ThemeDefinition {
        id: ThemeId::QuakerLight,
        name: "Quaker Sapphire Light",
        subtitle: "Quaker · 蓝宝石浅色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Light,
            console_bg: 0xf1f4f7,
            panel: 0xebeff2,
            background: 0xf5f7f9,
            surface: 0xfdfefe,
            elevated: 0xffffff,
            input_bg: 0xffffff,
            input_focus_bg: 0xffffff,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0xdde3ea,
            border: 0xc9d2dd,
            border_strong: 0xb6c2d0,
            selection: 0xdbe7fa,
            hover: 0xe6ecf2,
            text: 0x1b242e,
            muted: 0x5b6a79,
            subtle_text: 0x768594,
            on_accent: 0xf5f9ff,
            on_danger: 0xffffff,
            accent: 0x28559e,
            accent_hover: 0x3366b8,
            accent_active: 0x1e4482,
            secondary: 0xe6ecf2,
            secondary_foreground: 0x224885,
            success: 0x2f7d55,
            success_bright: 0x2f7d55,
            warning: 0xb07228,
            danger: 0xc94a4a,
            danger_hover: 0xb33b3b,
            danger_active: 0x962d2d,
        }),
    },
    ThemeDefinition {
        id: ThemeId::IdeaDarcula,
        name: "IDEA Darcula",
        subtitle: "JetBrains New UI · 深色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Dark,
            console_bg: 0x16181c,
            panel: 0x1b1d21,
            background: 0x1e1f22,
            surface: 0x26282d,
            elevated: 0x30333a,
            input_bg: 0x191b1f,
            input_focus_bg: 0x212328,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0x2b2e34,
            border: 0x383b42,
            border_strong: 0x464a54,
            selection: 0x233554,
            hover: 0x30333a,
            text: 0xdfe1e5,
            muted: 0x9da1ab,
            subtle_text: 0x727782,
            on_accent: 0x091326,
            on_danger: 0x240a0d,
            accent: 0x548af7,
            accent_hover: 0x6b9bfa,
            accent_active: 0x3f78eb,
            secondary: 0x282b31,
            secondary_foreground: 0xcfd2d9,
            success: 0x4ca965,
            success_bright: 0x66c27d,
            warning: 0xe5a94c,
            danger: 0xf06870,
            danger_hover: 0xf57f86,
            danger_active: 0xd94e57,
        }),
    },
    ThemeDefinition {
        id: ThemeId::IdeaLight,
        name: "IDEA Light",
        subtitle: "JetBrains New UI · 浅色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Light,
            console_bg: 0xf2f4f8,
            panel: 0xebedf2,
            background: 0xf7f8fa,
            surface: 0xffffff,
            elevated: 0xffffff,
            input_bg: 0xffffff,
            input_focus_bg: 0xffffff,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0xe1e4ec,
            border: 0xcbd0dc,
            border_strong: 0xb7becd,
            selection: 0xd8e4ff,
            hover: 0xe6e9f0,
            text: 0x1e1f22,
            muted: 0x5a5f6e,
            subtle_text: 0x7a808f,
            on_accent: 0xffffff,
            on_danger: 0xffffff,
            accent: 0x3574f0,
            accent_hover: 0x2662dc,
            accent_active: 0x1d52bf,
            secondary: 0xe6e9f0,
            secondary_foreground: 0x2756b8,
            success: 0x268544,
            success_bright: 0x268544,
            warning: 0xb86e11,
            danger: 0xd63646,
            danger_hover: 0xbd2837,
            danger_active: 0xa11e2b,
        }),
    },
    ThemeDefinition {
        id: ThemeId::VscodeDark,
        name: "VS Code Dark+",
        subtitle: "VS Code · 深色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Dark,
            console_bg: 0x141416,
            panel: 0x18181a,
            background: 0x1e1e20,
            surface: 0x252528,
            elevated: 0x2e2f33,
            input_bg: 0x171719,
            input_focus_bg: 0x1f1f22,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0x2a2a2e,
            border: 0x3a3a3f,
            border_strong: 0x4a4a50,
            selection: 0x163a5f,
            hover: 0x2e2f33,
            text: 0xdcdce0,
            muted: 0x9d9da6,
            subtle_text: 0x72747d,
            on_accent: 0x07192e,
            on_danger: 0x240909,
            accent: 0x3794ff,
            accent_hover: 0x52a3ff,
            accent_active: 0x2280eb,
            secondary: 0x27272b,
            secondary_foreground: 0xceced4,
            success: 0x4fa85a,
            success_bright: 0x63c06f,
            warning: 0xd9a838,
            danger: 0xf15b5b,
            danger_hover: 0xf57373,
            danger_active: 0xd94343,
        }),
    },
    ThemeDefinition {
        id: ThemeId::VscodeLight,
        name: "VS Code Light+",
        subtitle: "VS Code · 浅色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Light,
            console_bg: 0xf3f3f6,
            panel: 0xededf0,
            background: 0xf7f7f9,
            surface: 0xffffff,
            elevated: 0xffffff,
            input_bg: 0xffffff,
            input_focus_bg: 0xffffff,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0xe2e2e6,
            border: 0xceced4,
            border_strong: 0xbabac2,
            selection: 0xd6ebff,
            hover: 0xe8e8ed,
            text: 0x242429,
            muted: 0x5f5f69,
            subtle_text: 0x82828c,
            on_accent: 0xffffff,
            on_danger: 0xffffff,
            accent: 0x005fb8,
            accent_hover: 0x004c94,
            accent_active: 0x003c75,
            secondary: 0xe8e8ed,
            secondary_foreground: 0x004c94,
            success: 0x2e7d32,
            success_bright: 0x2e7d32,
            warning: 0xb57d05,
            danger: 0xc93232,
            danger_hover: 0xb02525,
            danger_active: 0x941c1c,
        }),
    },
    ThemeDefinition {
        id: ThemeId::GithubDark,
        name: "GitHub Dark",
        subtitle: "GitHub · 深色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Dark,
            console_bg: 0x090d12,
            panel: 0x0d1117,
            background: 0x11161d,
            surface: 0x161c24,
            elevated: 0x1e2530,
            input_bg: 0x0d1117,
            input_focus_bg: 0x141a22,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0x212832,
            border: 0x303843,
            border_strong: 0x414b59,
            selection: 0x1b3659,
            hover: 0x1e2530,
            text: 0xe6edf3,
            muted: 0x8b949e,
            subtle_text: 0x6e7681,
            on_accent: 0x08192e,
            on_danger: 0x260807,
            accent: 0x58a6ff,
            accent_hover: 0x79b8ff,
            accent_active: 0x3d91f2,
            secondary: 0x19202a,
            secondary_foreground: 0xc9d1d9,
            success: 0x2ea043,
            success_bright: 0x3fb950,
            warning: 0xd29922,
            danger: 0xf85149,
            danger_hover: 0xff6a63,
            danger_active: 0xda3633,
        }),
    },
    ThemeDefinition {
        id: ThemeId::GithubLight,
        name: "GitHub Light",
        subtitle: "GitHub · 浅色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Light,
            console_bg: 0xf3f5f8,
            panel: 0xeef1f4,
            background: 0xf6f8fa,
            surface: 0xffffff,
            elevated: 0xffffff,
            input_bg: 0xffffff,
            input_focus_bg: 0xffffff,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0xe1e6eb,
            border: 0xd0d7de,
            border_strong: 0xbac3cc,
            selection: 0xddf4ff,
            hover: 0xe8edf2,
            text: 0x1f2328,
            muted: 0x59636e,
            subtle_text: 0x79828e,
            on_accent: 0xffffff,
            on_danger: 0xffffff,
            accent: 0x0969da,
            accent_hover: 0x0550ae,
            accent_active: 0x033d8b,
            secondary: 0xe8edf2,
            secondary_foreground: 0x0550ae,
            success: 0x1a7f37,
            success_bright: 0x1a7f37,
            warning: 0x9a6700,
            danger: 0xcf222e,
            danger_hover: 0xa40e26,
            danger_active: 0x82071e,
        }),
    },
    ThemeDefinition {
        id: ThemeId::OneDark,
        name: "One Dark Pro",
        subtitle: "Atom / VS Code · 深色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Dark,
            console_bg: 0x181b20,
            panel: 0x1d2026,
            background: 0x21252b,
            surface: 0x282c34,
            elevated: 0x313640,
            input_bg: 0x1b1e24,
            input_focus_bg: 0x23272f,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0x2d323c,
            border: 0x3b414d,
            border_strong: 0x4b5261,
            selection: 0x273a59,
            hover: 0x313640,
            text: 0xd7dae0,
            muted: 0x9198a6,
            subtle_text: 0x6b727f,
            on_accent: 0x091c2b,
            on_danger: 0x240c0e,
            accent: 0x61afef,
            accent_hover: 0x78bcf2,
            accent_active: 0x4a9ee3,
            secondary: 0x2a2f38,
            secondary_foreground: 0xc8ccd4,
            success: 0x689d6a,
            success_bright: 0x8ec07c,
            warning: 0xe0a96d,
            danger: 0xe06c75,
            danger_hover: 0xe8838b,
            danger_active: 0xc9555e,
        }),
    },
    ThemeDefinition {
        id: ThemeId::Nord,
        name: "Nord",
        subtitle: "Arctic · 深色",
        palette: from_hex_spec(HexPaletteSpec {
            mode: ThemeMode::Dark,
            console_bg: 0x1f242d,
            panel: 0x242933,
            background: 0x292f3a,
            surface: 0x303744,
            elevated: 0x3b4353,
            input_bg: 0x222730,
            input_focus_bg: 0x2b313d,
            hero_bg: None,
            hero_border: None,
            border_subtle: 0x363e4d,
            border: 0x454f62,
            border_strong: 0x546078,
            selection: 0x354a66,
            hover: 0x3b4353,
            text: 0xeceff4,
            muted: 0xa5b1c2,
            subtle_text: 0x7e8ba3,
            on_accent: 0x0e2026,
            on_danger: 0x240c0f,
            accent: 0x88c0d0,
            accent_hover: 0x9accd9,
            accent_active: 0x71b0c2,
            secondary: 0x323947,
            secondary_foreground: 0xd8dee9,
            success: 0x78a16b,
            success_bright: 0xa3be8c,
            warning: 0xebcb8b,
            danger: 0xd06f79,
            danger_hover: 0xdc858e,
            danger_active: 0xba5963,
        }),
    },
];

static DEFAULT_THEME_INDEX: AtomicUsize = AtomicUsize::new(0);
static ACTIVE_THEME_INDEX: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static BLENDED_PALETTE: Cell<Option<ThemePalette>> = const { Cell::new(None) };
}

pub fn all_themes() -> &'static [ThemeDefinition] {
    &BUILTIN_THEMES
}

/// Registers the application's default `ThemeId` (used for config fallback and dark-only theme toggles).
pub fn set_default_theme(id: ThemeId) {
    DEFAULT_THEME_INDEX.store(id.index(), Ordering::Relaxed);
}

/// Returns the application's registered default `ThemeId`.
#[inline]
pub fn default_theme_id() -> ThemeId {
    let idx = DEFAULT_THEME_INDEX.load(Ordering::Relaxed);
    BUILTIN_THEMES.get(idx).unwrap_or(&BUILTIN_THEMES[0]).id
}

pub fn current_theme() -> &'static ThemeDefinition {
    let idx = ACTIVE_THEME_INDEX.load(Ordering::Relaxed);
    BUILTIN_THEMES.get(idx).unwrap_or(&BUILTIN_THEMES[0])
}

/// Returns the active `ThemePalette` from GPUI `App` context (falling back to thread-local state).
#[inline]
pub fn active_palette(cx: &App) -> ThemePalette {
    cx.try_global::<ActiveTheme>()
        .map(|g| g.palette)
        .unwrap_or_else(palette)
}

/// Returns the active `ThemeId` from GPUI `App` context.
#[inline]
pub fn active_theme_id(cx: &App) -> ThemeId {
    cx.try_global::<ActiveTheme>()
        .map(|g| g.id)
        .unwrap_or_else(|| current_theme().id)
}

/// Thread-local active (or mid-crossfade interpolated) `ThemePalette` for free helper functions.
#[inline]
pub fn palette() -> ThemePalette {
    BLENDED_PALETTE
        .with(|cell| cell.get())
        .unwrap_or_else(|| current_theme().palette)
}

/// Clears any thread-local mid-crossfade palette and snaps the static active theme index to `id`.
pub fn reset_theme_state(id: ThemeId) -> ThemePalette {
    ACTIVE_THEME_INDEX.store(id.index(), Ordering::Relaxed);
    BLENDED_PALETTE.with(|cell| cell.set(None));
    id.palette()
}

/// Sets the target `ThemeId`, clears any stale mid-crossfade `BLENDED_PALETTE`, and updates GPUI's `ActiveTheme` global.
pub fn set_theme(cx: &mut App, id: ThemeId) {
    let pal = reset_theme_state(id);
    cx.set_global(ActiveTheme { id, palette: pal });
}

/// Updates the interpolated `ThemePalette` during a `240ms` theme crossfade, notifying observers.
pub fn set_blended_palette(cx: &mut App, blended: Option<ThemePalette>) {
    BLENDED_PALETTE.with(|cell| cell.set(blended));
    let id = active_theme_id(cx);
    let next_palette = blended.unwrap_or_else(|| id.palette());
    let should_update = cx
        .try_global::<ActiveTheme>()
        .is_none_or(|g| g.palette != next_palette || g.id != id);
    if should_update {
        cx.set_global(ActiveTheme {
            id,
            palette: next_palette,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relative_luminance(c: Color) -> f64 {
        fn channel(v: f32) -> f64 {
            let v = f64::from(v.clamp(0.0, 1.0));
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
    }

    fn contrast_ratio(a: Color, b: Color) -> f64 {
        let la = relative_luminance(a);
        let lb = relative_luminance(b);
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn theme_ids_roundtrip_and_support_legacy_aliases_and_app_defaults() {
        let mut ids = std::collections::HashSet::new();
        for theme in all_themes() {
            assert!(ids.insert(theme.id.as_str()));
            assert_eq!(ThemeId::from_id(theme.id.as_str()), Some(theme.id));
        }
        assert_eq!(ThemeId::from_id("default-dark"), Some(ThemeId::QuakerDark));
        assert_eq!(ThemeId::from_id("default-light"), Some(ThemeId::QuakerLight));
        assert_eq!(
            ThemeId::from_id_or(Some("unknown"), ThemeId::QuakerDark),
            ThemeId::QuakerDark
        );
        assert_eq!(
            ThemeId::from_id_or(None, ThemeId::WaldoDark),
            ThemeId::WaldoDark
        );

        set_default_theme(ThemeId::WaldoDark);
        assert_eq!(default_theme_id(), ThemeId::WaldoDark);
        assert_eq!(ThemeId::OneDark.toggled_mode_pair(), ThemeId::WaldoLight);

        set_default_theme(ThemeId::QuakerDark);
        assert_eq!(default_theme_id(), ThemeId::QuakerDark);
        assert_eq!(ThemeId::Nord.toggled_mode_pair(), ThemeId::QuakerLight);

        assert_eq!(ThemeId::WaldoDark.toggled_mode_pair(), ThemeId::WaldoLight);
        assert_eq!(ThemeId::QuakerDark.toggled_mode_pair(), ThemeId::QuakerLight);
        assert_eq!(ThemeId::IdeaDarcula.toggled_mode_pair(), ThemeId::IdeaLight);

        // Verify authentic Waldo hero surface overrides & stale BLENDED_PALETTE cleanup
        let (wl_hero_bg, wl_hero_border) = ThemeId::WaldoLight.palette().hero_colors();
        assert_eq!(wl_hero_bg.to_hex(), 0xe3ede1);
        assert_eq!(wl_hero_border.to_hex(), 0xd0dfcd);

        BLENDED_PALETTE.with(|cell| cell.set(Some(ThemeId::Nord.palette())));
        assert_eq!(palette(), ThemeId::Nord.palette());
        let reset = reset_theme_state(ThemeId::QuakerDark);
        assert_eq!(reset, ThemeId::QuakerDark.palette());
        assert_eq!(palette(), ThemeId::QuakerDark.palette());

        #[cfg(feature = "serde")]
        {
            use serde::de::{IntoDeserializer, value::Error as ValueError};
            set_default_theme(ThemeId::QuakerDark);
            let de_unknown: Result<ThemeId, ValueError> =
                ThemeId::deserialize("unknown-id".into_deserializer());
            assert_eq!(de_unknown.unwrap(), ThemeId::QuakerDark);

            set_default_theme(ThemeId::WaldoDark);
            let de_unknown_waldo: Result<ThemeId, ValueError> =
                ThemeId::deserialize("unknown-id".into_deserializer());
            assert_eq!(de_unknown_waldo.unwrap(), ThemeId::WaldoDark);
        }
    }

    #[test]
    fn all_builtin_themes_preserve_monotonic_elevation_and_wcag_contrast() {
        for theme in all_themes() {
            let p = &theme.palette;
            let (hero_bg, _) = p.hero_colors();
            let (nav_bg, _, _, _) = p.nav_capsule_colors();
            for surface in [
                p.background,
                p.panel,
                p.surface,
                p.elevated,
                p.console_bg,
                p.selection,
                hero_bg,
                nav_bg,
            ] {
                assert!(
                    contrast_ratio(p.text, surface) >= 4.5,
                    "theme {} text contrast too low",
                    theme.id.as_str()
                );
            }
            assert!(
                contrast_ratio(p.on_accent, p.accent) >= 3.5,
                "theme {} on_accent contrast too low",
                theme.id.as_str()
            );
            assert!(
                contrast_ratio(p.on_danger, p.danger) >= 3.5,
                "theme {} on_danger contrast too low",
                theme.id.as_str()
            );

            if p.is_dark() {
                assert!(relative_luminance(p.console_bg) < relative_luminance(p.panel));
                assert!(relative_luminance(p.panel) < relative_luminance(p.background));
                assert!(relative_luminance(p.background) < relative_luminance(p.surface));
                assert!(relative_luminance(p.surface) < relative_luminance(p.elevated));
            } else {
                assert!(relative_luminance(p.panel) < relative_luminance(p.background));
                assert!(relative_luminance(p.background) < relative_luminance(p.surface));
                assert!(relative_luminance(p.surface) <= relative_luminance(p.elevated));
            }
        }
    }
}
