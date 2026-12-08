use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::entities::*;
use crate::game::{ForgeDemo, Game};
use crate::palette::*;

pub fn draw_game_world(game: &Game) {
    // Screen shake offset
    let shake_offset = if game.screen_shake > 0.2 {
        vec2(
            (game.time * 67.0).sin() * game.screen_shake,
            (game.time * 83.0).cos() * game.screen_shake,
        )
    } else {
        Vec2::ZERO
    };

    // Shockwaves (underneath ships)
    for sw in &game.shockwaves {
        let a = (sw.life / sw.max_life).clamp(0.0, 1.0);
        draw_circle_lines(
            sw.pos.x + shake_offset.x,
            sw.pos.y + shake_offset.y,
            sw.radius,
            sw.thickness * (0.4 + a * 0.6),
            with_alpha(sw.color, a * 0.85),
        );
        draw_circle_lines(
            sw.pos.x + shake_offset.x,
            sw.pos.y + shake_offset.y,
            (sw.radius - 4.0).max(1.0),
            1.4,
            with_alpha(WHITE, a * 0.45),
        );
    }

    // Powerups
    for p in &game.powerups {
        draw_powerup(p, shake_offset, game.time);
    }

    // Enemy telegraphs (lock-on warning lasers before firing!)
    for e in &game.enemies {
        if e.telegraph_timer > 0.0 {
            draw_enemy_telegraph(e, shake_offset, game.time);
        }
    }

    // Enemy beams
    for beam in &game.enemy_beams {
        let a = (beam.life / beam.max_life).clamp(0.0, 1.0);
        draw_neon_beam_segment(
            beam.origin + shake_offset,
            beam.end + shake_offset,
            beam.width * (0.6 + a * 0.4),
            beam.color,
            WHITE,
            a,
            game.time,
        );
    }

    // Enemy projectiles (with lock-on diamond if targeted by an interceptor flare!)
    for p in &game.enemy_projectiles {
        let pos = p.pos + shake_offset;
        if p.is_beam_lance {
            let dir = p.vel.normalize_or_zero();
            let tail = pos - dir * 18.0;
            draw_line(tail.x, tail.y, pos.x, pos.y, p.radius * 2.1, with_alpha(p.color, 0.32));
            draw_line(tail.x, tail.y, pos.x, pos.y, p.radius * 1.15, p.color);
            draw_line(tail.x, tail.y, pos.x, pos.y, p.radius * 0.5, WHITE);
        } else {
            draw_circle(pos.x, pos.y, p.radius * 2.0, with_alpha(p.color, 0.25));
            draw_circle(pos.x, pos.y, p.radius, p.color);
            draw_circle(pos.x, pos.y, p.radius * 0.48, WHITE);
        }

        if game.flares.iter().any(|f| f.target_proj_id == p.id) {
            draw_poly_lines(
                pos.x,
                pos.y,
                4,
                p.radius + 9.0,
                game.time * 160.0,
                1.8,
                with_alpha(NEON_GOLD, 0.9),
            );
        }
    }

    // Automated Point-Defense Interceptor Flares
    for flare in &game.flares {
        draw_interceptor_flare(flare, shake_offset);
    }

    // Player laser bolts
    for bolt in &game.bolts {
        draw_player_bolt(bolt, shake_offset);
    }

    // Player continuous HyperBeams
    for beam in &game.active_beams {
        draw_neon_beam_segment(
            beam.origin + shake_offset,
            beam.end + shake_offset,
            beam.width,
            beam.color,
            beam.core_color,
            beam.intensity,
            game.time,
        );
        // Muzzle orb & impact flare
        let o = beam.origin + shake_offset;
        draw_circle(o.x, o.y, beam.width * 1.35, with_alpha(beam.color, 0.35));
        draw_circle(o.x, o.y, beam.width * 0.55, beam.core_color);
        if beam.hit_something {
            let e = beam.end + shake_offset;
            let flare_r = beam.width * (1.8 + (game.time * 42.0).sin() * 0.35);
            draw_circle(e.x, e.y, flare_r, with_alpha(beam.color, 0.42));
            draw_circle(e.x, e.y, flare_r * 0.45, WHITE);
        }
    }

    // Tesla Lightning Arcs
    for arc in &game.arcs {
        draw_lightning_arc(arc, shake_offset);
    }

    // Enemies
    for e in &game.enemies {
        draw_enemy(e, shake_offset, game.time);
    }

    // Player dash afterimages
    for img in &game.afterimages {
        let a = (img.life / img.max_life).clamp(0.0, 1.0) * 0.45;
        draw_player_ship(
            img.pos + shake_offset,
            img.aim_dir,
            img.tilt,
            with_alpha(img.color, a),
            0.0,
            0.0,
            0.0,
            0.0,
            game.time,
            true,
        );
    }

    // Player ship
    let weapon_col = game.active_blueprint().primary_color();
    let ship_col = if game.player.damage_flash > 0.1 {
        lerp_color(NEON_CYAN, NEON_CRIMSON, game.player.damage_flash)
    } else if game.player.is_overdrive_active() {
        lerp_color(NEON_CYAN, NEON_MAGENTA, 0.5 + 0.5 * (game.time * 14.0).sin())
    } else {
        weapon_col
    };

    if game.player.hp > 0.0 {
        draw_player_ship(
            game.player.pos + shake_offset,
            game.player.aim_dir,
            game.player.tilt,
            ship_col,
            game.player.shield / game.player.max_shield,
            game.player.shield_flash,
            game.player.muzzle_flash,
            if game.player.is_overdrive_active() { 1.0 } else { 0.0 },
            game.time,
            false,
        );
    }

    // Particles
    draw_particles(&game.particles, shake_offset);

    // Floating combat text
    for ft in &game.floating_texts {
        let a = (ft.life / ft.max_life).clamp(0.0, 1.0);
        let font_size = (18.0 * ft.scale).round();
        let dims = measure_text(&ft.text, None, font_size as u16, 1.0);
        draw_text(
            &ft.text,
            ft.pos.x + shake_offset.x - dims.width * 0.5,
            ft.pos.y + shake_offset.y,
            font_size,
            with_alpha(ft.color, a),
        );
    }

    // Holographic aiming reticle when mouse aiming
    if game.using_mouse_aim {
        draw_aim_reticle(game.mouse_reticle, weapon_col, game.player.heat, game.time);
    }

    // Chromatic impact vignette pulse
    if game.chromatic_flash > 0.02 {
        let a = game.chromatic_flash * 0.28;
        let col = if game.player.is_overdrive_active() {
            NEON_MAGENTA
        } else {
            NEON_CRIMSON
        };
        draw_rectangle_lines(0.0, 0.0, game.width, game.height, 14.0, with_alpha(col, a));
        draw_rectangle_lines(6.0, 6.0, game.width - 12.0, game.height - 12.0, 4.0, with_alpha(NEON_CYAN, a * 0.6));
    }
}

pub fn draw_forge_demo(demo: &ForgeDemo, rect: Rect, bp_color: Color) {
    // Subtle chamber grid
    let step = 36.0;
    let mut x = rect.x + step;
    while x < rect.x + rect.w {
        draw_line(x, rect.y, x, rect.y + rect.h, 1.0, with_alpha(NEON_CYAN, 0.06));
        x += step;
    }
    let mut y = rect.y + step;
    while y < rect.y + rect.h {
        draw_line(rect.x, y, rect.x + rect.w, y, 1.0, with_alpha(NEON_CYAN, 0.06));
        y += step;
    }

    for sw in &demo.shockwaves {
        let a = (sw.life / sw.max_life).clamp(0.0, 1.0);
        draw_circle_lines(sw.pos.x, sw.pos.y, sw.radius, sw.thickness * a, with_alpha(sw.color, a * 0.85));
    }

    for bolt in &demo.bolts {
        draw_player_bolt(bolt, Vec2::ZERO);
    }

    for beam in &demo.beams {
        draw_neon_beam_segment(
            beam.origin,
            beam.end,
            beam.width,
            beam.color,
            beam.core_color,
            beam.intensity,
            demo.time,
        );
        if beam.hit_something {
            draw_circle(beam.end.x, beam.end.y, beam.width * 1.6, with_alpha(beam.color, 0.45));
            draw_circle(beam.end.x, beam.end.y, beam.width * 0.6, WHITE);
        }
    }

    for arc in &demo.arcs {
        draw_lightning_arc(arc, Vec2::ZERO);
    }

    // Orbiting mini-drones (showcases ChainArc!)
    for i in 0..2 {
        let pos = demo.orbiter_positions[i];
        let col = lerp_color(NEON_CYAN, WHITE, demo.orbiter_flashes[i]);
        draw_poly_lines(pos.x, pos.y, 4, 11.0, demo.time * 90.0, 1.8, with_alpha(col, 0.8));
        draw_circle(pos.x, pos.y, 4.0, with_alpha(col, 0.7));
    }

    // Main holographic target drone
    let tp = demo.target_pos;
    let base_col = if demo.target_slow > 0.0 {
        NEON_CYAN
    } else {
        NEON_CRIMSON
    };
    let col = lerp_color(base_col, WHITE, demo.target_flash);
    draw_circle(tp.x, tp.y, 34.0, with_alpha(col, 0.14));
    draw_poly_lines(tp.x, tp.y, 6, 28.0, demo.time * 38.0, 2.4, col);
    draw_poly_lines(tp.x, tp.y, 6, 17.0, -demo.time * 60.0, 1.6, with_alpha(col, 0.75));
    draw_circle(tp.x, tp.y, 7.0, with_alpha(WHITE, 0.85));

    // Target HP bar
    let bw = 66.0;
    let bx = tp.x - bw * 0.5;
    let by = tp.y - 44.0;
    let hp_frac = (demo.target_hp / demo.target_max_hp).clamp(0.0, 1.0);
    draw_rectangle(bx, by, bw, 5.0, with_alpha(BG_VOID, 0.85));
    draw_rectangle(bx, by, bw * hp_frac, 5.0, col);

    // Demo ship
    draw_player_ship(
        demo.ship_pos,
        demo.aim_dir,
        0.0,
        bp_color,
        0.85,
        0.0,
        0.7,
        0.0,
        demo.time,
        false,
    );

    draw_particles(&demo.particles, Vec2::ZERO);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_player_ship(
    pos: Vec2,
    aim_dir: Vec2,
    tilt: f32,
    accent: Color,
    shield_ratio: f32,
    shield_flash: f32,
    muzzle_flash: f32,
    overdrive: f32,
    time: f32,
    ghost_only: bool,
) {
    let dir = aim_dir.normalize_or_zero();
    let dir = if dir.length_squared() < 0.01 {
        vec2(0.0, -1.0)
    } else {
        dir
    };
    let right = vec2(-dir.y, dir.x);
    let bank = 1.0 - tilt.abs() * 0.22;

    let pt = |fwd: f32, side: f32| -> Vec2 { pos + dir * fwd + right * (side * bank) };

    // Twin ion thruster plumes
    if !ghost_only {
        let flicker = 12.0 + (time * 52.0).sin() * 5.0 + overdrive * 10.0;
        for s in [-8.5f32, 8.5] {
            let base = pt(-14.0, s);
            let tip = pt(-14.0 - flicker, s * 0.7);
            draw_line(base.x, base.y, tip.x, tip.y, 6.5, with_alpha(accent, 0.32));
            draw_line(base.x, base.y, tip.x, tip.y, 3.0, accent);
            draw_line(base.x, base.y, tip.x, tip.y, 1.3, WHITE);
        }
    }

    // Ship hull geometry (swept-wing interceptor)
    let nose = pt(24.0, 0.0);
    let left_wing = pt(-12.0, -21.0);
    let right_wing = pt(-12.0, 21.0);
    let left_mid = pt(2.0, -10.5);
    let right_mid = pt(2.0, 10.5);
    let tail = pt(-15.0, 0.0);

    let hull_fill = if ghost_only {
        with_alpha(accent, accent.a * 0.45)
    } else {
        Color::new(0.07, 0.11, 0.20, 0.96)
    };
    let hull_edge = if ghost_only { accent } else { lerp_color(TEXT_PRIMARY, accent, 0.45) };

    draw_triangle(nose, left_wing, tail, hull_fill);
    draw_triangle(nose, tail, right_wing, hull_fill);

    // Wing accent strips
    if !ghost_only {
        draw_line(left_mid.x, left_mid.y, left_wing.x, left_wing.y, 2.8, accent);
        draw_line(right_mid.x, right_mid.y, right_wing.x, right_wing.y, 2.8, accent);
        // Weapon pods at wingtips glowing with equipped laser color
        let pod_l = pt(4.0, -13.0);
        let pod_r = pt(4.0, 13.0);
        draw_circle(pod_l.x, pod_l.y, 3.4, accent);
        draw_circle(pod_r.x, pod_r.y, 3.4, accent);
    }

    // Crisp outer silhouette outline
    draw_line(nose.x, nose.y, left_wing.x, left_wing.y, 2.0, hull_edge);
    draw_line(nose.x, nose.y, right_wing.x, right_wing.y, 2.0, hull_edge);
    draw_line(left_wing.x, left_wing.y, tail.x, tail.y, 1.8, hull_edge);
    draw_line(right_wing.x, right_wing.y, tail.x, tail.y, 1.8, hull_edge);

    // Glowing cockpit canopy
    if !ghost_only {
        let c_top = pt(10.0, 0.0);
        let c_l = pt(-2.0, -4.2);
        let c_r = pt(-2.0, 4.2);
        draw_triangle(c_top, c_l, c_r, with_alpha(accent, 0.85));
        draw_circle(pos.x + dir.x * 3.0, pos.y + dir.y * 3.0, 2.5, WHITE);

        // Muzzle flash
        if muzzle_flash > 0.05 {
            let m = pt(24.0, 0.0);
            draw_circle(m.x, m.y, 9.0 * muzzle_flash, with_alpha(accent, 0.48 * muzzle_flash));
            draw_circle(m.x, m.y, 4.2 * muzzle_flash, with_alpha(WHITE, 0.85 * muzzle_flash));
        }

        // Hexagonal energy shield aura
        if shield_ratio > 0.02 || shield_flash > 0.02 {
            let alpha = (0.10 * shield_ratio + shield_flash * 0.55).clamp(0.0, 0.78);
            let shield_col = lerp_color(NEON_CYAN, WHITE, shield_flash * 0.6);
            draw_poly_lines(
                pos.x,
                pos.y,
                6,
                26.0 + shield_flash * 3.0,
                time * 24.0,
                1.5 + shield_flash * 2.2,
                with_alpha(shield_col, alpha),
            );
            if shield_flash > 0.05 {
                draw_circle(pos.x, pos.y, 25.0, with_alpha(NEON_CYAN, shield_flash * 0.16));
            }
        }
    }
}

fn draw_interceptor_flare(flare: &InterceptorFlare, offset: Vec2) {
    if flare.trail.len() >= 2 {
        for idx in 1..flare.trail.len() {
            let a = idx as f32 / flare.trail.len() as f32;
            let p0 = flare.trail[idx - 1] + offset;
            let p1 = flare.trail[idx] + offset;
            draw_line(
                p0.x,
                p0.y,
                p1.x,
                p1.y,
                2.0 + a * 4.5,
                with_alpha(NEON_GOLD, a * 0.52),
            );
            draw_line(
                p0.x,
                p0.y,
                p1.x,
                p1.y,
                1.0 + a * 1.8,
                with_alpha(WHITE, a * 0.8),
            );
        }
    }

    let pos = flare.pos + offset;
    draw_circle(pos.x, pos.y, 11.0, with_alpha(NEON_GOLD, 0.30));
    draw_circle(pos.x, pos.y, 5.2, NEON_GOLD);
    draw_circle(pos.x, pos.y, 2.6, WHITE);
}

fn draw_player_bolt(bolt: &PlayerLaserBolt, offset: Vec2) {
    // Luminous ribbon trail
    if bolt.trail.len() >= 2 {
        for idx in 1..bolt.trail.len() {
            let a = idx as f32 / bolt.trail.len() as f32;
            let p0 = bolt.trail[idx - 1] + offset;
            let p1 = bolt.trail[idx] + offset;
            draw_line(
                p0.x,
                p0.y,
                p1.x,
                p1.y,
                bolt.width * (0.45 + a * 0.9),
                with_alpha(bolt.color, a * 0.48),
            );
            draw_line(
                p0.x,
                p0.y,
                p1.x,
                p1.y,
                bolt.width * (0.18 + a * 0.35),
                with_alpha(bolt.core_color, a * 0.78),
            );
        }
    }

    let pos = bolt.pos + offset;
    let dir = bolt.vel.normalize_or_zero();
    let tail = pos - dir * (14.0 + bolt.width * 1.4);

    // 3-layer neon glow: soft outer halo, mid plasma body, razor-white core
    draw_line(tail.x, tail.y, pos.x, pos.y, bolt.width * 2.4, with_alpha(bolt.color, 0.22));
    draw_line(tail.x, tail.y, pos.x, pos.y, bolt.width * 1.2, bolt.color);
    draw_line(tail.x, tail.y, pos.x, pos.y, bolt.width * 0.48, bolt.core_color);
    draw_circle(pos.x, pos.y, bolt.width * 0.9, with_alpha(bolt.color, 0.55));
    draw_circle(pos.x, pos.y, bolt.width * 0.42, WHITE);
}

fn draw_neon_beam_segment(
    origin: Vec2,
    end: Vec2,
    width: f32,
    color: Color,
    core: Color,
    intensity: f32,
    time: f32,
) {
    let pulse = 1.0 + (time * 48.0).sin() * 0.14;
    let w = width * pulse;
    draw_line(origin.x, origin.y, end.x, end.y, w * 2.8, with_alpha(color, 0.16 * intensity));
    draw_line(origin.x, origin.y, end.x, end.y, w * 1.55, with_alpha(color, 0.42 * intensity));
    draw_line(origin.x, origin.y, end.x, end.y, w * 0.92, with_alpha(color, 0.95 * intensity));
    draw_line(origin.x, origin.y, end.x, end.y, w * 0.40, with_alpha(core, intensity));

    // Undulating plasma energy wave along beam shaft
    let delta = end - origin;
    let len = delta.length();
    if len > 24.0 {
        let steps = ((len / 34.0) as usize).clamp(4, 26);
        let dir = delta / len;
        let perp = vec2(-dir.y, dir.x);
        let mut prev = origin;
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let wave = (t * 22.0 - time * 36.0).sin() * (w * 0.55);
            let next = origin + delta * t + perp * wave;
            draw_line(prev.x, prev.y, next.x, next.y, (w * 0.22).max(1.2), with_alpha(WHITE, 0.55 * intensity));
            prev = next;
        }
    }
}

fn draw_lightning_arc(arc: &LightningArc, offset: Vec2) {
    let a = (arc.life / arc.max_life).clamp(0.0, 1.0);
    for idx in 1..arc.points.len() {
        let p0 = arc.points[idx - 1] + offset;
        let p1 = arc.points[idx] + offset;
        draw_line(p0.x, p0.y, p1.x, p1.y, arc.width * 2.4, with_alpha(arc.color, a * 0.32));
        draw_line(p0.x, p0.y, p1.x, p1.y, arc.width, with_alpha(arc.color, a));
        draw_line(p0.x, p0.y, p1.x, p1.y, arc.width * 0.42, with_alpha(WHITE, a));
    }
}

fn draw_enemy_telegraph(e: &Enemy, offset: Vec2, time: f32) {
    let progress = 1.0 - (e.telegraph_timer / e.telegraph_duration.max(0.01)).clamp(0.0, 1.0);
    let flicker = 0.45 + 0.55 * (time * 38.0).sin().abs();

    if e.kind == EnemyKind::DreadnoughtBoss {
        for side in [-1.0f32, 1.0] {
            let emitter = e.pos + vec2(side * 54.0, 26.0) + offset;
            let end = emitter + vec2(side * 120.0, 1000.0);
            draw_line(
                emitter.x,
                emitter.y,
                end.x,
                end.y,
                1.5 + progress * 3.5,
                with_alpha(NEON_MAGENTA, (0.25 + progress * 0.65) * flicker),
            );
            draw_circle(emitter.x, emitter.y, 7.0 + progress * 14.0, with_alpha(NEON_MAGENTA, 0.5 * flicker));
            draw_circle(emitter.x, emitter.y, 4.0 + progress * 6.0, WHITE);
        }
    } else {
        let dir = (e.telegraph_target - e.pos).normalize_or_zero();
        let start = e.pos + dir * 18.0 + offset;
        let end = start + dir * 1200.0;
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            1.2 + progress * 2.4,
            with_alpha(NEON_CRIMSON, (0.28 + progress * 0.65) * flicker),
        );
        draw_circle(start.x, start.y, 4.0 + progress * 8.0, with_alpha(NEON_CRIMSON, 0.6));
    }
}

fn draw_enemy(e: &Enemy, offset: Vec2, time: f32) {
    let pos = e.pos + offset;
    let chilled = e.slow_timer > 0.0;

    let base_col = match e.kind {
        EnemyKind::Swarmer => NEON_CRIMSON,
        EnemyKind::ViperSniper => NEON_MAGENTA,
        EnemyKind::AegisCruiser => NEON_ORANGE,
        EnemyKind::NovaMine => NEON_VIOLET,
        EnemyKind::OrbitalTurret => NEON_GOLD,
        EnemyKind::DreadnoughtBoss => NEON_MAGENTA,
    };
    let mut col = if chilled {
        lerp_color(base_col, NEON_CYAN, 0.55)
    } else {
        base_col
    };
    col = lerp_color(col, WHITE, e.hit_flash);

    // Elite Overcharged enemy aura (Wave 5+)
    if e.elite {
        let pulse = 1.0 + (time * 8.0 + e.phase_offset).sin() * 0.1;
        draw_circle(pos.x, pos.y, (e.radius + 9.0) * pulse, with_alpha(NEON_GOLD, 0.14));
        draw_poly_lines(
            pos.x,
            pos.y,
            6,
            (e.radius + 10.0) * pulse,
            -time * 48.0,
            2.0,
            with_alpha(NEON_GOLD, 0.78),
        );
    }

    match e.kind {
        EnemyKind::Swarmer => {
            let dir = vec2(e.aim_angle.cos(), e.aim_angle.sin());
            let perp = vec2(-dir.y, dir.x);
            let nose = pos + dir * 18.0;
            let lw = pos - dir * 12.0 - perp * 16.0;
            let rw = pos - dir * 12.0 + perp * 16.0;
            let tail = pos - dir * 5.0;
            draw_triangle(nose, lw, tail, with_alpha(col, 0.25));
            draw_triangle(nose, tail, rw, with_alpha(col, 0.25));
            draw_line(nose.x, nose.y, lw.x, lw.y, 2.1, col);
            draw_line(nose.x, nose.y, rw.x, rw.y, 2.1, col);
            draw_line(lw.x, lw.y, tail.x, tail.y, 1.8, col);
            draw_line(rw.x, rw.y, tail.x, tail.y, 1.8, col);
            draw_circle(pos.x, pos.y, 3.2, WHITE);
        }
        EnemyKind::ViperSniper => {
            let dir = vec2(e.aim_angle.cos(), e.aim_angle.sin());
            let perp = vec2(-dir.y, dir.x);
            let nose = pos + dir * 24.0;
            let lw = pos - dir * 14.0 - perp * 14.0;
            let rw = pos - dir * 14.0 + perp * 14.0;
            draw_triangle(nose, lw, rw, Color::new(0.14, 0.04, 0.14, 0.92));
            draw_line(nose.x, nose.y, lw.x, lw.y, 2.2, col);
            draw_line(nose.x, nose.y, rw.x, rw.y, 2.2, col);
            draw_line(lw.x, lw.y, rw.x, rw.y, 2.0, col);
            draw_circle(pos.x + dir.x * 6.0, pos.y + dir.y * 6.0, 4.5, col);
        }
        EnemyKind::AegisCruiser => {
            draw_poly(pos.x, pos.y, 6, e.radius, 30.0, Color::new(0.14, 0.07, 0.05, 0.92));
            draw_poly_lines(pos.x, pos.y, 6, e.radius, 30.0, 2.5, col);
            draw_poly_lines(pos.x, pos.y, 3, e.radius * 0.55, time * 55.0, 1.8, NEON_GOLD);
            if e.shield > 0.5 {
                let s_alpha = 0.25 + 0.55 * (e.shield / e.max_shield.max(1.0));
                draw_poly_lines(pos.x, pos.y, 6, e.radius + 7.0, time * 25.0, 2.5, with_alpha(NEON_CYAN, s_alpha));
            }
        }
        EnemyKind::NovaMine => {
            let pulse = 1.0 + (time * 8.0 + e.phase_offset).sin() * 0.14;
            draw_circle(pos.x, pos.y, e.radius * 1.2 * pulse, with_alpha(col, 0.18));
            draw_poly_lines(pos.x, pos.y, 4, e.radius * pulse, time * 75.0, 2.4, col);
            draw_poly_lines(pos.x, pos.y, 4, e.radius * 0.68 * pulse, -time * 75.0 + 45.0, 2.0, NEON_MAGENTA);
            draw_circle(pos.x, pos.y, 4.5, WHITE);
        }
        EnemyKind::OrbitalTurret => {
            draw_poly(pos.x, pos.y, 8, e.radius, time * 28.0, Color::new(0.10, 0.08, 0.16, 0.92));
            draw_poly_lines(pos.x, pos.y, 8, e.radius, time * 28.0, 2.4, col);
            for k in 0..4 {
                let a = time * 2.2 + k as f32 * std::f32::consts::FRAC_PI_2;
                let p = pos + vec2(a.cos(), a.sin()) * (e.radius + 5.0);
                draw_line(pos.x, pos.y, p.x, p.y, 3.0, col);
                draw_circle(p.x, p.y, 3.5, WHITE);
            }
            draw_circle(pos.x, pos.y, 7.0, col);
        }
        EnemyKind::DreadnoughtBoss => {
            draw_boss_ship(e, pos, col, time);
        }
    }

    // Compact health bar for damaged non-boss enemies
    if e.kind != EnemyKind::DreadnoughtBoss && (e.hp < e.max_hp || e.shield < e.max_shield) {
        let bw = e.radius * 2.0;
        let bx = pos.x - bw * 0.5;
        let by = pos.y - e.radius - 11.0;
        draw_rectangle(bx, by, bw, 4.0, with_alpha(BG_VOID, 0.85));
        draw_rectangle(bx, by, bw * (e.hp / e.max_hp).clamp(0.0, 1.0), 4.0, col);
        if e.max_shield > 0.0 && e.shield > 0.0 {
            draw_rectangle(
                bx,
                by - 3.5,
                bw * (e.shield / e.max_shield).clamp(0.0, 1.0),
                2.5,
                NEON_CYAN,
            );
        }
    }
}

fn draw_boss_ship(e: &Enemy, pos: Vec2, accent: Color, time: f32) {
    let hull_fill = Color::new(0.09, 0.04, 0.14, 0.96);
    // Main armored fuselage
    let top = pos + vec2(0.0, -48.0);
    let bot = pos + vec2(0.0, 44.0);
    let lw_outer = pos + vec2(-96.0, -8.0);
    let rw_outer = pos + vec2(96.0, -8.0);
    let lw_bot = pos + vec2(-66.0, 34.0);
    let rw_bot = pos + vec2(66.0, 34.0);

    draw_triangle(top, lw_outer, bot, hull_fill);
    draw_triangle(top, bot, rw_outer, hull_fill);
    draw_triangle(lw_outer, lw_bot, bot, hull_fill);
    draw_triangle(rw_outer, bot, rw_bot, hull_fill);

    // Outer neon armor plating
    draw_line(top.x, top.y, lw_outer.x, lw_outer.y, 3.0, accent);
    draw_line(top.x, top.y, rw_outer.x, rw_outer.y, 3.0, accent);
    draw_line(lw_outer.x, lw_outer.y, lw_bot.x, lw_bot.y, 3.0, accent);
    draw_line(rw_outer.x, rw_outer.y, rw_bot.x, rw_bot.y, 3.0, accent);
    draw_line(lw_bot.x, lw_bot.y, bot.x, bot.y, 3.0, accent);
    draw_line(rw_bot.x, rw_bot.y, bot.x, bot.y, 3.0, accent);

    // Twin heavy laser pylons
    for side in [-1.0f32, 1.0] {
        let p = pos + vec2(side * 54.0, 26.0);
        draw_circle(p.x, p.y, 11.0, with_alpha(NEON_CRIMSON, 0.35));
        draw_poly_lines(p.x, p.y, 6, 9.5, time * 45.0 * side, 2.2, NEON_GOLD);
        draw_circle(p.x, p.y, 4.0, WHITE);
    }

    // Pulsing central reactor core
    let pulse = 1.0 + (time * 9.0).sin() * 0.14;
    draw_circle(pos.x, pos.y, 26.0 * pulse, with_alpha(accent, 0.25));
    draw_poly_lines(pos.x, pos.y, 6, 20.0 * pulse, time * 35.0, 2.5, accent);
    draw_poly_lines(pos.x, pos.y, 6, 12.0 * pulse, -time * 55.0, 2.0, NEON_CYAN);
    draw_circle(pos.x, pos.y, 7.0, WHITE);

    // Shield hex barrier if active
    if e.shield > 1.0 {
        let a = 0.22 + 0.45 * (e.shield / e.max_shield.max(1.0));
        draw_poly_lines(pos.x, pos.y, 8, 86.0, time * 14.0, 3.0, with_alpha(NEON_CYAN, a));
    }
}

fn draw_powerup(p: &PowerUp, offset: Vec2, time: f32) {
    let pos = p.pos + offset;
    let col = match p.kind {
        PowerUpKind::HullRepair => NEON_EMERALD,
        PowerUpKind::ShieldSurge => NEON_CYAN,
        PowerUpKind::OverdriveCell => NEON_MAGENTA,
        PowerUpKind::RapidOverclock => NEON_GOLD,
    };
    let r = 13.0 + p.pulse.sin() * 2.0;
    draw_circle(pos.x, pos.y, r * 1.65, with_alpha(col, 0.18));
    draw_poly(pos.x, pos.y, 4, r, time * 70.0, Color::new(0.04, 0.07, 0.14, 0.9));
    draw_poly_lines(pos.x, pos.y, 4, r, time * 70.0, 2.3, col);
    draw_circle(pos.x, pos.y, 4.2, WHITE);
}

fn draw_particles(particles: &[Particle], offset: Vec2) {
    for p in particles {
        let a = (p.life / p.max_life).clamp(0.0, 1.0);
        let pos = p.pos + offset;
        if p.spark {
            let tail = pos - p.vel * 0.032;
            draw_line(tail.x, tail.y, pos.x, pos.y, p.size * a, with_alpha(p.color, a));
            draw_circle(pos.x, pos.y, p.size * 0.45 * a, with_alpha(WHITE, a * 0.8));
        } else {
            draw_circle(pos.x, pos.y, p.size * a, with_alpha(p.color, a));
        }
    }
}

fn draw_aim_reticle(pos: Vec2, color: Color, heat: f32, time: f32) {
    let r = 13.0 + heat * 6.0;
    let col = if heat > 0.82 { NEON_ORANGE } else { color };
    draw_circle_lines(pos.x, pos.y, r, 1.4, with_alpha(col, 0.72));
    for k in 0..4 {
        let a = time * 1.4 + k as f32 * (TAU * 0.25);
        let p0 = pos + vec2(a.cos(), a.sin()) * (r - 4.0);
        let p1 = pos + vec2(a.cos(), a.sin()) * (r + 5.0);
        draw_line(p0.x, p0.y, p1.x, p1.y, 1.8, with_alpha(col, 0.9));
    }
    draw_circle(pos.x, pos.y, 2.0, WHITE);
}
