use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::audio::{SoundBank, SpaceTrack};
use crate::entities::{BuffKind, EnemyKind};
use crate::game::{Game, ScreenState};
use crate::laser_forge::{EmitterType, LaserMod, SPECTRUM_PRESETS};
use crate::palette::*;
use crate::renderer::{draw_forge_demo, draw_player_ship};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    None,
    LaunchSortie,
    LaunchCustomLaser,
    OpenForge,
    OpenSettings,
    CloseSettings,
    OpenIntel,
    BackToTitle,
    Resume,
    ToggleMute,
    ToggleMusic,
    SelectBuff(usize),
}

/// Draw a sleek sci-fi panel with beveled corner brackets and glowing header trim.
pub fn draw_chamfer_panel(rect: Rect, bg: Color, border: Color, accent: Color) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);

    // Subtle scanlines inside panel
    let mut y = rect.y + 4.0;
    while y < rect.y + rect.h {
        draw_line(rect.x + 2.0, y, rect.x + rect.w - 2.0, y, 1.0, Color::new(1.0, 1.0, 1.0, 0.018));
        y += 6.0;
    }

    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, border);

    // Glowing corner L-brackets
    let b = 12.0f32.min(rect.w * 0.2).min(rect.h * 0.25);
    let t = 2.4;
    // Top-left
    draw_line(rect.x, rect.y, rect.x + b, rect.y, t, accent);
    draw_line(rect.x, rect.y, rect.x, rect.y + b, t, accent);
    // Top-right
    draw_line(rect.x + rect.w - b, rect.y, rect.x + rect.w, rect.y, t, accent);
    draw_line(rect.x + rect.w, rect.y, rect.x + rect.w, rect.y + b, t, accent);
    // Bottom-left
    draw_line(rect.x, rect.y + rect.h - b, rect.x, rect.y + rect.h, t, accent);
    draw_line(rect.x, rect.y + rect.h, rect.x + b, rect.y + rect.h, t, accent);
    // Bottom-right
    draw_line(rect.x + rect.w - b, rect.y + rect.h, rect.x + rect.w, rect.y + rect.h, t, accent);
    draw_line(rect.x + rect.w, rect.y + rect.h - b, rect.x + rect.w, rect.y + rect.h, t, accent);
}

fn sci_fi_button(rect: Rect, label: &str, sublabel: Option<&str>, accent: Color, active: bool) -> bool {
    let mouse = Vec2::from(mouse_position());
    let hovered = rect.contains(mouse);
    let clicked = hovered && is_mouse_button_pressed(MouseButton::Left);

    let bg = if active {
        with_alpha(accent, 0.26)
    } else if hovered {
        with_alpha(accent, 0.19)
    } else {
        PANEL_BG
    };
    let border = if hovered || active {
        accent
    } else {
        with_alpha(accent, 0.48)
    };

    draw_chamfer_panel(rect, bg, border, if hovered || active { WHITE } else { accent });

    if hovered {
        draw_rectangle(rect.x, rect.y, 4.0, rect.h, accent);
    }

    let font_size = if sublabel.is_some() { 22.0 } else { 18.0 };
    let dims = measure_text(label, None, font_size as u16, 1.0);
    let text_y = if sublabel.is_some() {
        rect.y + rect.h * 0.48
    } else {
        rect.y + rect.h * 0.5 + dims.height * 0.34
    };
    draw_text(
        label,
        rect.x + (rect.w - dims.width) * 0.5,
        text_y,
        font_size,
        if hovered || active { WHITE } else { TEXT_PRIMARY },
    );

    if let Some(sub) = sublabel {
        let sd = measure_text(sub, None, 13, 1.0);
        draw_text(
            sub,
            rect.x + (rect.w - sd.width) * 0.5,
            rect.y + rect.h * 0.78,
            13.0,
            with_alpha(accent, 0.9),
        );
    }

    clicked
}

fn sci_fi_slider(rect: Rect, label: &str, value: &mut f32, min: f32, max: f32, accent: Color, display: &str) -> bool {
    let mut changed = false;
    draw_text(label, rect.x, rect.y + 13.0, 15.0, TEXT_MUTED);
    let vd = measure_text(display, None, 15, 1.0);
    draw_text(display, rect.x + rect.w - vd.width, rect.y + 13.0, 15.0, accent);

    let track = Rect::new(rect.x, rect.y + 22.0, rect.w, 12.0);
    let hit_rect = Rect::new(track.x - 6.0, track.y - 8.0, track.w + 12.0, track.h + 16.0);
    let mouse = Vec2::from(mouse_position());
    if hit_rect.contains(mouse) && is_mouse_button_down(MouseButton::Left) {
        let t = ((mouse.x - track.x) / track.w).clamp(0.0, 1.0);
        let new_val = min + t * (max - min);
        if (new_val - *value).abs() > 1e-4 {
            *value = new_val;
            changed = true;
        }
    }

    let frac = ((*value - min) / (max - min).max(1e-4)).clamp(0.0, 1.0);
    draw_rectangle(track.x, track.y + 3.0, track.w, 6.0, Color::new(0.08, 0.13, 0.24, 0.95));
    draw_rectangle(track.x, track.y + 3.0, track.w * frac, 6.0, accent);
    draw_rectangle_lines(track.x, track.y + 3.0, track.w, 6.0, 1.0, with_alpha(accent, 0.55));

    let knob_x = track.x + track.w * frac;
    draw_circle(knob_x, track.y + 6.0, 7.5, with_alpha(accent, 0.35));
    draw_circle(knob_x, track.y + 6.0, 4.5, WHITE);

    changed
}

fn draw_segmented_bar(rect: Rect, ratio: f32, segments: usize, fill: Color, bg: Color) {
    let gap = 3.0;
    let seg_w = (rect.w - gap * (segments.saturating_sub(1)) as f32) / segments.max(1) as f32;
    let active_f = ratio.clamp(0.0, 1.0) * segments as f32;
    for i in 0..segments {
        let sx = rect.x + i as f32 * (seg_w + gap);
        let seg_fill = (active_f - i as f32).clamp(0.0, 1.0);
        draw_rectangle(sx, rect.y, seg_w, rect.h, bg);
        if seg_fill > 0.01 {
            draw_rectangle(sx, rect.y, seg_w * seg_fill, rect.h, fill);
        }
    }
}

pub fn draw_title_screen(game: &Game, audio: &SoundBank) -> UiAction {
    let w = game.width;
    let h = game.height;
    let cx = w * 0.5;

    // Animated hero showcase ship hovering above command buttons
    let hero_pos = vec2(cx, h * 0.24 + (game.time * 2.0).sin() * 8.0);
    let custom_col = game.custom_blueprint().primary_color();
    draw_circle(hero_pos.x, hero_pos.y, 74.0, with_alpha(custom_col, 0.08));
    draw_poly_lines(hero_pos.x, hero_pos.y, 6, 56.0, game.time * 18.0, 1.5, with_alpha(NEON_CYAN, 0.35));
    draw_poly_lines(hero_pos.x, hero_pos.y, 6, 68.0, -game.time * 12.0, 1.2, with_alpha(custom_col, 0.25));
    draw_player_ship(
        hero_pos,
        vec2((game.time * 0.8).sin() * 0.28, -1.0).normalize(),
        (game.time * 0.8).sin() * 0.45,
        custom_col,
        0.95,
        0.0,
        0.4,
        0.3,
        game.time,
        false,
    );

    // Stylized neon vector title
    let title = "HYPERION // VANGUARD";
    let td = measure_text(title, None, 54, 1.0);
    let ty = h * 0.42;
    draw_text(title, cx - td.width * 0.5 + 3.0, ty + 3.0, 54.0, with_alpha(NEON_MAGENTA, 0.55));
    draw_text(title, cx - td.width * 0.5 - 2.0, ty, 54.0, with_alpha(NEON_CYAN, 0.65));
    draw_text(title, cx - td.width * 0.5, ty, 54.0, WHITE);

    let sub = "CUSTOM LASER FORGE  •  TACTICAL ARCADE SHOOTER  •  BUILT IN RUST";
    let sd = measure_text(sub, None, 17, 1.0);
    draw_text(sub, cx - sd.width * 0.5, ty + 30.0, 17.0, with_alpha(NEON_CYAN, 0.88));

    // Action buttons
    let btn_w = 340.0;
    let bx = cx - btn_w * 0.5;
    let mut action = UiAction::None;

    if sci_fi_button(
        Rect::new(bx, ty + 62.0, btn_w, 64.0),
        "LAUNCH SORTIE",
        Some("ENTER COMBAT SECTOR WITH 5 LASER SYSTEMS"),
        NEON_CYAN,
        false,
    ) || is_key_pressed(KeyCode::Enter)
    {
        action = UiAction::LaunchSortie;
    }

    if sci_fi_button(
        Rect::new(bx, ty + 140.0, btn_w, 64.0),
        "LASER FORGE",
        Some(&format!("DESIGN CUSTOM BEAM • ACTIVE: {}", game.custom_blueprint().emitter.label())),
        custom_col,
        false,
    ) || is_key_pressed(KeyCode::F)
    {
        action = UiAction::OpenForge;
    }

    if sci_fi_button(
        Rect::new(bx, ty + 218.0, (btn_w - 10.0) * 0.5, 48.0),
        "SETTINGS & BGM",
        None,
        NEON_MAGENTA,
        false,
    ) {
        action = UiAction::OpenSettings;
    }

    if sci_fi_button(
        Rect::new(bx + (btn_w + 10.0) * 0.5, ty + 218.0, (btn_w - 10.0) * 0.5, 48.0),
        "HANGAR INTEL",
        None,
        NEON_GOLD,
        false,
    ) {
        action = UiAction::OpenIntel;
    }

    // Bottom telemetry strip
    let strip = Rect::new(cx - 420.0, h - 78.0, 840.0, 52.0);
    draw_chamfer_panel(strip, PANEL_BG_DARK, PANEL_BORDER, NEON_CYAN);
    let stats = format!(
        "HIGH SCORE: {:07}  |  BEST WAVE: {:02}  |  TRACK [B]: {}  |  AUDIO: {}",
        game.save.high_score,
        game.save.best_wave,
        audio.active_track.title(),
        if audio.muted { "OFF [M]" } else { "ON [M]" }
    );
    let st_d = measure_text(&stats, None, 16, 1.0);
    draw_text(
        &stats,
        strip.x + (strip.w - st_d.width) * 0.5,
        strip.y + 31.0,
        16.0,
        TEXT_PRIMARY,
    );

    action
}

pub fn draw_laser_forge_screen(game: &mut Game, dt: f32, audio: &SoundBank) -> UiAction {
    let w = game.width;
    let h = game.height;
    let pad = 26.0;
    let header_h = 62.0;

    // Header bar
    let header = Rect::new(pad, pad, w - pad * 2.0, header_h);
    let custom_col = game.custom_blueprint().primary_color();
    draw_chamfer_panel(header, PANEL_BG_DARK, with_alpha(custom_col, 0.7), custom_col);
    draw_text("LASER FORGE // CUSTOM WEAPON WORKSHOP", header.x + 22.0, header.y + 39.0, 28.0, WHITE);

    let mut action = UiAction::None;
    if sci_fi_button(
        Rect::new(header.x + header.w - 150.0, header.y + 11.0, 134.0, 40.0),
        "< BACK",
        None,
        TEXT_MUTED,
        false,
    ) || is_key_pressed(KeyCode::Escape)
    {
        game.persist_save();
        action = UiAction::BackToTitle;
    }

    let body_y = pad + header_h + 18.0;
    let body_h = h - body_y - pad;
    let left_w = (w * 0.49).clamp(430.0, 620.0);
    let left_rect = Rect::new(pad, body_y, left_w, body_h);
    let right_x = left_rect.x + left_rect.w + 20.0;
    let right_rect = Rect::new(right_x, body_y, (w - right_x - pad).max(260.0), body_h);

    // Left panel: Laser configuration controls
    draw_chamfer_panel(left_rect, PANEL_BG, PANEL_BORDER, custom_col);

    let mut modified = false;
    let mut y = left_rect.y + 22.0;
    let x = left_rect.x + 20.0;
    let inner_w = left_rect.w - 40.0;

    // 1. Emitter architecture chips
    draw_text("01 // EMITTER ARCHITECTURE", x, y + 12.0, 15.0, NEON_CYAN);
    y += 22.0;
    let chip_w = (inner_w - 16.0) / 3.0;
    for (idx, emitter) in EmitterType::ALL.iter().enumerate() {
        let col_i = idx % 3;
        let row_i = idx / 3;
        let r = Rect::new(x + col_i as f32 * (chip_w + 8.0), y + row_i as f32 * 40.0, chip_w, 34.0);
        let active = game.custom_blueprint().emitter == *emitter;
        if sci_fi_button(r, emitter.label(), None, custom_col, active) {
            game.custom_blueprint_mut().emitter = *emitter;
            audio.play_ui_click();
            modified = true;
        }
    }
    y += 88.0;
    draw_text(
        game.custom_blueprint().emitter.description(),
        x,
        y + 4.0,
        14.0,
        TEXT_MUTED,
    );
    y += 24.0;

    // 2. Spectrum Hue & quick color chips
    draw_text("02 // LASER SPECTRUM", x, y + 12.0, 15.0, NEON_CYAN);
    y += 22.0;
    let mut hue = game.custom_blueprint().hue;
    let hue_label = format!("{:.0}°", hue);
    if sci_fi_slider(
        Rect::new(x, y, inner_w, 38.0),
        "WAVELENGTH HUE",
        &mut hue,
        0.0,
        359.0,
        custom_col,
        &hue_label,
    ) {
        game.custom_blueprint_mut().hue = hue;
        modified = true;
    }
    y += 42.0;

    let swatch_w = (inner_w - 25.0) / 6.0;
    for (idx, (name, preset_hue)) in SPECTRUM_PRESETS.iter().enumerate() {
        let r = Rect::new(x + idx as f32 * (swatch_w + 5.0), y, swatch_w, 26.0);
        let sw_col = hsv_to_color(*preset_hue, 0.9, 1.0);
        let mouse = Vec2::from(mouse_position());
        let hov = r.contains(mouse);
        draw_rectangle(r.x, r.y, r.w, r.h, with_alpha(sw_col, if hov { 0.45 } else { 0.25 }));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, if hov { 2.0 } else { 1.2 }, sw_col);
        let td = measure_text(name, None, 12, 1.0);
        draw_text(name, r.x + (r.w - td.width) * 0.5, r.y + 17.0, 12.0, WHITE);
        if hov && is_mouse_button_pressed(MouseButton::Left) {
            game.custom_blueprint_mut().hue = *preset_hue;
            audio.play_ui_click();
            modified = true;
        }
    }
    y += 40.0;

    // 3. Caliber, Cadence & Barrel Array
    draw_text("03 // OPTICS & BARREL ARRAY", x, y + 12.0, 15.0, NEON_CYAN);
    y += 22.0;

    let mut caliber = game.custom_blueprint().caliber;
    let cal_label = format!("{:.2}x", caliber);
    if sci_fi_slider(
        Rect::new(x, y, inner_w, 36.0),
        "BEAM CALIBER (WIDTH & IMPACT)",
        &mut caliber,
        0.65,
        2.1,
        custom_col,
        &cal_label,
    ) {
        game.custom_blueprint_mut().caliber = caliber;
        modified = true;
    }
    y += 42.0;

    let mut cadence = game.custom_blueprint().cadence;
    let cad_label = format!("{:.2}x", cadence);
    if sci_fi_slider(
        Rect::new(x, y, inner_w, 36.0),
        "FIRE CADENCE (CYCLE SPEED)",
        &mut cadence,
        0.6,
        1.75,
        custom_col,
        &cad_label,
    ) {
        game.custom_blueprint_mut().cadence = cadence;
        modified = true;
    }
    y += 44.0;

    draw_text("BARREL CONFIGURATION", x, y + 14.0, 14.0, TEXT_MUTED);
    let barrel_opts: [u8; 4] = [1, 2, 3, 5];
    let bw = 64.0;
    for (idx, &count) in barrel_opts.iter().enumerate() {
        let r = Rect::new(x + inner_w - (4 - idx) as f32 * (bw + 6.0) + 6.0, y - 4.0, bw, 28.0);
        let active = game.custom_blueprint().barrels == count;
        if sci_fi_button(r, &format!("{}x", count), None, custom_col, active) {
            game.custom_blueprint_mut().barrels = count;
            audio.play_ui_click();
            modified = true;
        }
    }
    y += 38.0;

    // 4. Tactical Mod
    draw_text("04 // TACTICAL AUGMENT MOD", x, y + 12.0, 15.0, NEON_CYAN);
    y += 22.0;
    let mod_w = (inner_w - 16.0) / 3.0;
    for (idx, m) in LaserMod::ALL.iter().enumerate() {
        let col_i = idx % 3;
        let row_i = idx / 3;
        let r = Rect::new(x + col_i as f32 * (mod_w + 8.0), y + row_i as f32 * 38.0, mod_w, 32.0);
        let active = game.custom_blueprint().mod_type == *m;
        if sci_fi_button(r, m.label(), None, NEON_GOLD, active) {
            game.custom_blueprint_mut().mod_type = *m;
            audio.play_ui_click();
            modified = true;
        }
    }
    y += 80.0;
    draw_text(
        game.custom_blueprint().mod_type.description(),
        x,
        y + 4.0,
        14.0,
        NEON_GOLD,
    );

    if modified {
        game.persist_save();
    }

    // Bottom launch button on left panel
    let launch_btn = Rect::new(x, left_rect.y + left_rect.h - 62.0, inner_w, 46.0);
    if sci_fi_button(
        launch_btn,
        "EQUIP CUSTOM LASER [SLOT 5] & LAUNCH",
        None,
        NEON_EMERALD,
        false,
    ) {
        game.persist_save();
        action = UiAction::LaunchCustomLaser;
    }

    // Right panel: LIVE FIRING RANGE + Telemetry
    draw_chamfer_panel(right_rect, PANEL_BG_DARK, with_alpha(custom_col, 0.7), custom_col);
    draw_text(
        "LIVE FIRING CHAMBER // MOVE CURSOR INSIDE TO AIM",
        right_rect.x + 18.0,
        right_rect.y + 26.0,
        15.0,
        NEON_CYAN,
    );

    let chamber_rect = Rect::new(
        right_rect.x + 16.0,
        right_rect.y + 38.0,
        right_rect.w - 32.0,
        (right_rect.h - 178.0).max(200.0),
    );
    draw_rectangle(chamber_rect.x, chamber_rect.y, chamber_rect.w, chamber_rect.h, Color::new(0.018, 0.024, 0.055, 0.96));
    draw_rectangle_lines(chamber_rect.x, chamber_rect.y, chamber_rect.w, chamber_rect.h, 1.4, with_alpha(custom_col, 0.45));

    let bp_clone = game.custom_blueprint().clone();
    let metrics = bp_clone.metrics();
    game.forge_demo.update(dt, chamber_rect, &bp_clone, Vec2::from(mouse_position()));
    draw_forge_demo(&game.forge_demo, chamber_rect, bp_clone.primary_color());

    // Live weapon telemetry bars below firing chamber
    let spec_y = chamber_rect.y + chamber_rect.h + 18.0;
    let sx = right_rect.x + 20.0;
    let sw = right_rect.w - 40.0;

    let dps_ratio = (metrics.dps / 380.0).clamp(0.08, 1.0);
    draw_text(
        &format!("ESTIMATED DPS: {:.0}  (LIVE HIT DPS: {:.0})", metrics.dps, game.forge_demo.live_dps),
        sx,
        spec_y + 12.0,
        15.0,
        TEXT_PRIMARY,
    );
    draw_segmented_bar(
        Rect::new(sx, spec_y + 20.0, sw, 10.0),
        dps_ratio,
        24,
        custom_col,
        Color::new(0.08, 0.12, 0.22, 0.9),
    );

    draw_text(
        &format!("THERMAL LOAD: {:.0}%", metrics.heat_load * 100.0),
        sx,
        spec_y + 52.0,
        15.0,
        TEXT_PRIMARY,
    );
    draw_segmented_bar(
        Rect::new(sx, spec_y + 60.0, sw, 10.0),
        metrics.heat_load,
        24,
        if metrics.heat_load > 0.78 { NEON_ORANGE } else { NEON_GOLD },
        Color::new(0.08, 0.12, 0.22, 0.9),
    );

    draw_text(
        &format!("AREA COVERAGE: {:.0}%", metrics.coverage * 100.0),
        sx,
        spec_y + 92.0,
        15.0,
        TEXT_PRIMARY,
    );
    draw_segmented_bar(
        Rect::new(sx, spec_y + 100.0, sw, 10.0),
        metrics.coverage,
        24,
        NEON_EMERALD,
        Color::new(0.08, 0.12, 0.22, 0.9),
    );

    action
}

pub fn draw_intel_screen(game: &Game) -> UiAction {
    let w = game.width;
    let h = game.height;
    let panel = Rect::new(w * 0.5 - 430.0, 52.0, 860.0, h - 104.0);
    draw_chamfer_panel(panel, PANEL_BG_DARK, PANEL_BORDER, NEON_GOLD);

    draw_text("HANGAR INTEL // PILOT MANUAL & THREAT CODEX", panel.x + 28.0, panel.y + 44.0, 28.0, WHITE);

    let col1_x = panel.x + 30.0;
    let col2_x = panel.x + panel.w * 0.52;
    let mut y = panel.y + 90.0;

    draw_text("FLIGHT & WEAPON CONTROLS", col1_x, y, 18.0, NEON_CYAN);
    y += 28.0;
    let controls = [
        ("W A S D / ARROWS", "Thruster Navigation"),
        ("MOUSE CURSOR", "360° Precision Laser Aim"),
        ("LEFT CLICK / SPACE", "Fire Active Laser System"),
        ("SHIFT", "Phase Dash (Invulnerable Blink)"),
        ("Q", "Arm / Standby Auto-Flare Bomb Interceptor (Fires While Shooting)"),
        ("E / RIGHT CLICK", "Hyper Overdrive (Slow-Mo + Zero Heat)"),
        ("1 - 5 / SCROLL", "Switch Weapons (Slot 5 = Custom Forge)"),
        ("M / N / B", "Mute All / Toggle BGM / Next Space Track"),
        ("ESC / P", "Pause Combat"),
    ];
    for (k, v) in controls {
        draw_text(k, col1_x, y, 16.0, NEON_GOLD);
        draw_text(v, col1_x + 175.0, y, 16.0, TEXT_PRIMARY);
        y += 28.0;
    }

    let mut ey = panel.y + 90.0;
    draw_text("HOSTILE ARCHETYPES", col2_x, ey, 18.0, NEON_MAGENTA);
    ey += 28.0;
    let threats = [
        ("SWARMER INTERCEPTOR", "Agile sine-wave striker", NEON_CRIMSON),
        ("VIPER LASER SNIPER", "Locks crimson beam, then fires high-speed lance", NEON_MAGENTA),
        ("AEGIS SHIELD CRUISER", "Regenerating hexagonal energy barrier", NEON_ORANGE),
        ("PRISM NOVA MINE", "Detonates into an 8-way plasma burst", NEON_VIOLET),
        ("ORBITAL GUNSHIP", "Fires rotating 4-barrel energy spirals", NEON_GOLD),
        ("HYPERION DREADNOUGHT", "Wave 4/8/12 Boss with sweeping twin beams!", NEON_CYAN),
    ];
    for (name, desc, col) in threats {
        draw_text(name, col2_x, ey, 16.0, col);
        draw_text(desc, col2_x, ey + 18.0, 14.0, TEXT_MUTED);
        ey += 44.0;
    }

    let back_btn = Rect::new(panel.x + panel.w * 0.5 - 120.0, panel.y + panel.h - 68.0, 240.0, 46.0);
    if sci_fi_button(back_btn, "RETURN TO COMMAND DECK", None, NEON_CYAN, false)
        || is_key_pressed(KeyCode::Escape)
    {
        return UiAction::BackToTitle;
    }

    UiAction::None
}

pub fn draw_hud(game: &Game, audio: &SoundBank) -> UiAction {
    let w = game.width;
    let h = game.height;
    let weapon_col = game.active_blueprint().primary_color();

    // 1. Top-Left Pilot Telemetry Panel
    let tl = Rect::new(18.0, 16.0, 272.0, 134.0);
    draw_chamfer_panel(tl, PANEL_BG, PANEL_BORDER, NEON_CYAN);

    draw_text("HULL", tl.x + 14.0, tl.y + 23.0, 14.0, TEXT_MUTED);
    let hp_ratio = (game.player.hp / game.player.max_hp).clamp(0.0, 1.0);
    let hp_col = if hp_ratio < 0.3 { NEON_CRIMSON } else { NEON_EMERALD };
    draw_text(
        &format!("{:.0}/{:.0}", game.player.hp, game.player.max_hp),
        tl.x + 205.0,
        tl.y + 23.0,
        14.0,
        hp_col,
    );
    draw_segmented_bar(Rect::new(tl.x + 68.0, tl.y + 12.0, 130.0, 12.0), hp_ratio, 12, hp_col, Color::new(0.08, 0.12, 0.2, 0.9));

    draw_text("SHLD", tl.x + 14.0, tl.y + 47.0, 14.0, TEXT_MUTED);
    let sh_ratio = (game.player.shield / game.player.max_shield).clamp(0.0, 1.0);
    draw_text(
        &format!("{:.0}/{:.0}", game.player.shield, game.player.max_shield),
        tl.x + 205.0,
        tl.y + 47.0,
        14.0,
        NEON_CYAN,
    );
    draw_segmented_bar(Rect::new(tl.x + 68.0, tl.y + 36.0, 130.0, 12.0), sh_ratio, 12, NEON_CYAN, Color::new(0.08, 0.12, 0.2, 0.9));

    // Overdrive gauge
    let od_ratio = (game.player.overdrive / 100.0).clamp(0.0, 1.0);
    let od_ready = game.player.overdrive >= 100.0 && !game.player.is_overdrive_active();
    let od_label = if game.player.is_overdrive_active() {
        "OVERDRIVE ACTIVE!"
    } else if od_ready {
        "OVERDRIVE READY [E / RMB]"
    } else {
        "OVERDRIVE"
    };
    let od_col = if od_ready && (game.time * 8.0).sin() > 0.0 {
        WHITE
    } else {
        NEON_MAGENTA
    };
    draw_text(od_label, tl.x + 14.0, tl.y + 72.0, 13.0, od_col);
    draw_segmented_bar(Rect::new(tl.x + 14.0, tl.y + 78.0, 244.0, 9.0), od_ratio, 18, NEON_MAGENTA, Color::new(0.10, 0.08, 0.2, 0.9));

    // Automated Flare PDS status + cooldown bar
    let flare_cd_ratio = (1.0 - game.player.flare_cooldown / game.player.flare_max_cooldown.max(0.1)).clamp(0.0, 1.0);
    let (flare_label, flare_col) = if !game.player.flare_armed {
        ("FLARE PDS [Q]: STANDBY".to_string(), TEXT_MUTED)
    } else if game.player.flare_cooldown <= 0.0 {
        ("FLARE PDS [Q]: ARMED (ON FIRE)".to_string(), NEON_GOLD)
    } else {
        (
            format!("FLARE PDS [Q]: RELOAD {:.1}s", game.player.flare_cooldown),
            NEON_ORANGE,
        )
    };
    draw_text(&flare_label, tl.x + 14.0, tl.y + 102.0, 12.0, flare_col);
    draw_segmented_bar(
        Rect::new(tl.x + 14.0, tl.y + 107.0, 244.0, 6.0),
        if game.player.flare_armed { flare_cd_ratio } else { 0.0 },
        14,
        flare_col,
        Color::new(0.10, 0.09, 0.14, 0.9),
    );

    // Dash readiness indicator
    let dash_ready = game.player.dash_cooldown <= 0.0;
    let dash_txt = if dash_ready {
        "PHASE DASH [SHIFT]: READY"
    } else {
        "PHASE DASH: RECHARGING"
    };
    draw_text(dash_txt, tl.x + 14.0, tl.y + 127.0, 12.0, if dash_ready { NEON_CYAN } else { TEXT_MUTED });

    // 2. Top-Center Wave, Threat & Boss Bar
    let wave_box = Rect::new(w * 0.5 - 156.0, 16.0, 312.0, 44.0);
    draw_chamfer_panel(wave_box, PANEL_BG_DARK, PANEL_BORDER, NEON_CYAN);
    let w_txt = format!("SECTOR {:02} // WAVE {:02}", (game.wave - 1) / 4 + 1, game.wave);
    let wd = measure_text(&w_txt, None, 18, 1.0);
    draw_text(&w_txt, wave_box.x + (wave_box.w - wd.width) * 0.5, wave_box.y + 21.0, 18.0, WHITE);
    let sub_txt = format!(
        "THREAT {:.1}x   •   SHIP BUFFS: LVL {}",
        game.threat_level(),
        game.upgrades.total_buffs
    );
    let sd_w = measure_text(&sub_txt, None, 12, 1.0);
    draw_text(
        &sub_txt,
        wave_box.x + (wave_box.w - sd_w.width) * 0.5,
        wave_box.y + 37.0,
        12.0,
        if game.wave >= 5 { NEON_GOLD } else { NEON_CYAN },
    );

    if let Some(boss) = game.active_boss() {
        let tier = (game.wave / 4).max(1);
        let bbar = Rect::new(w * 0.5 - 240.0, 66.0, 480.0, 38.0);
        draw_chamfer_panel(bbar, PANEL_BG_DARK, NEON_MAGENTA, NEON_CRIMSON);
        draw_text(
            &format!("HYPERION DREADNOUGHT MK-{}", tier),
            bbar.x + 14.0,
            bbar.y + 16.0,
            13.0,
            NEON_MAGENTA,
        );
        let bhp = (boss.hp / boss.max_hp).clamp(0.0, 1.0);
        draw_segmented_bar(Rect::new(bbar.x + 14.0, bbar.y + 22.0, bbar.w - 28.0, 9.0), bhp, 30, NEON_CRIMSON, Color::new(0.14, 0.04, 0.1, 0.9));
    }

    // Dramatic Boss Warning Banner
    if game.boss_warning_timer > 0.0 {
        let tier = (game.wave / 4).max(1);
        let flash = 0.5 + 0.5 * (game.time * 12.0).sin();
        let banner = Rect::new(0.0, h * 0.34, w, 68.0);
        draw_rectangle(banner.x, banner.y, banner.w, banner.h, with_alpha(NEON_CRIMSON, 0.22 * flash));
        draw_line(0.0, banner.y, w, banner.y, 2.5, with_alpha(NEON_CRIMSON, 0.9));
        draw_line(0.0, banner.y + banner.h, w, banner.y + banner.h, 2.5, with_alpha(NEON_CRIMSON, 0.9));
        let warn = format!("WARNING // DREADNOUGHT MK-{} CAPITAL CLASS DETECTED", tier);
        let d = measure_text(&warn, None, 27, 1.0);
        draw_text(&warn, (w - d.width) * 0.5, banner.y + 43.0, 27.0, with_alpha(WHITE, 0.7 + 0.3 * flash));
    } else if game.wave_banner_timer > 0.0 {
        let a = (game.wave_banner_timer / 2.6).min(1.0);
        let txt = if game.wave >= 5 {
            format!("WAVE {:02} ENGAGED  //  ELITE SQUADS ACTIVE", game.wave)
        } else {
            format!("WAVE {:02} ENGAGED", game.wave)
        };
        let d = measure_text(&txt, None, 30, 1.0);
        draw_text(&txt, (w - d.width) * 0.5, h * 0.28, 30.0, with_alpha(NEON_CYAN, a * 0.88));
    }

    // 3. Top-Right Score & Combo Panel
    let tr = Rect::new(w - 268.0, 16.0, 250.0, 94.0);
    draw_chamfer_panel(tr, PANEL_BG, PANEL_BORDER, if game.combo >= 5 { NEON_GOLD } else { NEON_CYAN });
    let score_str = format!("{:08}", game.displayed_score.round() as u64);
    let sd = measure_text(&score_str, None, 30, 1.0);
    draw_text(&score_str, tr.x + tr.w - sd.width - 16.0, tr.y + 36.0, 30.0, WHITE);
    draw_text("SCORE", tr.x + 14.0, tr.y + 24.0, 13.0, TEXT_MUTED);

    let hi_str = format!("BEST {:08}", game.save.high_score);
    draw_text(&hi_str, tr.x + 14.0, tr.y + 54.0, 14.0, with_alpha(NEON_GOLD, 0.85));

    if game.combo > 1 {
        let mult = 1.0 + (game.combo.saturating_sub(1) as f32 * 0.15).min(4.0);
        let c_str = format!("x{:.1} COMBO ({})", mult, game.combo);
        draw_text(&c_str, tr.x + 14.0, tr.y + 78.0, 16.0, NEON_GOLD);
        let c_frac = (game.combo_timer / 3.6).clamp(0.0, 1.0);
        draw_rectangle(tr.x + 14.0, tr.y + 84.0, (tr.w - 28.0) * c_frac, 4.0, NEON_GOLD);
    } else {
        draw_text(
            if audio.muted {
                "[M] MUTED | [N] BGM | [ESC] PAUSE"
            } else if !audio.music_enabled {
                "[M] SFX ON | [N] BGM OFF | [ESC]"
            } else {
                "[M] MUTE | [N] BGM ON | [ESC]"
            },
            tr.x + 14.0,
            tr.y + 80.0,
            12.0,
            TEXT_MUTED,
        );
    }

    // 4. Bottom-Center Custom Laser Weapon Hotbar
    let slot_w = 104.0;
    let slot_gap = 8.0;
    let bar_w = slot_w * 5.0 + slot_gap * 4.0 + 20.0;
    let bar_rect = Rect::new(w * 0.5 - bar_w * 0.5, h - 68.0, bar_w, 54.0);
    draw_chamfer_panel(bar_rect, PANEL_BG_DARK, PANEL_BORDER, weapon_col);

    // Thermal Heat strip across top of weapon bar
    let heat_col = if game.player.overheated {
        NEON_CRIMSON
    } else if game.player.heat > 0.72 {
        NEON_ORANGE
    } else {
        weapon_col
    };
    draw_rectangle(
        bar_rect.x + 10.0,
        bar_rect.y + 4.0,
        (bar_rect.w - 20.0) * game.player.heat.clamp(0.0, 1.0),
        3.5,
        heat_col,
    );

    for i in 0..5 {
        let sx = bar_rect.x + 10.0 + i as f32 * (slot_w + slot_gap);
        let sr = Rect::new(sx, bar_rect.y + 11.0, slot_w, 36.0);
        let bp = &game.loadout[i];
        let col = bp.primary_color();
        let active = game.player.active_slot == i;
        draw_rectangle(
            sr.x,
            sr.y,
            sr.w,
            sr.h,
            if active { with_alpha(col, 0.25) } else { Color::new(0.05, 0.08, 0.16, 0.85) },
        );
        draw_rectangle_lines(sr.x, sr.y, sr.w, sr.h, if active { 2.0 } else { 1.0 }, if active { col } else { with_alpha(col, 0.35) });
        let tag = if i == 4 { "5 CUSTOM" } else { "" };
        let label = if i == 4 {
            tag.to_string()
        } else {
            format!("{} {}", i + 1, bp.emitter.short_label())
        };
        let ld = measure_text(&label, None, 14, 1.0);
        draw_text(&label, sr.x + (sr.w - ld.width) * 0.5, sr.y + 23.0, 14.0, if active { WHITE } else { col });
    }

    // 5. Bottom-Right Live Tactical Radar Minimap
    draw_tactical_radar(game, vec2(w - 78.0, h - 78.0), 56.0);

    UiAction::None
}

fn draw_tactical_radar(game: &Game, center: Vec2, radius: f32) {
    draw_circle(center.x, center.y, radius, PANEL_BG_DARK);
    draw_circle_lines(center.x, center.y, radius, 1.6, with_alpha(NEON_CYAN, 0.65));
    draw_circle_lines(center.x, center.y, radius * 0.55, 1.0, with_alpha(NEON_CYAN, 0.22));
    draw_line(center.x - radius, center.y, center.x + radius, center.y, 1.0, with_alpha(NEON_CYAN, 0.18));
    draw_line(center.x, center.y - radius, center.x, center.y + radius, 1.0, with_alpha(NEON_CYAN, 0.18));

    // Rotating radar sweep line
    let sweep = (game.time * 2.4) % TAU;
    let tip = center + vec2(sweep.cos(), sweep.sin()) * radius;
    draw_line(center.x, center.y, tip.x, tip.y, 1.6, with_alpha(NEON_EMERALD, 0.65));

    let map_pos = |world: Vec2| -> Vec2 {
        let nx = ((world.x / game.width.max(1.0)) * 2.0 - 1.0).clamp(-0.92, 0.92);
        let ny = ((world.y / game.height.max(1.0)) * 2.0 - 1.0).clamp(-0.92, 0.92);
        let v = vec2(nx, ny);
        let clamped = if v.length() > 0.92 { v.normalize() * 0.92 } else { v };
        center + clamped * radius
    };

    for p in &game.powerups {
        let rp = map_pos(p.pos);
        draw_circle(rp.x, rp.y, 2.2, NEON_EMERALD);
    }
    for e in &game.enemies {
        let rp = map_pos(e.pos);
        let (r, c) = if e.kind == EnemyKind::DreadnoughtBoss {
            (4.5, NEON_MAGENTA)
        } else {
            (2.4, NEON_CRIMSON)
        };
        draw_circle(rp.x, rp.y, r, c);
    }
    let pp = map_pos(game.player.pos);
    draw_circle(pp.x, pp.y, 3.0, NEON_CYAN);
}

pub fn draw_pause_overlay(game: &Game, audio: &SoundBank) -> UiAction {
    draw_rectangle(0.0, 0.0, game.width, game.height, Color::new(0.01, 0.02, 0.05, 0.68));
    let box_rect = Rect::new(game.width * 0.5 - 205.0, game.height * 0.5 - 205.0, 410.0, 410.0);
    draw_chamfer_panel(box_rect, PANEL_BG_DARK, NEON_CYAN, NEON_CYAN);

    let title = "SYSTEM PAUSED";
    let td = measure_text(title, None, 32, 1.0);
    draw_text(title, box_rect.x + (box_rect.w - td.width) * 0.5, box_rect.y + 50.0, 32.0, WHITE);

    let bx = box_rect.x + 36.0;
    let bw = box_rect.w - 72.0;
    if sci_fi_button(Rect::new(bx, box_rect.y + 78.0, bw, 46.0), "RESUME SORTIE", None, NEON_EMERALD, false) {
        return UiAction::Resume;
    }
    if sci_fi_button(Rect::new(bx, box_rect.y + 134.0, bw, 44.0), "OPEN LASER FORGE", None, NEON_MAGENTA, false) {
        return UiAction::OpenForge;
    }
    if sci_fi_button(Rect::new(bx, box_rect.y + 188.0, bw, 44.0), "SETTINGS & SPACE MUSIC", None, NEON_CYAN, false) {
        return UiAction::OpenSettings;
    }
    if sci_fi_button(
        Rect::new(bx, box_rect.y + 242.0, bw, 42.0),
        if audio.music_enabled && !audio.muted { "SPACE SOUNDTRACK: ON [N]" } else { "SPACE SOUNDTRACK: OFF [N]" },
        None,
        NEON_GOLD,
        false,
    ) {
        return UiAction::ToggleMusic;
    }
    if sci_fi_button(
        Rect::new(bx, box_rect.y + 294.0, bw, 42.0),
        if audio.muted { "ALL AUDIO: MUTED [M]" } else { "ALL AUDIO: ACTIVE [M]" },
        None,
        TEXT_MUTED,
        false,
    ) {
        return UiAction::ToggleMute;
    }
    if sci_fi_button(Rect::new(bx, box_rect.y + 346.0, bw, 42.0), "ABORT TO COMMAND DECK", None, NEON_CRIMSON, false) {
        return UiAction::BackToTitle;
    }

    UiAction::None
}

pub fn draw_settings_screen(game: &mut Game, audio: &mut SoundBank) -> UiAction {
    let w = game.width;
    let h = game.height;
    let panel = Rect::new((w - 860.0).max(24.0) * 0.5, 42.0, (w - 48.0).min(860.0), h - 84.0);
    draw_chamfer_panel(panel, PANEL_BG_DARK, NEON_MAGENTA, NEON_CYAN);

    draw_text("SYSTEM SETTINGS // SPACE SOUNDTRACK JUKEBOX", panel.x + 28.0, panel.y + 44.0, 26.0, WHITE);

    let x = panel.x + 28.0;
    let inner_w = panel.w - 56.0;
    let mut y = panel.y + 78.0;
    let mut changed = false;

    // 01. Space Song Selector (4 tracks!)
    draw_text("01 // SELECT SPACE SOUNDTRACK (LIVE PREVIEW • CYCLE ANYTIME WITH [B])", x, y, 15.0, NEON_CYAN);
    y += 18.0;

    let card_w = (inner_w - 14.0) * 0.5;
    let card_h = 66.0;
    for (idx, track) in SpaceTrack::ALL.iter().enumerate() {
        let col_i = idx % 2;
        let row_i = idx / 2;
        let r = Rect::new(
            x + col_i as f32 * (card_w + 14.0),
            y + row_i as f32 * (card_h + 12.0),
            card_w,
            card_h,
        );
        let active = audio.active_track == *track;
        let accent = match track {
            SpaceTrack::NebulaDrive => NEON_CYAN,
            SpaceTrack::HypernovaOverdrive => NEON_CRIMSON,
            SpaceTrack::AstralDrift => NEON_VIOLET,
            SpaceTrack::CyberVortex => NEON_GOLD,
        };
        if sci_fi_button(r, track.title(), Some(track.subtitle()), accent, active) {
            audio.select_track(*track);
            audio.music_enabled = true;
            audio.muted = false;
            game.save.selected_track = *track;
            changed = true;
            audio.play_ui_click();
        }
    }
    y += (card_h + 12.0) * 2.0 + 18.0;

    // 02. Volume Sliders
    draw_text("02 // AUDIO MIXER", x, y, 15.0, NEON_CYAN);
    y += 18.0;

    let mut mvol = audio.music_volume;
    let mlbl = format!("{:.0}%", mvol * 100.0);
    if sci_fi_slider(
        Rect::new(x, y, inner_w, 38.0),
        "SPACE SOUNDTRACK VOLUME",
        &mut mvol,
        0.0,
        1.0,
        NEON_MAGENTA,
        &mlbl,
    ) {
        audio.music_volume = mvol;
        game.save.music_volume = mvol;
        changed = true;
    }
    y += 48.0;

    let mut svol = audio.sfx_volume;
    let slbl = format!("{:.0}%", svol * 100.0);
    if sci_fi_slider(
        Rect::new(x, y, inner_w, 38.0),
        "LASERS, EXPLOSIONS & FLARE SFX VOLUME",
        &mut svol,
        0.0,
        1.0,
        NEON_CYAN,
        &slbl,
    ) {
        audio.sfx_volume = svol;
        game.save.sfx_volume = svol;
        changed = true;
    }
    y += 52.0;

    // Quick audio & combat assist toggles
    let toggle_w = (inner_w - 24.0) / 3.0;
    if sci_fi_button(
        Rect::new(x, y, toggle_w, 42.0),
        if audio.music_enabled { "BGM: ENABLED [N]" } else { "BGM: DISABLED [N]" },
        None,
        NEON_MAGENTA,
        audio.music_enabled,
    ) {
        audio.music_enabled = !audio.music_enabled;
        audio.play_ui_click();
    }
    if sci_fi_button(
        Rect::new(x + toggle_w + 12.0, y, toggle_w, 42.0),
        if audio.muted { "MASTER: MUTED [M]" } else { "MASTER: ONLINE [M]" },
        None,
        NEON_GOLD,
        !audio.muted,
    ) {
        audio.muted = !audio.muted;
        audio.play_ui_click();
    }
    if sci_fi_button(
        Rect::new(x + (toggle_w + 12.0) * 2.0, y, toggle_w, 42.0),
        if game.save.flare_default_armed {
            "AUTO-FLARE: ARMED"
        } else {
            "AUTO-FLARE: MANUAL"
        },
        None,
        NEON_EMERALD,
        game.save.flare_default_armed,
    ) {
        game.save.flare_default_armed = !game.save.flare_default_armed;
        game.player.flare_armed = game.save.flare_default_armed;
        changed = true;
        audio.play_ui_click();
    }

    if changed {
        game.persist_save();
    }

    // Back button
    let back_rect = Rect::new(panel.x + panel.w * 0.5 - 140.0, panel.y + panel.h - 66.0, 280.0, 46.0);
    if sci_fi_button(back_rect, "SAVE & RETURN [ESC]", None, NEON_CYAN, false)
        || is_key_pressed(KeyCode::Escape)
    {
        game.persist_save();
        return UiAction::CloseSettings;
    }

    UiAction::None
}

pub fn draw_wave_buff_overlay(game: &Game) -> UiAction {
    let w = game.width;
    let h = game.height;
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.015, 0.025, 0.06, 0.78));

    let is_boss = game.cleared_boss_wave;
    let accent = if is_boss { NEON_GOLD } else { NEON_CYAN };
    let container = Rect::new((w - 940.0).max(20.0) * 0.5, h * 0.5 - 220.0, (w - 40.0).min(940.0), 440.0);
    draw_chamfer_panel(container, PANEL_BG_DARK, accent, accent);

    let header = if is_boss {
        format!("DREADNOUGHT DESTROYED! // SELECT MK-II BOSS BUFF (WAVE {:02})", game.wave + 1)
    } else {
        format!("WAVE {:02} CLEARED! // SELECT SHIP UPGRADE FOR WAVE {:02}", game.wave, game.wave + 1)
    };
    let hd = measure_text(&header, None, 26, 1.0);
    draw_text(&header, container.x + (container.w - hd.width) * 0.5, container.y + 46.0, 26.0, if is_boss { NEON_GOLD } else { WHITE });

    let sub = "CLICK AN UPGRADE CARD OR PRESS [1], [2], [3]  •  STACKS PERMANENTLY FOR THIS RUN";
    let sd = measure_text(sub, None, 14, 1.0);
    draw_text(sub, container.x + (container.w - sd.width) * 0.5, container.y + 72.0, 14.0, TEXT_MUTED);

    let gap = 18.0;
    let card_w = (container.w - 56.0 - gap * 2.0) / 3.0;
    let card_h = 250.0;
    let card_y = container.y + 98.0;
    let mouse = Vec2::from(mouse_position());

    for (idx, choice) in game.pending_buffs.iter().enumerate() {
        let cx = container.x + 28.0 + idx as f32 * (card_w + gap);
        let r = Rect::new(cx, card_y, card_w, card_h);
        let hovered = r.contains(mouse);

        let card_col = match choice.kind {
            BuffKind::PlasmaAmp => NEON_CRIMSON,
            BuffKind::HyperCycler => NEON_CYAN,
            BuffKind::ReinforcedHull => NEON_EMERALD,
            BuffKind::AegisCapacitor => Color::new(0.25, 0.78, 1.0, 1.0),
            BuffKind::FlareOverclock => NEON_GOLD,
            BuffKind::PhaseThrusters => NEON_VIOLET,
            BuffKind::OverdriveCore => NEON_MAGENTA,
            BuffKind::CritResonator => NEON_ORANGE,
        };
        let border_col = if choice.boss_tier { NEON_GOLD } else { card_col };
        let bg = if hovered {
            with_alpha(card_col, 0.24)
        } else {
            PANEL_BG
        };
        draw_chamfer_panel(r, bg, if hovered { WHITE } else { border_col }, border_col);

        // Hotkey pill & tier badge
        let key_tag = format!("[{}]", idx + 1);
        draw_text(&key_tag, r.x + 14.0, r.y + 26.0, 18.0, border_col);
        if choice.boss_tier {
            let btag = "BOSS MK-II";
            let bd = measure_text(btag, None, 13, 1.0);
            draw_text(btag, r.x + r.w - bd.width - 14.0, r.y + 24.0, 13.0, NEON_GOLD);
        }

        // Geometric neon emblem
        let icon_pos = vec2(r.x + r.w * 0.5, r.y + 84.0);
        draw_circle(icon_pos.x, icon_pos.y, 32.0, with_alpha(card_col, 0.16));
        draw_poly_lines(icon_pos.x, icon_pos.y, 6, 26.0, game.time * 25.0 + idx as f32 * 40.0, 2.2, card_col);
        draw_poly_lines(icon_pos.x, icon_pos.y, 3, 14.0, -game.time * 40.0, 2.0, WHITE);

        // Title & effect text
        let title = choice.kind.title();
        let td = measure_text(title, None, 19, 1.0);
        draw_text(title, r.x + (r.w - td.width) * 0.5, r.y + 148.0, 19.0, WHITE);

        let desc = choice.kind.stat_summary(choice.boss_tier);
        let dd = measure_text(desc, None, 14, 1.0);
        if dd.width <= r.w - 20.0 {
            draw_text(desc, r.x + (r.w - dd.width) * 0.5, r.y + 180.0, 14.0, card_col);
        } else {
            let parts: Vec<&str> = desc.split("  •  ").collect();
            for (li, part) in parts.iter().enumerate() {
                let pd = measure_text(part, None, 14, 1.0);
                draw_text(part, r.x + (r.w - pd.width) * 0.5, r.y + 176.0 + li as f32 * 20.0, 14.0, card_col);
            }
        }

        let cta = if hovered { ">> INSTALL UPGRADE <<" } else { "SELECT" };
        let cd = measure_text(cta, None, 14, 1.0);
        draw_text(cta, r.x + (r.w - cd.width) * 0.5, r.y + r.h - 20.0, 14.0, if hovered { WHITE } else { TEXT_MUTED });

        let key_pick = (idx == 0 && is_key_pressed(KeyCode::Key1))
            || (idx == 1 && is_key_pressed(KeyCode::Key2))
            || (idx == 2 && is_key_pressed(KeyCode::Key3));
        if (hovered && is_mouse_button_pressed(MouseButton::Left)) || key_pick {
            return UiAction::SelectBuff(idx);
        }
    }

    // Current Ship Build Telemetry Footer
    let foot = format!(
        "BUILD: DMG {:.0}%  |  FIRE RATE {:.0}%  |  CRIT {:.0}%  |  FLARE CD {:.1}s  |  MAX HULL {:.0}  |  MAX SHLD {:.0}",
        game.upgrades.damage_mult * 100.0,
        game.upgrades.fire_rate_mult * 100.0,
        game.upgrades.crit_chance * 100.0,
        game.player.flare_max_cooldown,
        game.player.max_hp,
        game.player.max_shield,
    );
    let fd = measure_text(&foot, None, 14, 1.0);
    draw_text(&foot, container.x + (container.w - fd.width) * 0.5, container.y + container.h - 28.0, 14.0, NEON_EMERALD);

    UiAction::None
}

pub fn draw_game_over_overlay(game: &Game) -> UiAction {
    draw_rectangle(0.0, 0.0, game.width, game.height, Color::new(0.02, 0.01, 0.04, 0.74));
    let box_rect = Rect::new(game.width * 0.5 - 245.0, game.height * 0.5 - 210.0, 490.0, 420.0);
    let accent = if game.new_high_score { NEON_GOLD } else { NEON_CRIMSON };
    draw_chamfer_panel(box_rect, PANEL_BG_DARK, accent, accent);

    let title = "AFTER-ACTION REPORT";
    let td = measure_text(title, None, 34, 1.0);
    draw_text(title, box_rect.x + (box_rect.w - td.width) * 0.5, box_rect.y + 52.0, 34.0, WHITE);

    if game.new_high_score {
        let badge = "NEW SECTOR HIGH SCORE!";
        let bd = measure_text(badge, None, 18, 1.0);
        draw_text(badge, box_rect.x + (box_rect.w - bd.width) * 0.5, box_rect.y + 82.0, 18.0, NEON_GOLD);
    }

    let stats = [
        ("FINAL SCORE", format!("{:08}", game.score), WHITE),
        ("HIGH SCORE", format!("{:08}", game.save.high_score), NEON_GOLD),
        ("SECTOR WAVE REACHED", format!("WAVE {:02}", game.wave), NEON_CYAN),
        ("HOSTILES DESTROYED", format!("{}", game.kills_this_run), NEON_EMERALD),
        ("PEAK COMBO STREAK", format!("{} KILLS", game.best_combo), NEON_MAGENTA),
    ];

    let mut sy = box_rect.y + 118.0;
    for (k, v, col) in stats {
        draw_text(k, box_rect.x + 36.0, sy, 16.0, TEXT_MUTED);
        let vd = measure_text(&v, None, 18, 1.0);
        draw_text(&v, box_rect.x + box_rect.w - vd.width - 36.0, sy, 18.0, col);
        sy += 30.0;
    }

    let bx = box_rect.x + 36.0;
    let bw = box_rect.w - 72.0;
    if sci_fi_button(Rect::new(bx, box_rect.y + 278.0, bw, 46.0), "RETRY SORTIE [ENTER]", None, NEON_CYAN, false)
        || is_key_pressed(KeyCode::Enter)
    {
        return UiAction::LaunchSortie;
    }
    let half = (bw - 12.0) * 0.5;
    if sci_fi_button(Rect::new(bx, box_rect.y + 336.0, half, 44.0), "LASER FORGE", None, NEON_MAGENTA, false) {
        return UiAction::OpenForge;
    }
    if sci_fi_button(Rect::new(bx + half + 12.0, box_rect.y + 336.0, half, 44.0), "COMMAND DECK", None, TEXT_MUTED, false) {
        return UiAction::BackToTitle;
    }

    UiAction::None
}

pub fn handle_ui_action(game: &mut Game, audio: &mut SoundBank, action: UiAction) {
    if action != UiAction::None {
        audio.play_ui_click();
    }
    match action {
        UiAction::None => {}
        UiAction::LaunchSortie => game.start_new_run(None),
        UiAction::LaunchCustomLaser => game.start_new_run(Some(4)),
        UiAction::OpenForge => game.state = ScreenState::LaserForge,
        UiAction::OpenSettings => {
            game.settings_return_state = game.state;
            game.state = ScreenState::Settings;
        }
        UiAction::CloseSettings => {
            game.state = game.settings_return_state;
        }
        UiAction::OpenIntel => game.state = ScreenState::Intel,
        UiAction::BackToTitle => game.state = ScreenState::Title,
        UiAction::Resume => game.state = ScreenState::Playing,
        UiAction::ToggleMute => audio.muted = !audio.muted,
        UiAction::ToggleMusic => audio.music_enabled = !audio.music_enabled,
        UiAction::SelectBuff(idx) => game.apply_buff_choice(idx, Some(audio)),
    }
}
