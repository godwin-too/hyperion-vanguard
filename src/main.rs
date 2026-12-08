mod audio;
mod background;
mod entities;
mod game;
mod laser_forge;
mod palette;
mod renderer;
mod ui;

use macroquad::prelude::*;

use crate::audio::SoundBank;
use crate::background::Starfield;
use crate::game::{Game, ScreenState};
use crate::renderer::draw_game_world;
use crate::ui::{
    draw_game_over_overlay, draw_hud, draw_intel_screen, draw_laser_forge_screen,
    draw_pause_overlay, draw_settings_screen, draw_title_screen, draw_wave_buff_overlay,
    handle_ui_action,
};

fn window_conf() -> Conf {
    Conf {
        window_title: "HYPERION // VANGUARD — Custom Laser Space Shooter".to_owned(),
        window_width: 1280,
        window_height: 800,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new(screen_width(), screen_height());
    let mut audio = SoundBank::init(
        game.save.selected_track,
        game.save.music_volume,
        game.save.sfx_volume,
    )
    .await;
    let mut starfield = Starfield::new(screen_width(), screen_height());

    loop {
        let dt = get_frame_time().min(0.05);
        let w = screen_width();
        let h = screen_height();
        game.width = w;
        game.height = h;

        // Global audio & space music toggles
        if is_key_pressed(KeyCode::M) {
            audio.muted = !audio.muted;
        }
        if is_key_pressed(KeyCode::N) {
            audio.music_enabled = !audio.music_enabled;
        }
        if is_key_pressed(KeyCode::B) {
            let next = audio.cycle_track();
            game.save.selected_track = next;
            game.persist_save();
            audio.play_ui_click();
            if game.state == ScreenState::Playing {
                game.spawn_floating_text(
                    vec2(game.width * 0.5, 118.0),
                    &format!("NOW PLAYING: {}", next.title()),
                    crate::palette::NEON_MAGENTA,
                    1.0,
                );
            }
        }

        // Dynamic space soundtrack volume by state
        let music_scale = match game.state {
            ScreenState::Playing => {
                if game.player.is_overdrive_active() {
                    1.0
                } else {
                    0.82
                }
            }
            ScreenState::Settings => 0.90,
            ScreenState::WaveBuff => 0.60,
            ScreenState::Paused => 0.35,
            ScreenState::GameOver => 0.45,
            _ => 0.65,
        };
        audio.update_music(music_scale);

        // Pause toggle during active gameplay
        if game.state == ScreenState::Playing
            && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P))
        {
            game.state = ScreenState::Paused;
            audio.play_ui_click();
        } else if game.state == ScreenState::Paused
            && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P))
        {
            game.state = ScreenState::Playing;
            audio.play_ui_click();
        }

        // Update background parallax & warp streaks
        let (speed_mult, warp_factor, od_ratio) = match game.state {
            ScreenState::Playing => {
                let od = if game.player.is_overdrive_active() { 1.0 } else { 0.0 };
                let warp = if game.player.dash_timer > 0.0 {
                    3.2
                } else if game.player.is_overdrive_active() {
                    2.2
                } else if game.wave_banner_timer > 1.8 {
                    2.0
                } else {
                    1.0
                };
                (warp, warp, od)
            }
            ScreenState::Paused => (0.15, 1.0, 0.0),
            _ => (0.75, 1.0, 0.0),
        };
        starfield.update(dt, speed_mult, w, h);
        starfield.draw(od_ratio, warp_factor);

        let action = match game.state {
            ScreenState::Title => {
                game.time += dt;
                draw_title_screen(&game, &audio)
            }
            ScreenState::LaserForge => {
                game.time += dt;
                draw_laser_forge_screen(&mut game, dt, &audio)
            }
            ScreenState::Settings => {
                game.time += dt;
                draw_settings_screen(&mut game, &mut audio)
            }
            ScreenState::Intel => {
                game.time += dt;
                draw_intel_screen(&game)
            }
            ScreenState::Playing => {
                game.update_playing(dt, &audio);
                draw_game_world(&game);
                draw_hud(&game, &audio)
            }
            ScreenState::WaveBuff => {
                game.time += dt;
                draw_game_world(&game);
                let _ = draw_hud(&game, &audio);
                draw_wave_buff_overlay(&game)
            }
            ScreenState::Paused => {
                draw_game_world(&game);
                let _ = draw_hud(&game, &audio);
                draw_pause_overlay(&game, &audio)
            }
            ScreenState::GameOver => {
                game.time += dt;
                draw_game_world(&game);
                draw_game_over_overlay(&game)
            }
        };

        handle_ui_action(&mut game, &mut audio, action);
        next_frame().await;
    }
}
