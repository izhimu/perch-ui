//! Pure theme abstraction layer: semantic `ThemePalette` tokens, `HexPaletteSpec` builder,
//! `ThemeDescriptor` upper-layer contract, `Rems` dynamic layout scaling (`ui_length`),
//! continuous RGBA `.blend()` crossfades, frosted backdrop alpha derivation, and WCAG /
//! monotonic-luminance validation helpers.
//!
//! Concrete brand themes and optional IDE presets live in upper-layer applications
//! (e.g. Waldo, Quaker, Preen) rather than in `perch-ui`.

use std::{
    cell::Cell,
    fmt,
    sync::{OnceLock, RwLock},
};

use gpui::{App, Global, Rems, SharedString, rems};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::color::{Color, palette_color};

pub const BASE_REM_SIZE: f32 = 16.0;

/// Converts a logical pixel dimension (designed at `16px` base rem) into scalable `Rems`.
#[inline]
pub fn ui_length(pixels_at_default_size: f32) -> Rems {
    rems(pixels_at_default_size / BASE_REM_SIZE)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ThemeMode {
    Dark,
    Light,
}

/// Upper-layer theme contract implemented by each application's own theme enum or catalog item.
pub trait ThemeDescriptor: Copy + Eq + 'static {
    /// Stable persisted identifier (e.g. `"preen-dark"`).
    fn id(self) -> &'static str;
    /// Human-readable display title (e.g. `"Preen Amethyst Dark"`).
    fn name(self) -> &'static str;
    /// Concise localized subtitle (e.g. `"专属品牌深色"`).
    fn subtitle(self) -> &'static str;
    /// Resolved semantic palette tokens.
    fn palette(self) -> ThemePalette;
    /// Paired Light/Dark counterpart when toggling appearance mode.
    fn toggled_mode_pair(self) -> Self;
}

/// Concrete metadata record useful for rendering theme galleries in upper-layer Settings modals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub palette: ThemePalette,
}

impl<T: ThemeDescriptor> From<T> for ThemeInfo {
    fn from(theme: T) -> Self {
        Self {
            id: theme.id(),
            name: theme.name(),
            subtitle: theme.subtitle(),
            palette: theme.palette(),
        }
    }
}

/// Declarative hex color specification compiled into a full [`ThemePalette`] via
/// [`ThemePalette::from_hex_spec`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HexPaletteSpec {
    pub mode: ThemeMode,
    pub console_bg: u32,
    pub panel: u32,
    pub background: u32,
    pub surface: u32,
    pub elevated: u32,
    pub input_bg: u32,
    pub input_focus_bg: u32,
    pub hero_bg: Option<u32>,
    pub hero_border: Option<u32>,
    pub border_subtle: u32,
    pub border: u32,
    pub border_strong: u32,
    pub selection: u32,
    pub hover: u32,
    pub text: u32,
    pub muted: u32,
    pub subtle_text: u32,
    pub on_accent: u32,
    pub on_danger: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub accent_active: u32,
    pub secondary: u32,
    pub secondary_foreground: u32,
    pub success: u32,
    pub success_bright: u32,
    pub warning: u32,
    pub danger: u32,
    pub danger_hover: u32,
    pub danger_active: u32,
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

const fn mix_const(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// Minimal neutral fallback palette used only when querying `palette()` before an upper-layer
/// application registers its own `ThemePalette`.
const FALLBACK_NEUTRAL_DARK: ThemePalette = ThemePalette::from_hex_spec(HexPaletteSpec {
    mode: ThemeMode::Dark,
    console_bg: 0x0e1015,
    panel: 0x13161d,
    background: 0x171b24,
    surface: 0x1d222d,
    elevated: 0x252b38,
    input_bg: 0x12151c,
    input_focus_bg: 0x181c26,
    hero_bg: None,
    hero_border: None,
    border_subtle: 0x232936,
    border: 0x2d3445,
    border_strong: 0x3c455b,
    selection: 0x25304a,
    hover: 0x252b38,
    text: 0xECEFF4,
    muted: 0x949BAE,
    subtle_text: 0x6E7588,
    on_accent: 0x0B1324,
    on_danger: 0x240909,
    accent: 0x7AA2F7,
    accent_hover: 0x8FB2FA,
    accent_active: 0x638CE8,
    secondary: 0x202634,
    secondary_foreground: 0xD2D7E5,
    success: 0x4CC998,
    success_bright: 0x57D6A6,
    warning: 0xE8A64B,
    danger: 0xEF6B6B,
    danger_hover: 0xDC5252,
    danger_active: 0xBF3F3F,
});

impl Default for ThemePalette {
    fn default() -> Self {
        FALLBACK_NEUTRAL_DARK
    }
}

impl ThemePalette {
    /// Compiles a declarative [`HexPaletteSpec`] into a complete [`ThemePalette`], automatically
    /// deriving `ring`, `shadow`, `scrim`, `tooltip`, standard corner radii, and default `hero_*`
    /// surfaces when omitted.
    pub const fn from_hex_spec(s: HexPaletteSpec) -> Self {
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
        Self {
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
            scrim: Color::hex_alpha(
                if is_dark { 0x000000 } else { 0x131c18 },
                if is_dark { 0.66 } else { 0.42 },
            ),
            tooltip: Color::hex(s.elevated),
            tooltip_foreground: Color::hex(s.text),
            text: Color::hex(s.text),
            muted: Color::hex(s.muted),
            subtle_text: Color::hex(s.subtle_text),
            white: Color::WHITE,
            on_accent: Color::hex(s.on_accent),
            on_danger: Color::hex(s.on_danger),
            accent,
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

    #[inline]
    pub fn is_dark(&self) -> bool {
        matches!(self.mode, ThemeMode::Dark)
    }

    /// Continuous `[0.0, 1.0]` Light (`0.0`) -> Dark (`1.0`) factor derived from background luminance,
    /// allowing custom `(light, dark)` color pairs to interpolate seamlessly during `240ms` crossfades.
    #[inline]
    pub fn dark_t(&self) -> f32 {
        let luma =
            0.2126 * self.background.r + 0.7152 * self.background.g + 0.0722 * self.background.b;
        ((0.96 - luma) / (0.96 - 0.11)).clamp(0.0, 1.0)
    }

    /// Interpolates a custom `(light, dark)` color pair in lockstep with the palette's luminance.
    #[inline]
    pub fn theme_color(&self, light: Color, dark: Color) -> Color {
        palette_color(self.dark_t(), light, dark)
    }

    /// Returns `(hero_bg, hero_border)` for Hero banners.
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

    /// Applies Perch Suite frosted-glass surface translucency over a compositor-verified OS blurred
    /// backdrop while keeping foreground text, borders, and elevated modal surfaces crisp.
    #[inline]
    pub fn frosted_backdrop(mut self) -> Self {
        if self.is_dark() {
            self.panel = self.panel.alpha(0.74);
            self.background = self.background.alpha(0.78);
            self.console_bg = self.console_bg.alpha(0.80);
            self.surface = self.surface.alpha(0.82);
            self.input_bg = self.input_bg.alpha(0.82);
            self.elevated = self.elevated.alpha(0.92);
        } else {
            self.panel = self.panel.alpha(0.78);
            self.background = self.background.alpha(0.82);
            self.console_bg = self.console_bg.alpha(0.84);
            self.surface = self.surface.alpha(0.86);
            self.input_bg = self.input_bg.alpha(0.88);
            self.elevated = self.elevated.alpha(0.94);
        }
        self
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

/// GPUI global storing the active theme identifier, its unblended target `ThemePalette`,
/// and the live (potentially mid-crossfade) `ThemePalette`.
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveTheme {
    pub id: SharedString,
    pub target_palette: ThemePalette,
    pub palette: ThemePalette,
}

impl Default for ActiveTheme {
    fn default() -> Self {
        Self {
            id: SharedString::new_static("default-dark"),
            target_palette: FALLBACK_NEUTRAL_DARK,
            palette: FALLBACK_NEUTRAL_DARK,
        }
    }
}

impl Global for ActiveTheme {}

#[derive(Clone)]
struct FallbackThemeStore {
    id: SharedString,
    target_palette: ThemePalette,
}

fn global_theme_store() -> &'static RwLock<FallbackThemeStore> {
    static STORE: OnceLock<RwLock<FallbackThemeStore>> = OnceLock::new();
    STORE.get_or_init(|| {
        RwLock::new(FallbackThemeStore {
            id: SharedString::new_static("default-dark"),
            target_palette: FALLBACK_NEUTRAL_DARK,
        })
    })
}

thread_local! {
    static BLENDED_PALETTE: Cell<Option<ThemePalette>> = const { Cell::new(None) };
}

/// Returns the active `ThemePalette` from GPUI `App` context (falling back to thread-local / store state).
#[inline]
pub fn active_palette(cx: &App) -> ThemePalette {
    cx.try_global::<ActiveTheme>()
        .map(|g| g.palette)
        .unwrap_or_else(palette)
}

/// Returns the active theme identifier string from GPUI `App` context.
#[inline]
pub fn active_theme_id(cx: &App) -> SharedString {
    cx.try_global::<ActiveTheme>()
        .map(|g| g.id.clone())
        .unwrap_or_else(|| {
            global_theme_store()
                .read()
                .map(|s| s.id.clone())
                .unwrap_or_else(|_| SharedString::new_static("default-dark"))
        })
}

/// Thread-local active (or mid-crossfade interpolated) `ThemePalette` for free helper functions.
#[inline]
pub fn palette() -> ThemePalette {
    BLENDED_PALETTE.with(|cell| cell.get()).unwrap_or_else(|| {
        global_theme_store()
            .read()
            .map(|s| s.target_palette)
            .unwrap_or(FALLBACK_NEUTRAL_DARK)
    })
}

/// Clears any thread-local mid-crossfade palette and updates the process-wide target theme store.
pub fn reset_theme_state(id: impl Into<SharedString>, target: ThemePalette) -> ThemePalette {
    let id = id.into();
    if let Ok(mut guard) = global_theme_store().write() {
        guard.id = id;
        guard.target_palette = target;
    }
    BLENDED_PALETTE.with(|cell| cell.set(None));
    target
}

/// Sets the active theme from a raw `(id, ThemePalette)` pair and updates GPUI's [`ActiveTheme`] global.
pub fn set_theme_palette(cx: &mut App, id: impl Into<SharedString>, target: ThemePalette) {
    let id = id.into();
    let pal = reset_theme_state(id.clone(), target);
    cx.set_global(ActiveTheme {
        id,
        target_palette: pal,
        palette: pal,
    });
}

/// Sets the active theme from any upper-layer [`ThemeDescriptor`] implementation.
#[inline]
pub fn set_theme<T: ThemeDescriptor>(cx: &mut App, theme: T) {
    set_theme_palette(cx, theme.id(), theme.palette());
}

/// Updates the interpolated `ThemePalette` during a `240ms` theme crossfade, notifying GPUI observers.
pub fn set_blended_palette(cx: &mut App, blended: Option<ThemePalette>) {
    BLENDED_PALETTE.with(|cell| cell.set(blended));
    let (id, target_palette) = cx
        .try_global::<ActiveTheme>()
        .map(|g| (g.id.clone(), g.target_palette))
        .unwrap_or_else(|| {
            global_theme_store()
                .read()
                .map(|s| (s.id.clone(), s.target_palette))
                .unwrap_or((
                    SharedString::new_static("default-dark"),
                    FALLBACK_NEUTRAL_DARK,
                ))
        });
    let next_palette = blended.unwrap_or(target_palette);
    let should_update = cx
        .try_global::<ActiveTheme>()
        .is_none_or(|g| g.palette != next_palette || g.id != id);
    if should_update {
        cx.set_global(ActiveTheme {
            id,
            target_palette,
            palette: next_palette,
        });
    }
}

/// Computes WCAG 2.1 relative luminance (`[0.0, 1.0]`) for an sRGB [`Color`].
pub fn relative_luminance(c: Color) -> f64 {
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

/// Computes WCAG 2.1 contrast ratio (`[1.0, 21.0]`) between two sRGB [`Color`]s.
pub fn contrast_ratio(a: Color, b: Color) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PaletteValidationError {
    LowTextContrast { surface: &'static str, ratio: f64 },
    LowOnAccentContrast { ratio: f64 },
    LowOnDangerContrast { ratio: f64 },
    NonMonotonicElevation { detail: &'static str },
}

impl fmt::Display for PaletteValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LowTextContrast { surface, ratio } => {
                write!(
                    f,
                    "text contrast against `{surface}` is {ratio:.2}:1 (minimum 4.50:1)"
                )
            }
            Self::LowOnAccentContrast { ratio } => {
                write!(
                    f,
                    "`on_accent` contrast against `accent` is {ratio:.2}:1 (minimum 3.50:1)"
                )
            }
            Self::LowOnDangerContrast { ratio } => {
                write!(
                    f,
                    "`on_danger` contrast against `danger` is {ratio:.2}:1 (minimum 3.50:1)"
                )
            }
            Self::NonMonotonicElevation { detail } => {
                write!(f, "non-monotonic surface luminance ladder: {detail}")
            }
        }
    }
}

impl std::error::Error for PaletteValidationError {}

/// Validates an upper-layer [`ThemePalette`] against Perch Suite monotonic-elevation and WCAG
/// contrast rules. Intended for use in upper-layer application `#[cfg(test)]` suites.
pub fn validate_palette(p: &ThemePalette) -> Result<(), PaletteValidationError> {
    let (hero_bg, _) = p.hero_colors();
    let (nav_bg, _, _, _) = p.nav_capsule_colors();
    for (name, surface) in [
        ("background", p.background),
        ("panel", p.panel),
        ("surface", p.surface),
        ("elevated", p.elevated),
        ("console_bg", p.console_bg),
        ("selection", p.selection),
        ("hero_bg", hero_bg),
        ("nav_capsule_bg", nav_bg),
    ] {
        let ratio = contrast_ratio(p.text, surface);
        if ratio < 4.5 {
            return Err(PaletteValidationError::LowTextContrast {
                surface: name,
                ratio,
            });
        }
    }

    let acc_ratio = contrast_ratio(p.on_accent, p.accent);
    if acc_ratio < 3.5 {
        return Err(PaletteValidationError::LowOnAccentContrast { ratio: acc_ratio });
    }

    let dan_ratio = contrast_ratio(p.on_danger, p.danger);
    if dan_ratio < 3.5 {
        return Err(PaletteValidationError::LowOnDangerContrast { ratio: dan_ratio });
    }

    if p.is_dark() {
        if relative_luminance(p.console_bg) >= relative_luminance(p.panel) {
            return Err(PaletteValidationError::NonMonotonicElevation {
                detail: "dark requires console_bg < panel",
            });
        }
        if relative_luminance(p.panel) >= relative_luminance(p.background) {
            return Err(PaletteValidationError::NonMonotonicElevation {
                detail: "dark requires panel < background",
            });
        }
        if relative_luminance(p.background) >= relative_luminance(p.surface) {
            return Err(PaletteValidationError::NonMonotonicElevation {
                detail: "dark requires background < surface",
            });
        }
        if relative_luminance(p.surface) >= relative_luminance(p.elevated) {
            return Err(PaletteValidationError::NonMonotonicElevation {
                detail: "dark requires surface < elevated",
            });
        }
    } else {
        if relative_luminance(p.panel) >= relative_luminance(p.background) {
            return Err(PaletteValidationError::NonMonotonicElevation {
                detail: "light requires panel < background",
            });
        }
        if relative_luminance(p.background) >= relative_luminance(p.surface) {
            return Err(PaletteValidationError::NonMonotonicElevation {
                detail: "light requires background < surface",
            });
        }
        if relative_luminance(p.surface) > relative_luminance(p.elevated) {
            return Err(PaletteValidationError::NonMonotonicElevation {
                detail: "light requires surface <= elevated",
            });
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum SampleAppTheme {
        Dark,
        Light,
    }

    impl ThemeDescriptor for SampleAppTheme {
        fn id(self) -> &'static str {
            match self {
                Self::Dark => "sample-dark",
                Self::Light => "sample-light",
            }
        }

        fn name(self) -> &'static str {
            match self {
                Self::Dark => "Sample Dark",
                Self::Light => "Sample Light",
            }
        }

        fn subtitle(self) -> &'static str {
            match self {
                Self::Dark => "示例深色",
                Self::Light => "示例浅色",
            }
        }

        fn palette(self) -> ThemePalette {
            match self {
                Self::Dark => ThemePalette::from_hex_spec(HexPaletteSpec {
                    mode: ThemeMode::Dark,
                    console_bg: 0x0e1017,
                    panel: 0x12151e,
                    background: 0x161a24,
                    surface: 0x1c212e,
                    elevated: 0x232939,
                    input_bg: 0x11141d,
                    input_focus_bg: 0x171c27,
                    hero_bg: Some(0x1b1d2e),
                    hero_border: Some(0x313352),
                    border_subtle: 0x222836,
                    border: 0x2b3244,
                    border_strong: 0x3a435a,
                    selection: 0x262347,
                    hover: 0x232939,
                    text: 0xeeeef6,
                    muted: 0x9499ad,
                    subtle_text: 0x6e7489,
                    on_accent: 0x160d2e,
                    on_danger: 0x240909,
                    accent: 0xb396ff,
                    accent_hover: 0xc4adff,
                    accent_active: 0x9c7af2,
                    secondary: 0x1f2433,
                    secondary_foreground: 0xd3d6e6,
                    success: 0x4cc998,
                    success_bright: 0x57d6a6,
                    warning: 0xe8a64b,
                    danger: 0xef6b6b,
                    danger_hover: 0xdc5252,
                    danger_active: 0xbf3f3f,
                }),
                Self::Light => ThemePalette::from_hex_spec(HexPaletteSpec {
                    mode: ThemeMode::Light,
                    console_bg: 0xf2f2f7,
                    panel: 0xecedf4,
                    background: 0xf6f6fa,
                    surface: 0xfdfdff,
                    elevated: 0xffffff,
                    input_bg: 0xffffff,
                    input_focus_bg: 0xffffff,
                    hero_bg: Some(0xeeeafd),
                    hero_border: Some(0xd7cff6),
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
                }),
            }
        }

        fn toggled_mode_pair(self) -> Self {
            match self {
                Self::Dark => Self::Light,
                Self::Light => Self::Dark,
            }
        }
    }

    #[test]
    fn upper_layer_theme_descriptor_validation_and_blending_work() {
        validate_palette(&FALLBACK_NEUTRAL_DARK).expect("fallback palette must pass validation");
        validate_palette(&SampleAppTheme::Dark.palette()).expect("dark sample palette valid");
        validate_palette(&SampleAppTheme::Light.palette()).expect("light sample palette valid");

        let dark = SampleAppTheme::Dark.palette();
        let light = SampleAppTheme::Light.palette();
        let mid = dark.blend(&light, 0.5);
        assert!(mid.dark_t() > 0.1 && mid.dark_t() < 0.9);

        let frosted = dark.frosted_backdrop();
        assert!((frosted.panel.a - 0.74).abs() < 1e-6);
        assert_eq!(frosted.text.a, 1.0);

        BLENDED_PALETTE.with(|cell| cell.set(Some(light)));
        assert_eq!(palette(), light);
        let reset = reset_theme_state(SampleAppTheme::Dark.id(), dark);
        assert_eq!(reset, dark);
        assert_eq!(palette(), dark);

        let info = ThemeInfo::from(SampleAppTheme::Dark);
        assert_eq!(info.id, "sample-dark");
        assert_eq!(SampleAppTheme::Dark.toggled_mode_pair(), SampleAppTheme::Light);
    }
}
