use macroquad::prelude::*;

pub const BG_VOID: Color = Color::new(0.025, 0.032, 0.068, 1.0);
pub const PANEL_BG: Color = Color::new(0.045, 0.068, 0.135, 0.84);
pub const PANEL_BG_DARK: Color = Color::new(0.028, 0.042, 0.090, 0.92);
pub const PANEL_BORDER: Color = Color::new(0.18, 0.68, 0.96, 0.55);

pub const NEON_CYAN: Color = Color::new(0.12, 0.92, 1.0, 1.0);
pub const NEON_MAGENTA: Color = Color::new(1.0, 0.18, 0.72, 1.0);
pub const NEON_GOLD: Color = Color::new(1.0, 0.80, 0.22, 1.0);
pub const NEON_EMERALD: Color = Color::new(0.18, 1.0, 0.62, 1.0);
pub const NEON_CRIMSON: Color = Color::new(1.0, 0.22, 0.30, 1.0);
pub const NEON_VIOLET: Color = Color::new(0.68, 0.32, 1.0, 1.0);
pub const NEON_ORANGE: Color = Color::new(1.0, 0.48, 0.16, 1.0);

pub const TEXT_PRIMARY: Color = Color::new(0.92, 0.97, 1.0, 1.0);
pub const TEXT_MUTED: Color = Color::new(0.56, 0.70, 0.85, 1.0);

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a.clamp(0.0, 1.0))
}

pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Convert HSV (h in 0..360, s in 0..1, v in 0..1) into an RGB Color.
pub fn hsv_to_color(h: f32, s: f32, v: f32) -> Color {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color::new(r + m, g + m, b + m, 1.0)
}

pub fn laser_core_color(primary: Color) -> Color {
    lerp_color(primary, WHITE, 0.72)
}
