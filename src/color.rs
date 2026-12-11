//! Straight-alpha linear sRGB color primitives with zero-drift RGBA interpolation
//! and direct conversions to GPUI `Hsla`, `Rgba`, `Background`, and `Fill`.

use gpui::{Background, Fill, Hsla, Rgba, rgb};

/// Straight-alpha sRGB color token with zero-drift channel mixing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };

    pub const WHITE: Self = Self::hex(0xffffff);
    pub const BLACK: Self = Self::hex(0x000000);

    #[inline]
    pub const fn hex(rgb_hex: u32) -> Self {
        Self {
            r: ((rgb_hex >> 16) & 0xff) as f32 / 255.0,
            g: ((rgb_hex >> 8) & 0xff) as f32 / 255.0,
            b: (rgb_hex & 0xff) as f32 / 255.0,
            a: 1.0,
        }
    }

    #[inline]
    pub const fn hex_alpha(rgb_hex: u32, a: f32) -> Self {
        Self::hex(rgb_hex).alpha(a)
    }

    #[inline]
    pub const fn rgba_f32(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    #[inline]
    pub const fn alpha(self, a: f32) -> Self {
        let clamped = if a < 0.0 {
            0.0
        } else if a > 1.0 {
            1.0
        } else {
            a
        };
        Self {
            r: self.r,
            g: self.g,
            b: self.b,
            a: clamped,
        }
    }

    /// Converts the RGB channels back to a 24-bit `0xRRGGBB` integer.
    #[inline]
    pub fn to_hex(self) -> u32 {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u32;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u32;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u32;
        (r << 16) | (g << 8) | b
    }

    /// Blends `self` (`0.0`) towards `other` (`1.0`) in RGBA space without hue-shifting or endpoint drift.
    #[inline]
    pub fn mix(self, other: Self, t: f32) -> Self {
        if t <= 0.0005 {
            return self;
        }
        if t >= 0.9995 {
            return other;
        }
        let t = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    #[inline]
    pub fn to_hsla(self) -> Hsla {
        Hsla::from(Rgba {
            r: self.r.clamp(0.0, 1.0),
            g: self.g.clamp(0.0, 1.0),
            b: self.b.clamp(0.0, 1.0),
            a: self.a.clamp(0.0, 1.0),
        })
    }
}

impl From<u32> for Color {
    #[inline]
    fn from(hex: u32) -> Self {
        Self::hex(hex)
    }
}

impl From<Rgba> for Color {
    #[inline]
    fn from(rgba: Rgba) -> Self {
        Self {
            r: rgba.r,
            g: rgba.g,
            b: rgba.b,
            a: rgba.a,
        }
    }
}

impl From<Hsla> for Color {
    #[inline]
    fn from(hsla: Hsla) -> Self {
        Self::from(Rgba::from(hsla))
    }
}

impl From<Color> for Hsla {
    #[inline]
    fn from(c: Color) -> Self {
        c.to_hsla()
    }
}

impl From<Color> for Rgba {
    #[inline]
    fn from(c: Color) -> Self {
        Rgba {
            r: c.r.clamp(0.0, 1.0),
            g: c.g.clamp(0.0, 1.0),
            b: c.b.clamp(0.0, 1.0),
            a: c.a.clamp(0.0, 1.0),
        }
    }
}

impl From<Color> for Background {
    #[inline]
    fn from(c: Color) -> Self {
        c.to_hsla().into()
    }
}

impl From<Color> for Fill {
    #[inline]
    fn from(c: Color) -> Self {
        c.to_hsla().into()
    }
}

/// Linearly blends two 24-bit `0xRRGGBB` colors (`t` in `0.0..=1.0`).
#[inline]
pub fn mix_hex(a: u32, b: u32, t: f32) -> u32 {
    Color::hex(a).mix(Color::hex(b), t).to_hex()
}

/// Converts a 24-bit `0xRRGGBB` color with `opacity` (`0.0..=1.0`) into `Hsla`.
#[inline]
pub fn with_opacity(color_hex: u32, opacity: f32) -> Hsla {
    let hsla: Hsla = rgb(color_hex).into();
    hsla.opacity(opacity.clamp(0.0, 1.0))
}

/// Linearly interpolates two GPUI colors in RGBA space so dark UI transitions never hue-shift.
#[inline]
pub fn lerp_color(from: impl Into<Hsla>, to: impl Into<Hsla>, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0005 {
        return from.into();
    }
    if t >= 0.9995 {
        return to.into();
    }
    Color::from(from.into()).mix(Color::from(to.into()), t).to_hsla()
}

/// Blends between a light-mode and dark-mode `Color` without floating-point drift at endpoints.
#[inline]
pub fn palette_color(dark_t: f32, light: Color, dark: Color) -> Color {
    light.mix(dark, dark_t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_mix_preserves_endpoints_and_roundtrips_hex() {
        let a = Color::hex(0x171f24);
        let b = Color::hex(0xf6f7f2);
        assert_eq!(a.to_hex(), 0x171f24);
        assert_eq!(b.to_hex(), 0xf6f7f2);
        assert_eq!(a.mix(b, 0.0), a);
        assert_eq!(a.mix(b, 1.0), b);
        let mid = a.mix(b, 0.5);
        assert!(mid.r > a.r && mid.r < b.r);
        assert_eq!(mix_hex(0x000000, 0xffffff, 0.0), 0x000000);
        assert_eq!(mix_hex(0x000000, 0xffffff, 1.0), 0xffffff);
    }
}
