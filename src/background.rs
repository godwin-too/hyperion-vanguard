use macroquad::prelude::*;

use crate::palette::{with_alpha, BG_VOID, NEON_CYAN, NEON_MAGENTA, NEON_VIOLET};

struct Star {
    x: f32,
    y: f32,
    depth: f32, // 0.25..1.0
    twinkle_phase: f32,
    color: Color,
}

struct NebulaBlob {
    x: f32,
    y: f32,
    radius: f32,
    drift_y: f32,
    color: Color,
}

pub struct Starfield {
    stars: Vec<Star>,
    nebulae: Vec<NebulaBlob>,
    grid_scroll: f32,
    time: f32,
    width: f32,
    height: f32,
}

impl Starfield {
    pub fn new(width: f32, height: f32) -> Self {
        let mut rng = 0x9E37_79B9u32;
        let mut next_f32 = || -> f32 {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng >> 8) as f32 / (1u32 << 24) as f32
        };

        let mut stars = Vec::with_capacity(170);
        for _ in 0..170 {
            let depth = 0.22 + next_f32() * 0.78;
            let tint = next_f32();
            let color = if tint < 0.16 {
                Color::new(0.65, 0.90, 1.0, 1.0)
            } else if tint < 0.28 {
                Color::new(1.0, 0.78, 0.92, 1.0)
            } else if tint < 0.36 {
                Color::new(1.0, 0.92, 0.70, 1.0)
            } else {
                Color::new(0.88, 0.94, 1.0, 1.0)
            };
            stars.push(Star {
                x: next_f32() * width.max(1280.0),
                y: next_f32() * height.max(800.0),
                depth,
                twinkle_phase: next_f32() * std::f32::consts::TAU,
                color,
            });
        }

        let nebula_colors = [
            Color::new(0.08, 0.24, 0.52, 0.09),
            Color::new(0.36, 0.08, 0.44, 0.08),
            Color::new(0.06, 0.34, 0.42, 0.08),
            Color::new(0.24, 0.10, 0.48, 0.07),
            Color::new(0.45, 0.12, 0.30, 0.06),
        ];

        let mut nebulae = Vec::with_capacity(8);
        for i in 0..8 {
            nebulae.push(NebulaBlob {
                x: next_f32() * width.max(1280.0),
                y: next_f32() * height.max(800.0),
                radius: 170.0 + next_f32() * 210.0,
                drift_y: 12.0 + next_f32() * 18.0,
                color: nebula_colors[i % nebula_colors.len()],
            });
        }

        Self {
            stars,
            nebulae,
            grid_scroll: 0.0,
            time: 0.0,
            width: width.max(1.0),
            height: height.max(1.0),
        }
    }

    pub fn update(&mut self, dt: f32, speed_mult: f32, width: f32, height: f32) {
        self.time += dt;
        if (width - self.width).abs() > 2.0 || (height - self.height).abs() > 2.0 {
            let sx = width / self.width.max(1.0);
            let sy = height / self.height.max(1.0);
            for s in &mut self.stars {
                s.x *= sx;
                s.y *= sy;
            }
            for n in &mut self.nebulae {
                n.x *= sx;
                n.y *= sy;
            }
            self.width = width.max(1.0);
            self.height = height.max(1.0);
        }

        self.grid_scroll = (self.grid_scroll + dt * 58.0 * speed_mult) % 72.0;

        for s in &mut self.stars {
            s.y += dt * (34.0 + s.depth * 145.0) * speed_mult;
            if s.y > self.height + 24.0 {
                s.y = -24.0;
                s.x = (s.x + 173.7 + s.depth * 290.0) % self.width;
            }
        }

        for n in &mut self.nebulae {
            n.y += dt * n.drift_y * (0.65 + speed_mult * 0.35);
            if n.y - n.radius > self.height {
                n.y = -n.radius;
            }
        }
    }

    pub fn draw(&self, overdrive_ratio: f32, warp_factor: f32) {
        clear_background(BG_VOID);

        // Soft layered nebula clouds
        for n in &self.nebulae {
            let pulse = 1.0 + (self.time * 0.6 + n.x * 0.01).sin() * 0.07;
            draw_circle(n.x, n.y, n.radius * pulse, n.color);
            draw_circle(
                n.x + n.radius * 0.18,
                n.y - n.radius * 0.12,
                n.radius * 0.58 * pulse,
                with_alpha(n.color, n.color.a * 1.15),
            );
        }

        // Subtle futuristic depth grid
        let grid_color = if overdrive_ratio > 0.01 {
            with_alpha(NEON_MAGENTA, 0.055 + overdrive_ratio * 0.07)
        } else {
            with_alpha(NEON_CYAN, 0.042)
        };
        let spacing = 72.0;
        let mut x = 0.0;
        while x <= self.width {
            draw_line(x, 0.0, x, self.height, 1.0, grid_color);
            x += spacing;
        }
        let mut y = self.grid_scroll;
        while y <= self.height {
            draw_line(0.0, y, self.width, y, 1.0, grid_color);
            y += spacing;
        }

        // Parallax stars (stretch into warp streaks during dash or overdrive)
        let streak_scale = (warp_factor - 1.0).max(0.0);
        for s in &self.stars {
            let twinkle = 0.65 + 0.35 * (self.time * (1.8 + s.depth * 3.0) + s.twinkle_phase).sin();
            let alpha = (0.28 + s.depth * 0.72) * twinkle;
            let c = with_alpha(s.color, alpha);
            let radius = 0.8 + s.depth * 1.75;

            if streak_scale > 0.08 {
                let len = (6.0 + s.depth * 28.0) * streak_scale;
                draw_line(s.x, s.y - len, s.x, s.y + radius, radius * 1.15, c);
            } else {
                draw_circle(s.x, s.y, radius, c);
                if s.depth > 0.82 && twinkle > 0.86 {
                    let flare = with_alpha(s.color, alpha * 0.45);
                    draw_line(s.x - 5.0, s.y, s.x + 5.0, s.y, 1.0, flare);
                    draw_line(s.x, s.y - 5.0, s.x, s.y + 5.0, 1.0, flare);
                }
            }
        }

        // Subtle Overdrive cosmic tint vignette
        if overdrive_ratio > 0.01 {
            draw_rectangle(
                0.0,
                0.0,
                self.width,
                self.height,
                with_alpha(NEON_VIOLET, 0.09 * overdrive_ratio),
            );
        }
    }
}
