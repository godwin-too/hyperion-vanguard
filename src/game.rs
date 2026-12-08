use std::f32::consts::TAU;
use std::path::PathBuf;

use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

use crate::audio::{SoundBank, SpaceTrack};
use crate::entities::*;
use crate::laser_forge::{EmitterType, LaserBlueprint, LaserMod};
use crate::palette::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenState {
    Title,
    LaserForge,
    Settings,
    Intel,
    Playing,
    WaveBuff,
    Paused,
    GameOver,
}

fn default_track() -> SpaceTrack {
    SpaceTrack::NebulaDrive
}
fn default_music_volume() -> f32 {
    0.75
}
fn default_sfx_volume() -> f32 {
    0.85
}
fn default_flare_armed() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub high_score: u64,
    pub best_wave: u32,
    pub total_kills: u64,
    pub custom_laser: LaserBlueprint,
    #[serde(default = "default_track")]
    pub selected_track: SpaceTrack,
    #[serde(default = "default_music_volume")]
    pub music_volume: f32,
    #[serde(default = "default_sfx_volume")]
    pub sfx_volume: f32,
    #[serde(default = "default_flare_armed")]
    pub flare_default_armed: bool,
}

impl Default for SaveData {
    fn default() -> Self {
        let presets = LaserBlueprint::preset_loadout();
        Self {
            high_score: 0,
            best_wave: 1,
            total_kills: 0,
            custom_laser: presets[4].clone(),
            selected_track: default_track(),
            music_volume: default_music_volume(),
            sfx_volume: default_sfx_volume(),
            flare_default_armed: default_flare_armed(),
        }
    }
}

/// Interactive mini-arena used inside the Laser Forge UI so players see their
/// custom laser firing live with real particles, ricochets, beams, and DPS!
pub struct ForgeDemo {
    pub ship_pos: Vec2,
    pub aim_dir: Vec2,
    pub fire_cooldown: f32,
    pub target_pos: Vec2,
    pub target_hp: f32,
    pub target_max_hp: f32,
    pub target_flash: f32,
    pub target_slow: f32,
    pub orbiter_positions: [Vec2; 2],
    pub orbiter_flashes: [f32; 2],
    pub bolts: Vec<PlayerLaserBolt>,
    pub beams: Vec<ActiveBeam>,
    pub arcs: Vec<LightningArc>,
    pub particles: Vec<Particle>,
    pub shockwaves: Vec<Shockwave>,
    pub measured_damage: f32,
    pub damage_window: f32,
    pub live_dps: f32,
    pub time: f32,
}

impl ForgeDemo {
    pub fn new() -> Self {
        Self {
            ship_pos: vec2(220.0, 440.0),
            aim_dir: vec2(0.0, -1.0),
            fire_cooldown: 0.0,
            target_pos: vec2(220.0, 150.0),
            target_hp: 400.0,
            target_max_hp: 400.0,
            target_flash: 0.0,
            target_slow: 0.0,
            orbiter_positions: [vec2(120.0, 175.0), vec2(320.0, 175.0)],
            orbiter_flashes: [0.0, 0.0],
            bolts: Vec::new(),
            beams: Vec::new(),
            arcs: Vec::new(),
            particles: Vec::new(),
            shockwaves: Vec::new(),
            measured_damage: 0.0,
            damage_window: 0.0,
            live_dps: 0.0,
            time: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, rect: Rect, bp: &LaserBlueprint, mouse_pos: Vec2) {
        self.time += dt;
        self.beams.clear();

        self.ship_pos = vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.78);

        let slow_mult = if self.target_slow > 0.0 { 0.55 } else { 1.0 };
        self.target_slow = (self.target_slow - dt).max(0.0);
        self.target_flash = (self.target_flash - dt * 5.0).max(0.0);
        for f in &mut self.orbiter_flashes {
            *f = (*f - dt * 5.0).max(0.0);
        }

        let sway_x = (self.time * 1.15 * slow_mult).sin() * (rect.w * 0.22);
        let sway_y = (self.time * 2.1 * slow_mult).cos() * 16.0;
        self.target_pos = vec2(rect.x + rect.w * 0.5 + sway_x, rect.y + rect.h * 0.28 + sway_y);

        for i in 0..2 {
            let ang = self.time * (1.8 * slow_mult) + i as f32 * std::f32::consts::PI;
            self.orbiter_positions[i] =
                self.target_pos + vec2(ang.cos() * 88.0, ang.sin() * 44.0);
        }

        // Aim at mouse if inside test chamber, otherwise smoothly track holographic target
        let desired_target = if rect.contains(mouse_pos) {
            mouse_pos
        } else {
            self.target_pos
        };
        let to_target = desired_target - self.ship_pos;
        if to_target.length_squared() > 4.0 {
            self.aim_dir = to_target.normalize();
        }

        self.fire_cooldown -= dt;
        let metrics = bp.metrics();

        if bp.emitter == EmitterType::HyperBeam {
            let max_len = rect.h * 1.1;
            let ray_end = clamp_ray_to_rect(self.ship_pos, self.aim_dir, max_len, rect);
            let mut end = ray_end;
            let mut hit_target = false;

            if let Some(t) = ray_circle_hit(self.ship_pos, self.aim_dir, self.target_pos, 30.0) {
                if t > 0.0 && t < (ray_end - self.ship_pos).length() {
                    end = self.ship_pos + self.aim_dir * t;
                    hit_target = true;
                }
            }

            let barrels = bp.barrels.clamp(1, 5);
            let perp = vec2(-self.aim_dir.y, self.aim_dir.x);
            let beam_w = 5.0 + bp.caliber * 6.5;
            for b in 0..barrels {
                let offset = if barrels == 1 {
                    0.0
                } else {
                    (b as f32 - (barrels as f32 - 1.0) * 0.5) * 11.0
                };
                self.beams.push(ActiveBeam {
                    origin: self.ship_pos + self.aim_dir * 20.0 + perp * offset,
                    end: end + perp * (offset * 0.35),
                    width: if barrels > 1 { beam_w * 0.72 } else { beam_w },
                    color: bp.primary_color(),
                    core_color: bp.core_color(),
                    intensity: 1.0,
                    hit_something: hit_target,
                });
            }

            if hit_target {
                let dmg = metrics.dps * dt;
                self.apply_target_hit(end, dmg, bp);
                if self.fire_cooldown <= 0.0 {
                    self.fire_cooldown = 0.09;
                    if bp.mod_type == LaserMod::ChainArc {
                        self.spawn_demo_chain_arc(bp);
                    }
                    self.spawn_demo_sparks(end, bp.primary_color(), 3);
                }
            }
        } else if self.fire_cooldown <= 0.0 {
            self.fire_cooldown = metrics.fire_interval;
            spawn_bolts_for_blueprint(
                &mut self.bolts,
                self.ship_pos,
                self.aim_dir,
                bp,
                1.0,
                &metrics,
            );
        }

        // Update bolts inside test chamber
        let mut i = 0;
        while i < self.bolts.len() {
            let mut remove = false;
            {
                let bolt = &mut self.bolts[i];
                bolt.prev_pos = bolt.pos;
                bolt.life -= dt;
                bolt.helix_phase += dt * bolt.helix_freq;

                let mut step = bolt.vel * dt;
                if bolt.helix_amp > 0.01 {
                    let perp = vec2(-bolt.base_dir.y, bolt.base_dir.x);
                    step += perp * (bolt.helix_phase.cos() * bolt.helix_amp * dt * 10.0);
                }
                bolt.pos += step;
                bolt.trail.push(bolt.pos);
                if bolt.trail.len() > 10 {
                    bolt.trail.remove(0);
                }

                // Bounce off chamber walls for RicochetRail
                let mut bounced = false;
                if bolt.pos.x < rect.x + 6.0 || bolt.pos.x > rect.x + rect.w - 6.0 {
                    if bolt.bounces_left > 0 {
                        bolt.bounces_left -= 1;
                        bolt.vel.x = -bolt.vel.x;
                        bolt.base_dir = bolt.vel.normalize_or_zero();
                        bolt.pos.x = bolt.pos.x.clamp(rect.x + 7.0, rect.x + rect.w - 7.0);
                        bounced = true;
                    } else {
                        remove = true;
                    }
                }
                if bolt.pos.y < rect.y + 6.0 || bolt.pos.y > rect.y + rect.h - 6.0 {
                    if bolt.bounces_left > 0 {
                        bolt.bounces_left -= 1;
                        bolt.vel.y = -bolt.vel.y;
                        bolt.base_dir = bolt.vel.normalize_or_zero();
                        bolt.pos.y = bolt.pos.y.clamp(rect.y + 7.0, rect.y + rect.h - 7.0);
                        bounced = true;
                    } else {
                        remove = true;
                    }
                }
                if bounced {
                    let p = bolt.pos;
                    let c = bolt.color;
                    self.particles.push(Particle {
                        pos: p,
                        vel: vec2((self.time * 71.0).sin() * 90.0, (self.time * 43.0).cos() * 90.0),
                        color: c,
                        size: 3.5,
                        life: 0.22,
                        max_life: 0.22,
                        spark: true,
                    });
                }

                if bolt.life <= 0.0 {
                    remove = true;
                }
            }

            if !remove {
                let bolt_pos = self.bolts[i].pos;
                let bolt_prev = self.bolts[i].prev_pos;
                let hit_r = 30.0 + self.bolts[i].width * 0.5;
                if segment_circle_distance_sq(bolt_prev, bolt_pos, self.target_pos)
                    <= hit_r * hit_r
                {
                    let dmg = self.bolts[i].damage;
                    let col = self.bolts[i].color;
                    let mod_type = self.bolts[i].mod_type;
                    self.apply_target_hit(bolt_pos, dmg, bp);
                    self.spawn_demo_sparks(bolt_pos, col, 6);
                    if mod_type == LaserMod::ChainArc {
                        self.spawn_demo_chain_arc(bp);
                    }
                    if self.bolts[i].pierce_left > 0 {
                        self.bolts[i].pierce_left -= 1;
                    } else {
                        remove = true;
                    }
                }
            }

            if remove {
                self.bolts.swap_remove(i);
            } else {
                i += 1;
            }
        }

        // Update particles, arcs, shockwaves
        update_particles(&mut self.particles, dt);
        update_shockwaves(&mut self.shockwaves, dt);
        update_arcs(&mut self.arcs, dt);

        // Live DPS meter
        self.damage_window += dt;
        if self.damage_window >= 0.45 {
            self.live_dps = self.live_dps * 0.45 + (self.measured_damage / self.damage_window) * 0.55;
            self.measured_damage = 0.0;
            self.damage_window = 0.0;
        }
    }

    fn apply_target_hit(&mut self, pos: Vec2, dmg: f32, bp: &LaserBlueprint) {
        self.measured_damage += dmg;
        self.target_hp -= dmg;
        self.target_flash = 1.0;
        if bp.mod_type == LaserMod::CryoSlow {
            self.target_slow = 1.5;
        }
        if self.target_hp <= 0.0 {
            self.target_hp = self.target_max_hp;
            let ring_col = if bp.mod_type == LaserMod::VolatileNova {
                NEON_ORANGE
            } else {
                bp.primary_color()
            };
            self.shockwaves.push(Shockwave {
                pos: self.target_pos,
                radius: 12.0,
                max_radius: if bp.mod_type == LaserMod::VolatileNova {
                    125.0
                } else {
                    72.0
                },
                color: ring_col,
                life: 0.36,
                max_life: 0.36,
                thickness: 3.5,
            });
            self.spawn_demo_sparks(pos, ring_col, 14);
        }
    }

    fn spawn_demo_chain_arc(&mut self, bp: &LaserBlueprint) {
        for idx in 0..2 {
            let dst = self.orbiter_positions[idx];
            self.orbiter_flashes[idx] = 1.0;
            self.arcs.push(make_lightning_arc(
                self.target_pos,
                dst,
                lerp_color(bp.primary_color(), NEON_CYAN, 0.45),
                0.15,
                2.5,
            ));
        }
    }

    fn spawn_demo_sparks(&mut self, pos: Vec2, color: Color, count: usize) {
        for k in 0..count {
            let a = self.time * 17.0 + k as f32 * (TAU / count.max(1) as f32);
            let spd = 90.0 + ((k * 37) % 130) as f32;
            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos() * spd, a.sin() * spd),
                color,
                size: 2.2 + (k % 3) as f32 * 0.9,
                life: 0.26,
                max_life: 0.26,
                spark: true,
            });
        }
    }
}

pub struct Game {
    pub state: ScreenState,
    pub settings_return_state: ScreenState,
    pub width: f32,
    pub height: f32,
    pub time: f32,
    pub rng_state: u32,
    pub save: SaveData,
    pub loadout: [LaserBlueprint; 5],
    pub forge_demo: ForgeDemo,

    // Active run state
    pub player: Player,
    pub upgrades: RunUpgrades,
    pub pending_buffs: Vec<BuffChoice>,
    pub cleared_boss_wave: bool,
    pub bolts: Vec<PlayerLaserBolt>,
    pub active_beams: Vec<ActiveBeam>,
    pub arcs: Vec<LightningArc>,
    pub flares: Vec<InterceptorFlare>,
    pub enemies: Vec<Enemy>,
    pub enemy_projectiles: Vec<EnemyProjectile>,
    pub enemy_beams: Vec<EnemyBeamHazard>,
    pub powerups: Vec<PowerUp>,
    pub particles: Vec<Particle>,
    pub shockwaves: Vec<Shockwave>,
    pub floating_texts: Vec<FloatingText>,
    pub afterimages: Vec<AfterImage>,

    // Score, waves & game feel
    pub score: u64,
    pub displayed_score: f64,
    pub combo: u32,
    pub best_combo: u32,
    pub combo_timer: f32,
    pub kills_this_run: u32,
    pub wave: u32,
    pub wave_spawn_remaining: u32,
    pub wave_spawn_timer: f32,
    pub wave_banner_timer: f32,
    pub boss_warning_timer: f32,
    pub boss_spawned_for_wave: bool,
    pub new_high_score: bool,
    pub next_entity_id: u64,

    // Juice
    pub screen_shake: f32,
    pub hitstop_timer: f32,
    pub chromatic_flash: f32,
    pub beam_sound_timer: f32,
    pub using_mouse_aim: bool,
    pub last_mouse_pos: Vec2,
    pub mouse_reticle: Vec2,
}

impl Game {
    pub fn new(width: f32, height: f32) -> Self {
        let save = load_save_data();
        let mut loadout = LaserBlueprint::preset_loadout();
        loadout[4] = save.custom_laser.clone();

        Self {
            state: ScreenState::Title,
            settings_return_state: ScreenState::Title,
            width,
            height,
            time: 0.0,
            rng_state: 0xA5A5_1337,
            save,
            loadout,
            forge_demo: ForgeDemo::new(),
            player: Player::new(vec2(width * 0.5, height * 0.78)),
            upgrades: RunUpgrades::default(),
            pending_buffs: Vec::new(),
            cleared_boss_wave: false,
            bolts: Vec::new(),
            active_beams: Vec::new(),
            arcs: Vec::new(),
            flares: Vec::new(),
            enemies: Vec::new(),
            enemy_projectiles: Vec::new(),
            enemy_beams: Vec::new(),
            powerups: Vec::new(),
            particles: Vec::new(),
            shockwaves: Vec::new(),
            floating_texts: Vec::new(),
            afterimages: Vec::new(),
            score: 0,
            displayed_score: 0.0,
            combo: 0,
            best_combo: 0,
            combo_timer: 0.0,
            kills_this_run: 0,
            wave: 1,
            wave_spawn_remaining: 0,
            wave_spawn_timer: 0.0,
            wave_banner_timer: 0.0,
            boss_warning_timer: 0.0,
            boss_spawned_for_wave: false,
            new_high_score: false,
            next_entity_id: 1,
            screen_shake: 0.0,
            hitstop_timer: 0.0,
            chromatic_flash: 0.0,
            beam_sound_timer: 0.0,
            using_mouse_aim: false,
            last_mouse_pos: Vec2::ZERO,
            mouse_reticle: vec2(width * 0.5, height * 0.3),
        }
    }

    pub fn active_blueprint(&self) -> &LaserBlueprint {
        &self.loadout[self.player.active_slot.min(4)]
    }

    pub fn custom_blueprint(&self) -> &LaserBlueprint {
        &self.loadout[4]
    }

    pub fn custom_blueprint_mut(&mut self) -> &mut LaserBlueprint {
        &mut self.loadout[4]
    }

    pub fn persist_save(&mut self) {
        self.save.custom_laser = self.loadout[4].clone();
        let _ = write_save_data(&self.save);
    }

    pub fn start_new_run(&mut self, preferred_slot: Option<usize>) {
        self.state = ScreenState::Playing;
        self.player = Player::new(vec2(self.width * 0.5, self.height * 0.78));
        self.player.flare_armed = self.save.flare_default_armed;
        if let Some(slot) = preferred_slot {
            self.player.active_slot = slot.min(4);
        }
        self.upgrades = RunUpgrades::default();
        self.pending_buffs.clear();
        self.cleared_boss_wave = false;
        self.bolts.clear();
        self.active_beams.clear();
        self.arcs.clear();
        self.flares.clear();
        self.enemies.clear();
        self.enemy_projectiles.clear();
        self.enemy_beams.clear();
        self.powerups.clear();
        self.particles.clear();
        self.shockwaves.clear();
        self.floating_texts.clear();
        self.afterimages.clear();

        self.score = 0;
        self.displayed_score = 0.0;
        self.combo = 0;
        self.best_combo = 0;
        self.combo_timer = 0.0;
        self.kills_this_run = 0;
        self.wave = 1;
        self.new_high_score = false;
        self.screen_shake = 0.0;
        self.hitstop_timer = 0.0;
        self.chromatic_flash = 0.0;
        self.begin_wave(1);
    }

    fn begin_wave(&mut self, wave: u32) {
        self.wave = wave;
        self.wave_banner_timer = 2.6;
        self.boss_spawned_for_wave = false;
        if wave % 4 == 0 {
            self.boss_warning_timer = 2.8;
            // Boss waves get tougher escorts at Wave 8, 12, 16+
            self.wave_spawn_remaining = 4 + wave + (wave / 4) * 2;
            self.wave_spawn_timer = 2.4;
        } else {
            self.boss_warning_timer = 0.0;
            // Wave enemy count keeps scaling past Wave 5 & 10!
            self.wave_spawn_remaining = 7 + wave * 3 + (wave.saturating_sub(4)) * 2;
            self.wave_spawn_timer = 0.55;
        }
    }

    pub fn threat_level(&self) -> f32 {
        let w = self.wave.saturating_sub(1) as f32;
        1.0 + w * 0.22 + (self.wave.saturating_sub(4) as f32).powf(1.25) * 0.14
    }

    pub fn wave_hp_scale(&self) -> f32 {
        let w = self.wave.saturating_sub(1) as f32;
        1.0 + w * 0.26 + (self.wave.saturating_sub(4) as f32).powf(1.38) * 0.16
    }

    pub fn enemy_speed_scale(&self) -> f32 {
        (1.0 + self.wave.saturating_sub(1) as f32 * 0.07).min(2.15)
    }

    pub fn enemy_fire_rate_scale(&self) -> f32 {
        (1.0 + self.wave.saturating_sub(1) as f32 * 0.12).min(2.75)
    }

    pub fn proj_speed_scale(&self) -> f32 {
        (1.0 + self.wave.saturating_sub(1) as f32 * 0.065).min(1.9)
    }

    pub fn elite_chance(&self) -> f32 {
        if self.wave < 5 {
            0.0
        } else {
            (0.18 + (self.wave - 5) as f32 * 0.085).min(0.75)
        }
    }

    pub fn squad_size_for_wave(&mut self) -> u32 {
        let r = self.next_rand();
        match self.wave {
            1..=4 => 1,
            5..=6 => if r < 0.45 { 2 } else { 1 },
            7..=9 => if r < 0.35 { 3 } else if r < 0.80 { 2 } else { 1 },
            10..=12 => if r < 0.45 { 3 } else { 2 },
            _ => if r < 0.38 { 4 } else { 3 },
        }
    }

    pub fn roll_wave_buffs(&mut self, boss_tier: bool) {
        let mut pool = BuffKind::ALL.to_vec();
        self.pending_buffs.clear();
        for _ in 0..3 {
            if pool.is_empty() {
                break;
            }
            let idx = (self.next_rand() * pool.len() as f32) as usize % pool.len();
            let kind = pool.swap_remove(idx);
            self.pending_buffs.push(BuffChoice { kind, boss_tier });
        }
    }

    pub fn apply_buff_choice(&mut self, choice_idx: usize, audio: Option<&SoundBank>) {
        let Some(&choice) = self.pending_buffs.get(choice_idx) else {
            return;
        };
        let b = choice.boss_tier;
        match choice.kind {
            BuffKind::PlasmaAmp => {
                self.upgrades.damage_mult += if b { 0.30 } else { 0.18 };
            }
            BuffKind::HyperCycler => {
                self.upgrades.fire_rate_mult += if b { 0.24 } else { 0.15 };
                self.upgrades.heat_scale = (self.upgrades.heat_scale * if b { 0.78 } else { 0.86 }).max(0.28);
            }
            BuffKind::ReinforcedHull => {
                let bonus = if b { 55.0 } else { 30.0 };
                self.player.max_hp += bonus;
                if b {
                    self.player.hp = self.player.max_hp;
                } else {
                    self.player.hp = (self.player.hp + 50.0).min(self.player.max_hp);
                }
            }
            BuffKind::AegisCapacitor => {
                let bonus = if b { 50.0 } else { 30.0 };
                self.player.max_shield += bonus;
                self.player.shield = self.player.max_shield;
                self.upgrades.shield_regen_mult += if b { 0.55 } else { 0.35 };
            }
            BuffKind::FlareOverclock => {
                self.upgrades.flare_cd_mult =
                    (self.upgrades.flare_cd_mult * if b { 0.65 } else { 0.76 }).max(0.22);
                self.upgrades.flare_blast_bonus += if b { 34.0 } else { 20.0 };
                self.player.flare_max_cooldown = (2.6 * self.upgrades.flare_cd_mult).max(0.55);
            }
            BuffKind::PhaseThrusters => {
                self.upgrades.speed_mult = (self.upgrades.speed_mult + if b { 0.20 } else { 0.13 }).min(1.85);
                self.upgrades.dash_cd_mult =
                    (self.upgrades.dash_cd_mult * if b { 0.66 } else { 0.78 }).max(0.32);
            }
            BuffKind::OverdriveCore => {
                self.upgrades.overdrive_gain_mult += if b { 0.50 } else { 0.30 };
                self.upgrades.overdrive_duration_bonus += if b { 2.5 } else { 1.5 };
            }
            BuffKind::CritResonator => {
                self.upgrades.crit_chance = (self.upgrades.crit_chance + if b { 0.28 } else { 0.18 }).min(0.75);
            }
        }
        self.upgrades.total_buffs += 1;
        self.pending_buffs.clear();

        // Advance into the next wave with fresh shield boost!
        let next_wave = self.wave + 1;
        self.save.best_wave = self.save.best_wave.max(next_wave);
        self.player.shield = (self.player.shield + 35.0).min(self.player.max_shield);
        if b {
            self.player.hp = (self.player.hp + 35.0).min(self.player.max_hp);
        }
        self.state = ScreenState::Playing;
        self.begin_wave(next_wave);
        if let Some(snd) = audio {
            snd.play_powerup();
        }
        self.spawn_floating_text(
            self.player.pos + vec2(0.0, -36.0),
            &format!("{} INSTALLED!", choice.kind.title()),
            if b { NEON_GOLD } else { NEON_EMERALD },
            1.25,
        );
    }

    fn next_rand(&mut self) -> f32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        (self.rng_state >> 8) as f32 / (1u32 << 24) as f32
    }

    fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.next_rand() * (hi - lo)
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        id
    }

    pub fn update_playing(&mut self, raw_dt: f32, audio: &SoundBank) {
        self.time += raw_dt;
        self.active_beams.clear();

        // Hitstop micro-freeze for meaty impact feel
        if self.hitstop_timer > 0.0 {
            self.hitstop_timer = (self.hitstop_timer - raw_dt).max(0.0);
            self.screen_shake = (self.screen_shake - raw_dt * 18.0).max(0.0);
            return;
        }

        let overdrive_active = self.player.is_overdrive_active();
        let world_dt = if overdrive_active { raw_dt * 0.58 } else { raw_dt };
        let player_dt = raw_dt;

        self.screen_shake = (self.screen_shake - raw_dt * 24.0).max(0.0);
        self.chromatic_flash = (self.chromatic_flash - raw_dt * 3.2).max(0.0);
        self.wave_banner_timer = (self.wave_banner_timer - raw_dt).max(0.0);
        self.beam_sound_timer = (self.beam_sound_timer - raw_dt).max(0.0);

        if self.boss_warning_timer > 0.0 {
            let prev = self.boss_warning_timer;
            self.boss_warning_timer = (self.boss_warning_timer - raw_dt).max(0.0);
            if prev > 2.75 {
                audio.play_boss_siren();
            }
            if self.boss_warning_timer <= 0.0 && !self.boss_spawned_for_wave {
                self.boss_spawned_for_wave = true;
                self.spawn_enemy(EnemyKind::DreadnoughtBoss);
            }
        }

        // Smooth score ticker
        self.displayed_score += (self.score as f64 - self.displayed_score) * (raw_dt as f64 * 12.0).min(1.0);

        // Combo decay
        if self.combo > 0 {
            self.combo_timer -= raw_dt;
            if self.combo_timer <= 0.0 {
                self.combo = 0;
                self.combo_timer = 0.0;
            }
        }

        self.update_player(player_dt, audio);
        self.update_wave_director(world_dt, audio);
        self.update_player_bolts(world_dt, audio);
        self.update_flares(world_dt, Some(audio));
        self.update_enemies(world_dt, audio);
        self.update_enemy_hazards(world_dt, audio);
        self.update_powerups(world_dt, audio);
        update_particles(&mut self.particles, raw_dt);
        update_shockwaves(&mut self.shockwaves, raw_dt);
        update_arcs(&mut self.arcs, raw_dt);
        update_floating_texts(&mut self.floating_texts, raw_dt);
        update_afterimages(&mut self.afterimages, raw_dt);

        if self.player.hp <= 0.0 {
            self.trigger_game_over(audio);
        }
    }

    fn update_player(&mut self, dt: f32, audio: &SoundBank) {
        // Weapon switching: 1..5 keys or scroll wheel
        if is_key_pressed(KeyCode::Key1) {
            self.player.active_slot = 0;
            audio.play_ui_click();
        } else if is_key_pressed(KeyCode::Key2) {
            self.player.active_slot = 1;
            audio.play_ui_click();
        } else if is_key_pressed(KeyCode::Key3) {
            self.player.active_slot = 2;
            audio.play_ui_click();
        } else if is_key_pressed(KeyCode::Key4) {
            self.player.active_slot = 3;
            audio.play_ui_click();
        } else if is_key_pressed(KeyCode::Key5) {
            self.player.active_slot = 4;
            audio.play_ui_click();
        }
        let (_, wheel_y) = mouse_wheel();
        if wheel_y.abs() > 0.1 {
            let dir = if wheel_y > 0.0 { 4 } else { 1 };
            self.player.active_slot = (self.player.active_slot + dir) % 5;
            audio.play_ui_click();
        }

        // Movement input
        let mut move_input = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            move_input.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            move_input.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            move_input.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            move_input.x += 1.0;
        }
        if move_input.length_squared() > 0.0 {
            move_input = move_input.normalize();
        }

        // Aiming: track mouse cursor when moved, default upward if keyboard-only
        let mouse = Vec2::from(mouse_position());
        if (mouse - self.last_mouse_pos).length_squared() > 2.5 || is_mouse_button_down(MouseButton::Left) {
            self.using_mouse_aim = true;
            self.last_mouse_pos = mouse;
        }
        self.mouse_reticle = mouse;

        let desired_aim = if self.using_mouse_aim {
            let diff = mouse - self.player.pos;
            if diff.length_squared() > 16.0 {
                diff.normalize()
            } else {
                self.player.aim_dir
            }
        } else {
            vec2(0.0, -1.0)
        };
        let aim_lerp = (dt * 18.0).min(1.0);
        self.player.aim_dir = (self.player.aim_dir.lerp(desired_aim, aim_lerp)).normalize_or_zero();
        if self.player.aim_dir.length_squared() < 0.01 {
            self.player.aim_dir = vec2(0.0, -1.0);
        }

        // Phase Dash (Shift)
        self.player.dash_cooldown = (self.player.dash_cooldown - dt).max(0.0);
        self.player.dash_timer = (self.player.dash_timer - dt).max(0.0);
        self.player.invuln_timer = (self.player.invuln_timer - dt).max(0.0);

        if (is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift))
            && self.player.dash_cooldown <= 0.0
        {
            let dash_dir = if move_input.length_squared() > 0.0 {
                move_input
            } else {
                self.player.aim_dir
            };
            self.player.vel = dash_dir * 980.0;
            self.player.dash_timer = 0.16;
            self.player.invuln_timer = 0.30;
            self.player.dash_cooldown = 1.45 * self.upgrades.dash_cd_mult;
            self.screen_shake = self.screen_shake.max(4.0);
            audio.play_ui_click();
            self.shockwaves.push(Shockwave {
                pos: self.player.pos,
                radius: 8.0,
                max_radius: 56.0,
                color: NEON_CYAN,
                life: 0.25,
                max_life: 0.25,
                thickness: 2.5,
            });
        }

        // Overdrive trigger (E or Right Mouse Button)
        let od_total_dur = 6.0 + self.upgrades.overdrive_duration_bonus;
        if self.player.overdrive_timer > 0.0 {
            self.player.overdrive_timer = (self.player.overdrive_timer - dt).max(0.0);
            self.player.overdrive = (self.player.overdrive_timer / od_total_dur) * 100.0;
        } else if (is_key_pressed(KeyCode::E) || is_mouse_button_pressed(MouseButton::Right))
            && self.player.overdrive >= 100.0
        {
            self.player.overdrive_timer = od_total_dur;
            self.player.heat = 0.0;
            self.player.overheated = false;
            self.player.invuln_timer = self.player.invuln_timer.max(0.8);
            self.screen_shake = self.screen_shake.max(9.0);
            self.chromatic_flash = 0.55;
            audio.play_overdrive();
            self.shockwaves.push(Shockwave {
                pos: self.player.pos,
                radius: 14.0,
                max_radius: 260.0,
                color: NEON_MAGENTA,
                life: 0.45,
                max_life: 0.45,
                thickness: 4.5,
            });
            self.spawn_floating_text(self.player.pos + vec2(0.0, -34.0), "HYPER OVERDRIVE!", NEON_MAGENTA, 1.35);
        }

        // Physics & banking tilt
        let base_speed = if self.player.is_overdrive_active() {
            465.0
        } else {
            395.0
        };
        let max_speed = base_speed * self.upgrades.speed_mult;
        if self.player.dash_timer > 0.0 {
            self.afterimages.push(AfterImage {
                pos: self.player.pos,
                aim_dir: self.player.aim_dir,
                tilt: self.player.tilt,
                color: self.active_blueprint().primary_color(),
                life: 0.24,
                max_life: 0.24,
            });
        } else {
            let target_vel = move_input * max_speed;
            self.player.vel = self.player.vel.lerp(target_vel, (dt * 13.0).min(1.0));
        }

        self.player.pos += self.player.vel * dt;
        let margin = 28.0;
        self.player.pos.x = self.player.pos.x.clamp(margin, self.width - margin);
        self.player.pos.y = self.player.pos.y.clamp(margin + 56.0, self.height - margin - 64.0);

        let target_tilt = (self.player.vel.x / max_speed).clamp(-1.0, 1.0);
        self.player.tilt += (target_tilt - self.player.tilt) * (dt * 12.0).min(1.0);

        // Shield regeneration & timers
        self.player.shield_flash = (self.player.shield_flash - dt * 3.8).max(0.0);
        self.player.damage_flash = (self.player.damage_flash - dt * 4.5).max(0.0);
        self.player.muzzle_flash = (self.player.muzzle_flash - dt * 11.0).max(0.0);
        self.player.rapid_buff_timer = (self.player.rapid_buff_timer - dt).max(0.0);
        if self.player.shield_regen_delay > 0.0 {
            self.player.shield_regen_delay = (self.player.shield_regen_delay - dt).max(0.0);
        } else if self.player.shield < self.player.max_shield {
            self.player.shield =
                (self.player.shield + dt * 11.5 * self.upgrades.shield_regen_mult)
                    .min(self.player.max_shield);
        }

        // Firing & Automated Point-Defense Flare System
        self.player.fire_cooldown = (self.player.fire_cooldown - dt).max(0.0);
        self.player.flare_cooldown = (self.player.flare_cooldown - dt).max(0.0);
        if is_key_pressed(KeyCode::Q) {
            self.player.flare_armed = !self.player.flare_armed;
            audio.play_ui_click();
            let (msg, col) = if self.player.flare_armed {
                ("FLARE PDS: ARMED", NEON_GOLD)
            } else {
                ("FLARE PDS: STANDBY", TEXT_MUTED)
            };
            self.spawn_floating_text(self.player.pos + vec2(0.0, -30.0), msg, col, 0.95);
        }

        let firing = is_key_down(KeyCode::Space) || is_mouse_button_down(MouseButton::Left);

        // Automated interceptor flare ONLY launches while player is actively firing (never idle!)
        self.try_auto_launch_flare(firing, Some(audio));

        let bp = self.active_blueprint().clone();
        let metrics = bp.metrics();
        let base_speed_boost = if self.player.is_overdrive_active() {
            1.55
        } else if self.player.rapid_buff_timer > 0.0 {
            1.35
        } else {
            1.0
        };
        let speed_boost = base_speed_boost * self.upgrades.fire_rate_mult;
        let base_dmg_boost = if self.player.is_overdrive_active() { 1.38 } else { 1.0 };
        let dmg_boost = base_dmg_boost * self.upgrades.damage_mult;

        // Heat dissipation
        let cool_rate = if self.player.overheated { 0.42 } else { 0.34 };
        if !firing || bp.emitter != EmitterType::HyperBeam {
            self.player.heat = (self.player.heat - dt * cool_rate).max(0.0);
        }
        if self.player.overheated && self.player.heat <= 0.12 {
            self.player.overheated = false;
        }

        if firing && !self.player.overheated {
            if bp.emitter == EmitterType::HyperBeam {
                self.fire_hyper_beam(dt, &bp, &metrics, dmg_boost, audio);
                if !self.player.is_overdrive_active() {
                    self.player.heat = (self.player.heat
                        + dt * (0.28 + metrics.heat_load * 0.24) * self.upgrades.heat_scale)
                        .min(1.0);
                    if self.player.heat >= 1.0 {
                        self.player.overheated = true;
                        self.spawn_floating_text(self.player.pos + vec2(0.0, -28.0), "VENTING HEAT", NEON_ORANGE, 0.9);
                    }
                }
            } else if self.player.fire_cooldown <= 0.0 {
                self.player.fire_cooldown = (metrics.fire_interval / speed_boost).max(0.032);
                self.player.muzzle_flash = 1.0;
                spawn_bolts_for_blueprint(
                    &mut self.bolts,
                    self.player.pos,
                    self.player.aim_dir,
                    &bp,
                    dmg_boost,
                    &metrics,
                );
                if !self.player.is_overdrive_active() {
                    self.player.heat = (self.player.heat
                        + metrics.heat_load * 0.065 * self.upgrades.heat_scale)
                        .min(1.0);
                    if self.player.heat >= 1.0 {
                        self.player.overheated = true;
                    }
                }
                match bp.emitter {
                    EmitterType::RicochetRail => audio.play_rail(),
                    _ => audio.play_pulse(),
                }
            }
        }
    }

    fn fire_hyper_beam(
        &mut self,
        dt: f32,
        bp: &LaserBlueprint,
        metrics: &crate::laser_forge::LaserMetrics,
        dmg_boost: f32,
        audio: &SoundBank,
    ) {
        self.player.muzzle_flash = 1.0;
        if self.beam_sound_timer <= 0.0 {
            self.beam_sound_timer = 0.095;
            audio.play_beam_tick();
        }

        let max_len = (self.width * self.width + self.height * self.height).sqrt();
        let origin_center = self.player.pos + self.player.aim_dir * 20.0;
        let dir = self.player.aim_dir;
        let perp = vec2(-dir.y, dir.x);
        let barrels = bp.barrels.clamp(1, 5);
        let beam_width = (6.0 + bp.caliber * 7.5) * if self.player.is_overdrive_active() { 1.35 } else { 1.0 };

        // Raycast across enemies; HyperBeam pierces weaker drones and focuses on heavy targets
        let mut hit_any = false;
        let mut closest_stop = max_len;
        let mut hit_indices: Vec<(usize, f32)> = Vec::new();

        for (idx, e) in self.enemies.iter().enumerate() {
            if let Some(t) = ray_circle_hit(origin_center, dir, e.pos, e.radius + beam_width * 0.65) {
                if t > 0.0 && t < max_len {
                    hit_indices.push((idx, t));
                }
            }
        }
        hit_indices.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        let mut damaged: Vec<(u64, Vec2)> = Vec::new();
        for (idx, t) in hit_indices {
            if t > closest_stop {
                break;
            }
            hit_any = true;
            let impact_pos = origin_center + dir * t;
            let is_heavy = matches!(
                self.enemies[idx].kind,
                EnemyKind::DreadnoughtBoss | EnemyKind::AegisCruiser
            );
            damaged.push((self.enemies[idx].id, impact_pos));
            if is_heavy {
                closest_stop = t;
                break;
            }
        }

        let end_center = origin_center + dir * closest_stop;
        for b in 0..barrels {
            let offset = if barrels == 1 {
                0.0
            } else {
                (b as f32 - (barrels as f32 - 1.0) * 0.5) * 12.0
            };
            self.active_beams.push(ActiveBeam {
                origin: origin_center + perp * offset,
                end: end_center + perp * (offset * 0.3),
                width: if barrels > 1 { beam_width * 0.72 } else { beam_width },
                color: bp.primary_color(),
                core_color: bp.core_color(),
                intensity: 1.0,
                hit_something: hit_any,
            });
        }

        // Apply beam DPS to struck enemies
        let dmg_tick = metrics.dps * dmg_boost * dt;
        for (eid, impact_pos) in damaged {
            self.damage_enemy_by_id(eid, dmg_tick, impact_pos, bp.mod_type, bp.primary_color(), audio, false);
            if self.next_rand() < 0.45 {
                self.spawn_sparks(impact_pos, bp.primary_color(), 2, 170.0);
            }
        }
    }

    fn update_wave_director(&mut self, dt: f32, audio: &SoundBank) {
        if self.wave_spawn_remaining > 0 {
            self.wave_spawn_timer -= dt;
            if self.wave_spawn_timer <= 0.0 {
                let is_boss_wave = self.wave % 4 == 0;
                if !is_boss_wave || self.boss_spawned_for_wave {
                    // Drop multi-ship squads at Wave 5, 7, 10+!
                    let squad = if is_boss_wave {
                        (self.wave / 4).min(2)
                    } else {
                        self.squad_size_for_wave()
                    };
                    let to_spawn = squad.min(self.wave_spawn_remaining);
                    for _ in 0..to_spawn {
                        let kind = self.pick_enemy_for_wave();
                        self.spawn_enemy(kind);
                        self.wave_spawn_remaining -= 1;
                    }
                    let base_cd = (1.35 - self.wave as f32 * 0.072).clamp(0.36, 1.35);
                    self.wave_spawn_timer = if is_boss_wave { base_cd * 1.65 } else { base_cd };
                }
            }
        } else if self.enemies.is_empty() && self.boss_warning_timer <= 0.0 {
            // Wave cleared -> open the Roguelite Wave Buff Selector!
            let was_boss = self.wave % 4 == 0;
            self.cleared_boss_wave = was_boss;
            self.enemy_projectiles.clear();
            self.enemy_beams.clear();
            self.flares.clear();
            self.roll_wave_buffs(was_boss);
            self.state = ScreenState::WaveBuff;
            audio.play_powerup();
        }
    }

    fn pick_enemy_for_wave(&mut self) -> EnemyKind {
        let r = self.next_rand();
        match self.wave {
            1 => {
                if r < 0.72 {
                    EnemyKind::Swarmer
                } else {
                    EnemyKind::NovaMine
                }
            }
            2 => {
                if r < 0.46 {
                    EnemyKind::Swarmer
                } else if r < 0.74 {
                    EnemyKind::ViperSniper
                } else {
                    EnemyKind::NovaMine
                }
            }
            3..=4 => {
                if r < 0.34 {
                    EnemyKind::Swarmer
                } else if r < 0.58 {
                    EnemyKind::ViperSniper
                } else if r < 0.80 {
                    EnemyKind::AegisCruiser
                } else {
                    EnemyKind::NovaMine
                }
            }
            5..=7 => {
                // Sector 2: Heavy Cruisers, Orbital Gunships & Snipers step up
                if r < 0.20 {
                    EnemyKind::Swarmer
                } else if r < 0.44 {
                    EnemyKind::ViperSniper
                } else if r < 0.68 {
                    EnemyKind::AegisCruiser
                } else if r < 0.88 {
                    EnemyKind::OrbitalTurret
                } else {
                    EnemyKind::NovaMine
                }
            }
            _ => {
                // Wave 8+: Relentless heavy mix of Snipers, Cruisers, Gunships & Nova Mines
                if r < 0.14 {
                    EnemyKind::Swarmer
                } else if r < 0.38 {
                    EnemyKind::ViperSniper
                } else if r < 0.64 {
                    EnemyKind::AegisCruiser
                } else if r < 0.86 {
                    EnemyKind::OrbitalTurret
                } else {
                    EnemyKind::NovaMine
                }
            }
        }
    }

    fn spawn_enemy(&mut self, kind: EnemyKind) {
        let id = self.alloc_id();
        let hp_scale = self.wave_hp_scale();
        let fire_scale = self.enemy_fire_rate_scale();
        let elite = kind != EnemyKind::DreadnoughtBoss && self.next_rand() < self.elite_chance();
        let elite_hp = if elite { 1.72 } else { 1.0 };
        let elite_score = if elite { 2 } else { 1 };

        let x = if kind == EnemyKind::DreadnoughtBoss {
            self.width * 0.5
        } else {
            self.rand_range(76.0, (self.width - 76.0).max(120.0))
        };
        let phase_offset = self.rand_range(0.0, TAU);
        let boss_tier = (self.wave / 4).max(1) as f32;

        let (y, radius, hp, shield, score, fire_timer) = match kind {
            EnemyKind::Swarmer => (
                -28.0,
                if elite { 20.0 } else { 17.0 },
                34.0 * hp_scale * elite_hp,
                if elite { 25.0 * hp_scale } else { 0.0 },
                120 * elite_score,
                self.rand_range(0.75, 1.55) / fire_scale,
            ),
            EnemyKind::ViperSniper => (
                -32.0,
                if elite { 22.0 } else { 19.0 },
                56.0 * hp_scale * elite_hp,
                if elite { 35.0 * hp_scale } else { 0.0 },
                230 * elite_score,
                self.rand_range(1.0, 1.8) / fire_scale,
            ),
            EnemyKind::AegisCruiser => (
                -40.0,
                if elite { 29.0 } else { 26.0 },
                98.0 * hp_scale * elite_hp,
                75.0 * hp_scale * elite_hp,
                350 * elite_score,
                self.rand_range(0.95, 1.6) / fire_scale,
            ),
            EnemyKind::NovaMine => (
                -26.0,
                if elite { 21.0 } else { 18.0 },
                48.0 * hp_scale * elite_hp,
                if elite { 20.0 * hp_scale } else { 0.0 },
                175 * elite_score,
                4.5,
            ),
            EnemyKind::OrbitalTurret => (
                -36.0,
                if elite { 27.0 } else { 24.0 },
                120.0 * hp_scale * elite_hp,
                40.0 * hp_scale * elite_hp,
                340 * elite_score,
                1.05 / fire_scale,
            ),
            EnemyKind::DreadnoughtBoss => (
                -110.0,
                68.0,
                (1450.0 + (boss_tier - 1.0) * 950.0) * hp_scale * 0.72,
                (380.0 + (boss_tier - 1.0) * 320.0) * hp_scale * 0.72,
                4500 * boss_tier as u32,
                (1.65 / fire_scale).max(0.75),
            ),
        };

        self.enemies.push(Enemy {
            id,
            kind,
            elite,
            pos: vec2(x, y),
            vel: vec2(0.0, 80.0),
            radius,
            hp,
            max_hp: hp,
            shield,
            max_shield: shield,
            score_value: score,
            age: 0.0,
            phase_offset,
            fire_timer,
            hit_flash: 0.0,
            slow_timer: 0.0,
            aim_angle: std::f32::consts::FRAC_PI_2,
            telegraph_timer: 0.0,
            telegraph_duration: (1.08 / fire_scale.sqrt()).clamp(0.56, 1.08),
            telegraph_target: self.player.pos,
            boss_pattern: 0,
            boss_beam_timer: 0.0,
        });
    }

    fn update_player_bolts(&mut self, dt: f32, audio: &SoundBank) {
        let mut i = 0;
        while i < self.bolts.len() {
            let mut remove = false;
            let mut bounce_spark: Option<(Vec2, Color)> = None;
            {
                let b = &mut self.bolts[i];
                b.prev_pos = b.pos;
                b.life -= dt;
                b.helix_phase += dt * b.helix_freq;

                let mut step = b.vel * dt;
                if b.helix_amp > 0.01 {
                    let perp = vec2(-b.base_dir.y, b.base_dir.x);
                    step += perp * (b.helix_phase.cos() * b.helix_amp * dt * 11.5);
                }
                b.pos += step;
                b.trail.push(b.pos);
                if b.trail.len() > 11 {
                    b.trail.remove(0);
                }

                // Wall bounds & Ricochet Rail bounces
                let mut bounced = false;
                if b.pos.x < 8.0 || b.pos.x > self.width - 8.0 {
                    if b.bounces_left > 0 {
                        b.bounces_left -= 1;
                        b.vel.x = -b.vel.x;
                        b.base_dir = b.vel.normalize_or_zero();
                        b.pos.x = b.pos.x.clamp(10.0, self.width - 10.0);
                        b.hit_ids.clear();
                        bounced = true;
                    } else {
                        remove = true;
                    }
                }
                if b.pos.y < 8.0 || b.pos.y > self.height - 8.0 {
                    if b.bounces_left > 0 {
                        b.bounces_left -= 1;
                        b.vel.y = -b.vel.y;
                        b.base_dir = b.vel.normalize_or_zero();
                        b.pos.y = b.pos.y.clamp(10.0, self.height - 10.0);
                        b.hit_ids.clear();
                        bounced = true;
                    } else {
                        remove = true;
                    }
                }
                if bounced {
                    bounce_spark = Some((b.pos, b.color));
                }
                if b.life <= 0.0 {
                    remove = true;
                }
            }
            if let Some((bp, bc)) = bounce_spark {
                self.spawn_sparks(bp, bc, 5, 190.0);
            }

            if !remove {
                let prev = self.bolts[i].prev_pos;
                let curr = self.bolts[i].pos;
                let bw = self.bolts[i].width;
                let dmg = self.bolts[i].damage;
                let mod_type = self.bolts[i].mod_type;
                let col = self.bolts[i].color;

                let mut struck_id: Option<u64> = None;
                for e in &self.enemies {
                    if self.bolts[i].hit_ids.contains(&e.id) {
                        continue;
                    }
                    let r = e.radius + bw * 0.55;
                    if segment_circle_distance_sq(prev, curr, e.pos) <= r * r {
                        struck_id = Some(e.id);
                        break;
                    }
                }

                if let Some(eid) = struck_id {
                    self.bolts[i].hit_ids.push(eid);
                    self.damage_enemy_by_id(eid, dmg, curr, mod_type, col, audio, true);
                    if self.bolts[i].pierce_left > 0 {
                        self.bolts[i].pierce_left -= 1;
                    } else {
                        remove = true;
                    }
                }
            }

            if remove {
                self.bolts.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn damage_enemy_by_id(
        &mut self,
        enemy_id: u64,
        amount: f32,
        impact_pos: Vec2,
        mod_type: LaserMod,
        color: Color,
        audio: &SoundBank,
        allow_chain: bool,
    ) {
        let Some(idx) = self.enemies.iter().position(|e| e.id == enemy_id) else {
            return;
        };

        let mut killed = false;
        let mut enemy_pos = Vec2::ZERO;
        let mut enemy_kind = EnemyKind::Swarmer;
        let mut score_val = 0u32;

        let is_crit = allow_chain
            && self.upgrades.crit_chance > 0.0
            && self.next_rand() < self.upgrades.crit_chance;
        let final_amount = if is_crit { amount * 2.0 } else { amount };
        let was_elite;

        {
            let e = &mut self.enemies[idx];
            was_elite = e.elite;
            e.hit_flash = 1.0;
            if mod_type == LaserMod::CryoSlow {
                e.slow_timer = 2.4;
            }

            let mut rem = final_amount;
            if e.shield > 0.0 {
                let absorbed = e.shield.min(rem);
                e.shield -= absorbed;
                rem -= absorbed;
            }
            if rem > 0.0 {
                e.hp -= rem;
            }
            if e.hp <= 0.0 {
                killed = true;
                enemy_pos = e.pos;
                enemy_kind = e.kind;
                score_val = e.score_value;
            }
        }

        if is_crit {
            self.spawn_floating_text(impact_pos + vec2(0.0, -14.0), "CRIT!", NEON_GOLD, 0.85);
            self.spawn_sparks(impact_pos, NEON_GOLD, 6, 230.0);
        }

        if allow_chain {
            audio.play_hit();
            self.spawn_sparks(impact_pos, color, 5, 195.0);
        }

        // Tesla Chain Arc mod jumps lightning to nearby hostiles!
        if allow_chain && mod_type == LaserMod::ChainArc {
            let origin = self
                .enemies
                .get(idx)
                .map(|e| e.pos)
                .unwrap_or(impact_pos);
            let mut nearby: Vec<(u64, Vec2, f32)> = self
                .enemies
                .iter()
                .filter(|e| e.id != enemy_id && e.hp > 0.0)
                .map(|e| (e.id, e.pos, e.pos.distance(origin)))
                .filter(|(_, _, d)| *d < 210.0)
                .collect();
            nearby.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
            for (nid, npos, _) in nearby.into_iter().take(2) {
                self.arcs.push(make_lightning_arc(
                    origin,
                    npos,
                    lerp_color(color, NEON_CYAN, 0.5),
                    0.16,
                    2.6,
                ));
                self.damage_enemy_by_id(nid, amount * 0.48, npos, LaserMod::None, NEON_CYAN, audio, false);
            }
        }

        if killed {
            if let Some(pos_idx) = self.enemies.iter().position(|e| e.id == enemy_id) {
                self.enemies.swap_remove(pos_idx);
            }
            self.handle_enemy_killed(enemy_pos, enemy_kind, was_elite, score_val, mod_type, color, audio);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_enemy_killed(
        &mut self,
        pos: Vec2,
        kind: EnemyKind,
        was_elite: bool,
        base_score: u32,
        mod_type: LaserMod,
        weapon_color: Color,
        audio: &SoundBank,
    ) {
        self.kills_this_run += 1;
        self.save.total_kills += 1;
        self.combo += 1;
        self.best_combo = self.best_combo.max(self.combo);
        self.combo_timer = 3.6;

        let mult = 1.0 + (self.combo.saturating_sub(1) as f32 * 0.15).min(4.0);
        let gained = (base_score as f32 * mult) as u64;
        self.score += gained;
        if self.score > self.save.high_score {
            self.save.high_score = self.score;
            self.new_high_score = true;
        }

        if !self.player.is_overdrive_active() {
            let base_od = if kind == EnemyKind::DreadnoughtBoss {
                45.0
            } else if was_elite {
                9.5
            } else {
                5.5
            };
            let od_gain = base_od * self.upgrades.overdrive_gain_mult;
            self.player.overdrive = (self.player.overdrive + od_gain).min(100.0);
        }

        // Vampiric Shield mod
        if mod_type == LaserMod::VampiricShield {
            self.player.shield = (self.player.shield + 6.5).min(self.player.max_shield);
            self.player.shield_flash = 0.55;
        }

        // Volatile Nova mod explosion
        if mod_type == LaserMod::VolatileNova {
            self.shockwaves.push(Shockwave {
                pos,
                radius: 10.0,
                max_radius: 130.0,
                color: NEON_ORANGE,
                life: 0.34,
                max_life: 0.34,
                thickness: 4.0,
            });
            let blast_targets: Vec<(u64, Vec2)> = self
                .enemies
                .iter()
                .filter(|e| e.pos.distance(pos) < 130.0)
                .map(|e| (e.id, e.pos))
                .collect();
            for (tid, tpos) in blast_targets {
                self.damage_enemy_by_id(tid, 32.0, tpos, LaserMod::None, NEON_ORANGE, audio, false);
            }
        }

        // NovaMine death burst (scales up to 12 bombs on Wave 6+ / Elite!)
        if kind == EnemyKind::NovaMine {
            let ring_count = if was_elite || self.wave >= 6 { 12 } else { 8 };
            let bomb_spd = 255.0 * self.proj_speed_scale();
            for k in 0..ring_count {
                let ang = k as f32 * (TAU / ring_count as f32) + self.time;
                let id = self.alloc_id();
                self.enemy_projectiles.push(EnemyProjectile {
                    id,
                    pos,
                    vel: vec2(ang.cos(), ang.sin()) * bomb_spd,
                    radius: 5.5,
                    damage: 14.0 + self.wave as f32 * 0.6,
                    color: NEON_MAGENTA,
                    life: 2.8,
                    is_beam_lance: false,
                });
            }
        }

        let is_boss = kind == EnemyKind::DreadnoughtBoss;
        if is_boss {
            audio.play_explosion_big();
            self.screen_shake = 22.0;
            self.hitstop_timer = 0.085;
            self.chromatic_flash = 0.8;
            self.spawn_sparks(pos, NEON_GOLD, 55, 390.0);
            self.spawn_sparks(pos, NEON_MAGENTA, 38, 280.0);
            self.shockwaves.push(Shockwave {
                pos,
                radius: 20.0,
                max_radius: 320.0,
                color: NEON_GOLD,
                life: 0.65,
                max_life: 0.65,
                thickness: 6.5,
            });
            self.spawn_floating_text(pos, &format!("DREADNOUGHT DESTROYED +{}", gained), NEON_GOLD, 1.4);
            // Boss always drops multiple powerups
            self.spawn_powerup(pos + vec2(-35.0, 0.0), Some(PowerUpKind::HullRepair));
            self.spawn_powerup(pos + vec2(35.0, 0.0), Some(PowerUpKind::OverdriveCell));
        } else {
            audio.play_explosion_small();
            self.screen_shake = self.screen_shake.max(4.5);
            self.spawn_sparks(pos, weapon_color, 16, 250.0);
            self.spawn_sparks(pos, NEON_GOLD, 8, 175.0);
            self.shockwaves.push(Shockwave {
                pos,
                radius: 6.0,
                max_radius: 62.0,
                color: weapon_color,
                life: 0.28,
                max_life: 0.28,
                thickness: 2.8,
            });
            self.spawn_floating_text(
                pos + vec2(0.0, -10.0),
                &format!("+{}", gained),
                if self.combo >= 5 { NEON_GOLD } else { TEXT_PRIMARY },
                if self.combo >= 5 { 1.05 } else { 0.85 },
            );

            // Powerup drop chance (Elites drop powerups much more frequently!)
            let drop_roll = self.next_rand();
            if drop_roll < if was_elite { 0.38 } else { 0.16 } {
                self.spawn_powerup(pos, None);
            }
        }
    }

    fn update_enemies(&mut self, dt: f32, audio: &SoundBank) {
        let player_pos = self.player.pos;
        let width = self.width;
        let height = self.height;
        let wave = self.wave;
        let speed_scale = self.enemy_speed_scale();
        let fire_scale = self.enemy_fire_rate_scale();
        let proj_scale = self.proj_speed_scale();
        let dmg_scale = 1.0 + wave.saturating_sub(1) as f32 * 0.08;
        let boss_tier = (wave / 4).max(1);

        let mut new_projectiles: Vec<EnemyProjectile> = Vec::new();
        let mut new_beams: Vec<EnemyBeamHazard> = Vec::new();
        let mut spawn_drones = 0usize;
        let mut contact_damage = 0.0f32;
        let mut remove_ids: Vec<u64> = Vec::new();

        for e in &mut self.enemies {
            e.age += dt;
            e.hit_flash = (e.hit_flash - dt * 5.5).max(0.0);
            e.slow_timer = (e.slow_timer - dt).max(0.0);
            let slow = if e.slow_timer > 0.0 { 0.55 } else { 1.0 };
            let elite_spd = if e.elite { 1.22 } else { 1.0 };
            let edt = dt * slow;
            let move_dt = edt * speed_scale * elite_spd;

            let to_player = (player_pos - e.pos).normalize_or_zero();
            e.aim_angle = to_player.y.atan2(to_player.x);

            match e.kind {
                EnemyKind::Swarmer => {
                    let sway = (e.age * 3.1 + e.phase_offset).sin() * 145.0;
                    e.vel = vec2(sway, 128.0);
                    e.pos += e.vel * move_dt;
                    e.fire_timer -= edt * fire_scale;
                    if e.fire_timer <= 0.0 && e.pos.y > 40.0 && e.pos.y < height * 0.72 {
                        e.fire_timer = if e.elite { 1.45 } else { 1.85 };
                        let spreads: &[f32] = if e.elite || wave >= 7 {
                            &[-0.14, 0.14]
                        } else {
                            &[0.0]
                        };
                        for &sp in spreads {
                            let a = e.aim_angle + sp;
                            let d = vec2(a.cos(), a.sin());
                            new_projectiles.push(EnemyProjectile {
                                id: 0,
                                pos: e.pos + d * 18.0,
                                vel: d * (310.0 * proj_scale),
                                radius: 5.0,
                                damage: 11.0 * dmg_scale,
                                color: if e.elite { NEON_GOLD } else { NEON_CRIMSON },
                                life: 3.0,
                                is_beam_lance: true,
                            });
                        }
                    }
                }
                EnemyKind::ViperSniper => {
                    let target_y = 135.0 + (e.phase_offset * 19.0) % 120.0;
                    let dy = (target_y - e.pos.y).clamp(-120.0, 145.0);
                    let dx = (e.age * 1.45 + e.phase_offset).sin() * 72.0;
                    e.pos += vec2(dx, dy) * move_dt;
                    e.pos.x = e.pos.x.clamp(45.0, width - 45.0);

                    if e.telegraph_timer > 0.0 {
                        e.telegraph_timer -= edt;
                        if e.telegraph_timer > e.telegraph_duration * 0.32 {
                            e.telegraph_target = player_pos;
                        }
                        if e.telegraph_timer <= 0.0 {
                            let dir = (e.telegraph_target - e.pos).normalize_or_zero();
                            new_beams.push(EnemyBeamHazard {
                                origin: e.pos + dir * 20.0,
                                end: e.pos + dir * 1300.0,
                                width: if e.elite { 15.0 } else { 11.0 },
                                color: if e.elite { NEON_GOLD } else { NEON_CRIMSON },
                                damage_per_sec: 115.0 * dmg_scale,
                                life: 0.30,
                                max_life: 0.30,
                            });
                            e.fire_timer = if e.elite { 1.9 } else { 2.4 };
                        }
                    } else {
                        e.fire_timer -= edt * fire_scale;
                        if e.fire_timer <= 0.0 && e.pos.y > 55.0 {
                            e.telegraph_duration = (1.05 / fire_scale.sqrt()).clamp(0.55, 1.05);
                            e.telegraph_timer = e.telegraph_duration;
                            e.telegraph_target = player_pos;
                        }
                    }
                }
                EnemyKind::AegisCruiser => {
                    let hover_y = 175.0 + (e.phase_offset * 13.0) % 95.0;
                    let dy = (hover_y - e.pos.y).clamp(-85.0, 95.0);
                    let dx = (player_pos.x - e.pos.x).clamp(-90.0, 90.0) * 0.7;
                    e.pos += vec2(dx, dy) * move_dt;
                    e.pos.x = e.pos.x.clamp(55.0, width - 55.0);

                    if e.shield < e.max_shield {
                        e.shield = (e.shield + edt * (4.5 * fire_scale)).min(e.max_shield);
                    }
                    e.fire_timer -= edt * fire_scale;
                    if e.fire_timer <= 0.0 && e.pos.y > 40.0 {
                        e.fire_timer = if e.elite { 1.45 } else { 1.72 };
                        let spreads: &[f32] = if e.elite || wave >= 6 {
                            &[-0.42, -0.21, 0.0, 0.21, 0.42]
                        } else {
                            &[-0.24, 0.0, 0.24]
                        };
                        for &spread in spreads {
                            let a = e.aim_angle + spread;
                            new_projectiles.push(EnemyProjectile {
                                id: 0,
                                pos: e.pos + vec2(a.cos(), a.sin()) * 24.0,
                                vel: vec2(a.cos(), a.sin()) * (275.0 * proj_scale),
                                radius: 5.5,
                                damage: 12.0 * dmg_scale,
                                color: NEON_ORANGE,
                                life: 3.4,
                                is_beam_lance: true,
                            });
                        }
                    }
                }
                EnemyKind::NovaMine => {
                    let dir = (player_pos - e.pos).normalize_or_zero();
                    e.pos += (dir * 90.0 + vec2(0.0, 42.0)) * move_dt;
                }
                EnemyKind::OrbitalTurret => {
                    let target_y = 155.0 + (e.phase_offset * 29.0) % 130.0;
                    let dy = (target_y - e.pos.y).clamp(-90.0, 110.0);
                    let dx = (e.age * 0.95 + e.phase_offset).cos() * 115.0;
                    e.pos += vec2(dx, dy) * move_dt;
                    e.pos.x = e.pos.x.clamp(56.0, width - 56.0);

                    e.fire_timer -= edt * fire_scale;
                    if e.fire_timer <= 0.0 && e.pos.y > 45.0 {
                        e.fire_timer = if e.elite { 0.48 } else { 0.56 };
                        let base_a = e.age * 2.4;
                        let spokes = if e.elite || wave >= 9 {
                            8
                        } else if wave >= 6 {
                            6
                        } else {
                            4
                        };
                        for k in 0..spokes {
                            let a = base_a + k as f32 * (TAU / spokes as f32);
                            new_projectiles.push(EnemyProjectile {
                                id: 0,
                                pos: e.pos + vec2(a.cos(), a.sin()) * 22.0,
                                vel: vec2(a.cos(), a.sin()) * (225.0 * proj_scale),
                                radius: 5.0,
                                damage: 11.0 * dmg_scale,
                                color: NEON_VIOLET,
                                life: 3.6,
                                is_beam_lance: false,
                            });
                        }
                    }
                }
                EnemyKind::DreadnoughtBoss => {
                    let target_y = 148.0;
                    let dy = (target_y - e.pos.y).clamp(-80.0, 105.0);
                    let hp_ratio = (e.hp / e.max_hp).clamp(0.0, 1.0);
                    let enraged = hp_ratio < 0.40;
                    let patrol_speed = (if enraged { 1.45 } else { 0.88 }) * (1.0 + (boss_tier - 1) as f32 * 0.22);
                    let target_x = width * 0.5 + (e.age * patrol_speed).sin() * (width * 0.30);
                    let dx = (target_x - e.pos.x) * 2.4;
                    e.pos += vec2(dx, dy) * edt;

                    if e.telegraph_timer > 0.0 {
                        e.telegraph_timer -= edt;
                        if e.telegraph_timer <= 0.0 {
                            e.boss_beam_timer = 1.25 + (boss_tier.saturating_sub(1) as f32 * 0.18).min(0.5);
                        }
                    } else if e.boss_beam_timer > 0.0 {
                        e.boss_beam_timer -= edt;
                        let sweep = (1.25 - e.boss_beam_timer) * (0.88 + (boss_tier - 1) as f32 * 0.15) - 0.55;
                        for side in [-1.0f32, 1.0] {
                            let emitter = e.pos + vec2(side * 54.0, 26.0);
                            let ang = std::f32::consts::FRAC_PI_2 + sweep * side * 0.68;
                            let dir = vec2(ang.cos(), ang.sin());
                            new_beams.push(EnemyBeamHazard {
                                origin: emitter,
                                end: emitter + dir * 1200.0,
                                width: 17.0 + (boss_tier - 1) as f32 * 2.5,
                                color: NEON_MAGENTA,
                                damage_per_sec: 95.0 * dmg_scale,
                                life: dt.max(0.025) * 1.4,
                                max_life: 0.08,
                            });
                        }
                        // Mk-II+ Dreadnoughts (Wave 8, 12+) ALSO fire a center tracking core beam!
                        if boss_tier >= 2 {
                            let core_dir = (player_pos - e.pos).normalize_or_zero();
                            new_beams.push(EnemyBeamHazard {
                                origin: e.pos + vec2(0.0, 34.0),
                                end: e.pos + core_dir * 1200.0,
                                width: 13.0,
                                color: NEON_GOLD,
                                damage_per_sec: 85.0 * dmg_scale,
                                life: dt.max(0.025) * 1.3,
                                max_life: 0.08,
                            });
                        }
                    } else {
                        e.fire_timer -= edt * (1.0 + (boss_tier - 1) as f32 * 0.25);
                        if e.fire_timer <= 0.0 && e.pos.y > 95.0 {
                            e.boss_pattern = (e.boss_pattern + 1) % 3;
                            match e.boss_pattern {
                                0 => {
                                    // Escalating fan volley (7 -> 11 -> 13 shots)
                                    let shots = (7 + (boss_tier - 1) * 2 + if enraged { 2 } else { 0 }).min(15);
                                    for s in 0..shots {
                                        let frac = s as f32 / (shots - 1) as f32 - 0.5;
                                        let a = e.aim_angle + frac * 1.48;
                                        new_projectiles.push(EnemyProjectile {
                                            id: 0,
                                            pos: e.pos + vec2(0.0, 32.0),
                                            vel: vec2(a.cos(), a.sin()) * (295.0 * proj_scale),
                                            radius: 6.5,
                                            damage: 14.0 * dmg_scale,
                                            color: NEON_CRIMSON,
                                            life: 3.6,
                                            is_beam_lance: true,
                                        });
                                    }
                                    e.fire_timer = if enraged { 0.95 } else { 1.32 };
                                }
                                1 => {
                                    // Charge sweeping mega-lasers!
                                    e.telegraph_duration = (1.08 - (boss_tier - 1) as f32 * 0.14).max(0.68);
                                    e.telegraph_timer = e.telegraph_duration;
                                    e.telegraph_target = player_pos;
                                    e.fire_timer = 1.45;
                                }
                                _ => {
                                    // Escalating spiral bomb ring + launch escorts
                                    let bombs = (12 + (boss_tier - 1) * 4).min(24);
                                    for k in 0..bombs {
                                        let a = e.age + k as f32 * (TAU / bombs as f32);
                                        new_projectiles.push(EnemyProjectile {
                                            id: 0,
                                            pos: e.pos,
                                            vel: vec2(a.cos(), a.sin()) * (235.0 * proj_scale),
                                            radius: 5.5,
                                            damage: 12.0 * dmg_scale,
                                            color: NEON_GOLD,
                                            life: 3.8,
                                            is_beam_lance: false,
                                        });
                                    }
                                    spawn_drones += (boss_tier as usize).min(3);
                                    e.fire_timer = if enraged { 1.1 } else { 1.38 };
                                }
                            }
                        }
                    }
                }
            }

            // Collision with player ship
            let dist = e.pos.distance(player_pos);
            if dist < e.radius + self.player.radius() {
                contact_damage += if e.kind == EnemyKind::DreadnoughtBoss { 28.0 } else { 22.0 };
                if e.kind != EnemyKind::DreadnoughtBoss {
                    remove_ids.push(e.id);
                }
            }

            // Despawn if drifted far off bottom
            if e.kind != EnemyKind::DreadnoughtBoss && e.pos.y > height + 90.0 {
                remove_ids.push(e.id);
            }
        }

        for p in &mut new_projectiles {
            p.id = self.alloc_id();
        }
        self.enemy_projectiles.extend(new_projectiles);
        self.enemy_beams.extend(new_beams);

        for _ in 0..spawn_drones {
            if self.enemies.len() < 12 {
                self.spawn_enemy(EnemyKind::Swarmer);
            }
        }

        for id in remove_ids {
            if let Some(pos_idx) = self.enemies.iter().position(|e| e.id == id) {
                let pos = self.enemies[pos_idx].pos;
                self.enemies.swap_remove(pos_idx);
                self.spawn_sparks(pos, NEON_CRIMSON, 10, 180.0);
            }
        }

        if contact_damage > 0.0 {
            self.damage_player(contact_damage, audio);
        }
    }

    /// Automatically launches a homing point-defense flare to intercept incoming
    /// enemy bombs/projectiles — ONLY when the player is actively firing (never idle)
    /// and the system is armed & off cooldown.
    pub fn try_auto_launch_flare(&mut self, firing: bool, audio: Option<&SoundBank>) -> bool {
        if !firing || !self.player.flare_armed || self.player.flare_cooldown > 0.0 {
            return false;
        }

        let max_range = 380.0;
        let mut best: Option<(u64, Vec2, f32)> = None;

        for proj in &self.enemy_projectiles {
            // Skip projectiles already targeted by an active flare
            if self.flares.iter().any(|f| f.target_proj_id == proj.id) {
                continue;
            }
            let to_player = self.player.pos - proj.pos;
            let dist = to_player.length();
            if dist > max_range || dist < 1.0 {
                continue;
            }
            // Prefer projectiles actively approaching the player
            let closing = proj.vel.normalize_or_zero().dot(to_player / dist);
            if closing < -0.25 && dist > 140.0 {
                continue;
            }
            let threat_score = dist - closing * 110.0;
            if best.map_or(true, |(_, _, best_score)| threat_score < best_score) {
                best = Some((proj.id, proj.pos, threat_score));
            }
        }

        let Some((target_id, target_pos, _)) = best else {
            return false;
        };

        let to_target = (target_pos - self.player.pos).normalize_or_zero();
        let right = vec2(-self.player.aim_dir.y, self.player.aim_dir.x);
        let side = if (target_pos - self.player.pos).dot(right) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let launch_pos = self.player.pos + right * (side * 16.0);
        // Kick outward slightly then whip into the target for a cool missile-flare arc
        let initial_dir = (to_target * 0.72 + right * (side * 0.45)).normalize_or_zero();

        self.flares.push(InterceptorFlare {
            pos: launch_pos,
            vel: initial_dir * 680.0,
            target_proj_id: target_id,
            life: 1.5,
            trail: vec![launch_pos],
        });

        let cd = if self.player.is_overdrive_active() {
            (self.player.flare_max_cooldown * 0.52).max(0.35)
        } else {
            self.player.flare_max_cooldown
        };
        self.player.flare_cooldown = cd;

        if let Some(snd) = audio {
            snd.play_flare_launch();
        }
        self.spawn_sparks(launch_pos, NEON_GOLD, 6, 140.0);
        true
    }

    pub fn update_flares(&mut self, dt: f32, audio: Option<&SoundBank>) {
        let mut i = 0;
        while i < self.flares.len() {
            let mut detonate_pos: Option<Vec2> = None;
            let mut expired = false;

            {
                let flare = &mut self.flares[i];
                flare.life -= dt;
                if flare.life <= 0.0 {
                    expired = true;
                } else {
                    // Find locked target projectile; if gone, re-acquire nearest enemy projectile
                    let mut target_pos = self
                        .enemy_projectiles
                        .iter()
                        .find(|p| p.id == flare.target_proj_id)
                        .map(|p| p.pos);

                    if target_pos.is_none() {
                        if let Some(nearest) = self.enemy_projectiles.iter().min_by(|a, b| {
                            let da = a.pos.distance_squared(flare.pos);
                            let db = b.pos.distance_squared(flare.pos);
                            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                        }) {
                            if nearest.pos.distance(flare.pos) < 260.0 {
                                flare.target_proj_id = nearest.id;
                                target_pos = Some(nearest.pos);
                            }
                        }
                    }

                    if let Some(tp) = target_pos {
                        let desired = (tp - flare.pos).normalize_or_zero() * 940.0;
                        flare.vel = flare.vel.lerp(desired, (dt * 15.0).min(1.0));
                        let speed = flare.vel.length().max(720.0);
                        flare.vel = flare.vel.normalize_or_zero() * speed;
                    }

                    flare.pos += flare.vel * dt;
                    flare.trail.push(flare.pos);
                    if flare.trail.len() > 14 {
                        flare.trail.remove(0);
                    }

                    // Check interception against any enemy projectile
                    let hit_any = self.enemy_projectiles.iter().any(|p| {
                        p.pos.distance(flare.pos) <= p.radius + 16.0
                    });
                    if hit_any {
                        detonate_pos = Some(flare.pos);
                    }
                }
            }

            if let Some(blast_pos) = detonate_pos {
                self.flares.swap_remove(i);
                // Destroy the intercepted bomb + any tightly clustered bombs within upgraded blast radius!
                let blast_radius = 46.0 + self.upgrades.flare_blast_bonus;
                let before = self.enemy_projectiles.len();
                self.enemy_projectiles
                    .retain(|p| p.pos.distance(blast_pos) > blast_radius + p.radius);
                let destroyed = before.saturating_sub(self.enemy_projectiles.len()).max(1);

                let bonus = (destroyed as u64) * 25;
                self.score += bonus;
                if self.score > self.save.high_score {
                    self.save.high_score = self.score;
                    self.new_high_score = true;
                }

                if let Some(snd) = audio {
                    snd.play_flare_intercept();
                }
                self.spawn_sparks(blast_pos, NEON_GOLD, 12, 220.0);
                self.spawn_sparks(blast_pos, NEON_CYAN, 6, 150.0);
                self.shockwaves.push(Shockwave {
                    pos: blast_pos,
                    radius: 5.0,
                    max_radius: 50.0,
                    color: NEON_GOLD,
                    life: 0.24,
                    max_life: 0.24,
                    thickness: 3.0,
                });
                let label = if destroyed > 1 {
                    format!("INTERCEPT x{} +{}", destroyed, bonus)
                } else {
                    format!("INTERCEPT +{}", bonus)
                };
                self.spawn_floating_text(blast_pos + vec2(0.0, -12.0), &label, NEON_GOLD, 0.9);
            } else if expired {
                self.flares.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn update_enemy_hazards(&mut self, dt: f32, audio: &SoundBank) {
        let mut i = 0;
        while i < self.enemy_projectiles.len() {
            let p = &mut self.enemy_projectiles[i];
            p.pos += p.vel * dt;
            p.life -= dt;
            let hit = p.pos.distance(self.player.pos) < p.radius + self.player.radius() * 0.82;
            let out = p.life <= 0.0
                || p.pos.x < -40.0
                || p.pos.x > self.width + 40.0
                || p.pos.y < -40.0
                || p.pos.y > self.height + 40.0;
            if hit {
                let dmg = p.damage;
                let pos = p.pos;
                let col = p.color;
                self.enemy_projectiles.swap_remove(i);
                self.spawn_sparks(pos, col, 8, 180.0);
                self.damage_player(dmg, audio);
            } else if out {
                self.enemy_projectiles.swap_remove(i);
            } else {
                i += 1;
            }
        }

        let mut j = 0;
        while j < self.enemy_beams.len() {
            let hit_dmg = {
                let b = &mut self.enemy_beams[j];
                b.life -= dt;
                let r = self.player.radius() + b.width * 0.45;
                if segment_circle_distance_sq(b.origin, b.end, self.player.pos) <= r * r {
                    b.damage_per_sec * dt
                } else {
                    0.0
                }
            };
            if hit_dmg > 0.0 {
                self.damage_player(hit_dmg.max(12.0), audio);
            }
            if self.enemy_beams[j].life <= 0.0 {
                self.enemy_beams.swap_remove(j);
            } else {
                j += 1;
            }
        }
    }

    fn damage_player(&mut self, amount: f32, audio: &SoundBank) {
        if self.player.invuln_timer > 0.0 {
            return;
        }
        self.player.shield_regen_delay = 3.2;
        self.player.invuln_timer = 0.24;
        self.screen_shake = self.screen_shake.max(10.0);
        self.chromatic_flash = 0.55;

        let mut rem = amount;
        if self.player.shield > 0.0 {
            let absorbed = self.player.shield.min(rem);
            self.player.shield -= absorbed;
            rem -= absorbed;
            self.player.shield_flash = 1.0;
            audio.play_shield_hit();
        }
        if rem > 0.0 {
            self.player.hp = (self.player.hp - rem).max(0.0);
            self.player.damage_flash = 1.0;
            self.combo = 0;
            self.combo_timer = 0.0;
            audio.play_explosion_small();
            self.spawn_sparks(self.player.pos, NEON_CRIMSON, 12, 220.0);
        }
    }

    fn spawn_powerup(&mut self, pos: Vec2, forced: Option<PowerUpKind>) {
        let kind = forced.unwrap_or_else(|| {
            let r = self.next_rand();
            if r < 0.28 {
                PowerUpKind::HullRepair
            } else if r < 0.56 {
                PowerUpKind::ShieldSurge
            } else if r < 0.80 {
                PowerUpKind::OverdriveCell
            } else {
                PowerUpKind::RapidOverclock
            }
        });
        let vx = self.rand_range(-24.0, 24.0);
        self.powerups.push(PowerUp {
            pos,
            vel: vec2(vx, 62.0),
            kind,
            life: 11.0,
            pulse: 0.0,
        });
    }

    fn update_powerups(&mut self, dt: f32, audio: &SoundBank) {
        let mut i = 0;
        while i < self.powerups.len() {
            let picked = {
                let p = &mut self.powerups[i];
                p.life -= dt;
                p.pulse += dt * 5.0;
                let to_player = self.player.pos - p.pos;
                let dist = to_player.length();
                if dist < 170.0 && dist > 1.0 {
                    p.vel = p.vel.lerp(to_player.normalize() * 340.0, (dt * 7.5).min(1.0));
                }
                p.pos += p.vel * dt;
                dist < self.player.radius() + 18.0
            };

            if picked {
                let p = self.powerups.swap_remove(i);
                audio.play_powerup();
                let color = match p.kind {
                    PowerUpKind::HullRepair => {
                        self.player.hp = (self.player.hp + 26.0).min(self.player.max_hp);
                        NEON_EMERALD
                    }
                    PowerUpKind::ShieldSurge => {
                        self.player.shield = (self.player.shield + 45.0).min(self.player.max_shield);
                        self.player.shield_flash = 0.85;
                        NEON_CYAN
                    }
                    PowerUpKind::OverdriveCell => {
                        self.player.overdrive = (self.player.overdrive + 38.0).min(100.0);
                        NEON_MAGENTA
                    }
                    PowerUpKind::RapidOverclock => {
                        self.player.rapid_buff_timer = 7.0;
                        NEON_GOLD
                    }
                };
                self.spawn_floating_text(p.pos + vec2(0.0, -14.0), p.kind.label(), color, 1.05);
                self.shockwaves.push(Shockwave {
                    pos: p.pos,
                    radius: 6.0,
                    max_radius: 48.0,
                    color,
                    life: 0.26,
                    max_life: 0.26,
                    thickness: 2.4,
                });
            } else if self.powerups[i].life <= 0.0 || self.powerups[i].pos.y > self.height + 40.0 {
                self.powerups.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn trigger_game_over(&mut self, audio: &SoundBank) {
        self.state = ScreenState::GameOver;
        audio.play_explosion_big();
        self.screen_shake = 24.0;
        self.chromatic_flash = 0.9;
        self.spawn_sparks(self.player.pos, NEON_CYAN, 40, 340.0);
        self.spawn_sparks(self.player.pos, NEON_ORANGE, 32, 260.0);
        self.persist_save();
    }

    pub fn spawn_sparks(&mut self, pos: Vec2, color: Color, count: usize, max_speed: f32) {
        for _ in 0..count {
            let ang = self.rand_range(0.0, TAU);
            let spd = self.rand_range(max_speed * 0.22, max_speed);
            let life = self.rand_range(0.18, 0.48);
            let size = self.rand_range(1.8, 4.4);
            self.particles.push(Particle {
                pos,
                vel: vec2(ang.cos() * spd, ang.sin() * spd),
                color,
                size,
                life,
                max_life: life,
                spark: true,
            });
        }
    }

    pub fn spawn_floating_text(&mut self, pos: Vec2, text: &str, color: Color, scale: f32) {
        self.floating_texts.push(FloatingText {
            pos,
            text: text.to_string(),
            color,
            life: 0.95,
            max_life: 0.95,
            scale,
        });
    }

    pub fn active_boss(&self) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.kind == EnemyKind::DreadnoughtBoss)
    }
}

pub fn spawn_bolts_for_blueprint(
    out: &mut Vec<PlayerLaserBolt>,
    ship_pos: Vec2,
    aim_dir: Vec2,
    bp: &LaserBlueprint,
    dmg_mult: f32,
    metrics: &crate::laser_forge::LaserMetrics,
) {
    let dir = aim_dir.normalize_or_zero();
    let dir = if dir.length_squared() < 0.01 {
        vec2(0.0, -1.0)
    } else {
        dir
    };
    let perp = vec2(-dir.y, dir.x);
    let barrels = bp.barrels.clamp(1, 5);
    let width = 3.2 + bp.caliber * 3.4;
    let damage = metrics.damage_per_shot * dmg_mult;

    match bp.emitter {
        EmitterType::PulseLance => {
            for b in 0..barrels {
                let offset = if barrels == 1 {
                    0.0
                } else {
                    (b as f32 - (barrels as f32 - 1.0) * 0.5) * 11.5
                };
                let origin = ship_pos + dir * 20.0 + perp * offset;
                out.push(PlayerLaserBolt {
                    pos: origin,
                    prev_pos: origin,
                    vel: dir * 980.0,
                    base_dir: dir,
                    damage,
                    width,
                    color: bp.primary_color(),
                    core_color: bp.core_color(),
                    life: 1.5,
                    bounces_left: 0,
                    pierce_left: 0,
                    helix_amp: 0.0,
                    helix_phase: 0.0,
                    helix_freq: 0.0,
                    mod_type: bp.mod_type,
                    trail: vec![origin],
                    hit_ids: Vec::new(),
                });
            }
        }
        EmitterType::PrismSplit => {
            let count = (barrels + 2) as usize;
            let total_spread = 0.42 + (barrels as f32 * 0.06);
            let base_angle = dir.y.atan2(dir.x);
            for k in 0..count {
                let frac = if count <= 1 {
                    0.0
                } else {
                    k as f32 / (count - 1) as f32 - 0.5
                };
                let a = base_angle + frac * total_spread;
                let ray_dir = vec2(a.cos(), a.sin());
                let hue = (bp.hue + frac * 110.0 + 360.0) % 360.0;
                let col = hsv_to_color(hue, 0.90, 1.0);
                let origin = ship_pos + ray_dir * 20.0;
                out.push(PlayerLaserBolt {
                    pos: origin,
                    prev_pos: origin,
                    vel: ray_dir * 860.0,
                    base_dir: ray_dir,
                    damage,
                    width: width * 0.85,
                    color: col,
                    core_color: laser_core_color(col),
                    life: 1.4,
                    bounces_left: 0,
                    pierce_left: 0,
                    helix_amp: 0.0,
                    helix_phase: 0.0,
                    helix_freq: 0.0,
                    mod_type: bp.mod_type,
                    trail: vec![origin],
                    hit_ids: Vec::new(),
                });
            }
        }
        EmitterType::RicochetRail => {
            let base_angle = dir.y.atan2(dir.x);
            for b in 0..barrels {
                let spread = if barrels == 1 {
                    0.0
                } else {
                    (b as f32 - (barrels as f32 - 1.0) * 0.5) * 0.09
                };
                let a = base_angle + spread;
                let ray_dir = vec2(a.cos(), a.sin());
                let origin = ship_pos + ray_dir * 22.0;
                out.push(PlayerLaserBolt {
                    pos: origin,
                    prev_pos: origin,
                    vel: ray_dir * 1240.0,
                    base_dir: ray_dir,
                    damage,
                    width: width * 1.1,
                    color: bp.primary_color(),
                    core_color: bp.core_color(),
                    life: 2.1,
                    bounces_left: 2,
                    pierce_left: 2,
                    helix_amp: 0.0,
                    helix_phase: 0.0,
                    helix_freq: 0.0,
                    mod_type: bp.mod_type,
                    trail: vec![origin],
                    hit_ids: Vec::new(),
                });
            }
        }
        EmitterType::HelixWave => {
            for b in 0..barrels {
                let offset = if barrels == 1 {
                    0.0
                } else {
                    (b as f32 - (barrels as f32 - 1.0) * 0.5) * 14.0
                };
                for strand in 0..2 {
                    let phase = if strand == 0 { 0.0 } else { std::f32::consts::PI };
                    let col = if strand == 0 {
                        bp.primary_color()
                    } else {
                        bp.secondary_color()
                    };
                    let origin = ship_pos + dir * 20.0 + perp * offset;
                    out.push(PlayerLaserBolt {
                        pos: origin,
                        prev_pos: origin,
                        vel: dir * 790.0,
                        base_dir: dir,
                        damage: damage * 0.78,
                        width: width * 0.85,
                        color: col,
                        core_color: laser_core_color(col),
                        life: 1.6,
                        bounces_left: 0,
                        pierce_left: 1,
                        helix_amp: 28.0 + bp.caliber * 6.0,
                        helix_phase: phase,
                        helix_freq: 22.0,
                        mod_type: bp.mod_type,
                        trail: vec![origin],
                        hit_ids: Vec::new(),
                    });
                }
            }
        }
        EmitterType::HyperBeam => {}
    }
}

pub fn make_lightning_arc(start: Vec2, end: Vec2, color: Color, life: f32, width: f32) -> LightningArc {
    let segs = 6usize;
    let delta = end - start;
    let len = delta.length().max(1.0);
    let perp = vec2(-delta.y / len, delta.x / len);
    let mut points = Vec::with_capacity(segs + 1);
    points.push(start);
    let mut seed = ((start.x * 31.0 + end.y * 17.0).abs() as u32) ^ 0x5A17_9C31;
    for s in 1..segs {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let jitter = (((seed >> 10) as f32 / (1u32 << 22) as f32) * 2.0 - 1.0) * (len * 0.14).min(24.0);
        let t = s as f32 / segs as f32;
        points.push(start + delta * t + perp * jitter);
    }
    points.push(end);
    LightningArc {
        points,
        color,
        life,
        max_life: life,
        width,
    }
}

pub fn segment_circle_distance_sq(a: Vec2, b: Vec2, center: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-6 {
        return a.distance_squared(center);
    }
    let t = ((center - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    let closest = a + ab * t;
    closest.distance_squared(center)
}

pub fn ray_circle_hit(origin: Vec2, dir: Vec2, center: Vec2, radius: f32) -> Option<f32> {
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.length_squared() - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    if t >= 0.0 {
        Some(t)
    } else {
        let t2 = -b + disc.sqrt();
        if t2 >= 0.0 {
            Some(0.0)
        } else {
            None
        }
    }
}

fn clamp_ray_to_rect(origin: Vec2, dir: Vec2, max_len: f32, rect: Rect) -> Vec2 {
    let mut best_t = max_len;
    if dir.x.abs() > 1e-4 {
        let tx1 = (rect.x + 6.0 - origin.x) / dir.x;
        let tx2 = (rect.x + rect.w - 6.0 - origin.x) / dir.x;
        if tx1 > 0.0 {
            best_t = best_t.min(tx1);
        }
        if tx2 > 0.0 {
            best_t = best_t.min(tx2);
        }
    }
    if dir.y.abs() > 1e-4 {
        let ty1 = (rect.y + 6.0 - origin.y) / dir.y;
        let ty2 = (rect.y + rect.h - 6.0 - origin.y) / dir.y;
        if ty1 > 0.0 {
            best_t = best_t.min(ty1);
        }
        if ty2 > 0.0 {
            best_t = best_t.min(ty2);
        }
    }
    origin + dir * best_t.max(10.0)
}

fn update_particles(particles: &mut Vec<Particle>, dt: f32) {
    let mut i = 0;
    while i < particles.len() {
        let p = &mut particles[i];
        p.life -= dt;
        p.pos += p.vel * dt;
        p.vel *= (1.0 - dt * 2.8).max(0.0);
        if p.life <= 0.0 {
            particles.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

fn update_shockwaves(waves: &mut Vec<Shockwave>, dt: f32) {
    let mut i = 0;
    while i < waves.len() {
        waves[i].life -= dt;
        let t = 1.0 - (waves[i].life / waves[i].max_life).clamp(0.0, 1.0);
        waves[i].radius = waves[i].max_radius * (1.0 - (1.0 - t).powi(3));
        if waves[i].life <= 0.0 {
            waves.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

fn update_arcs(arcs: &mut Vec<LightningArc>, dt: f32) {
    let mut i = 0;
    while i < arcs.len() {
        arcs[i].life -= dt;
        if arcs[i].life <= 0.0 {
            arcs.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

fn update_floating_texts(texts: &mut Vec<FloatingText>, dt: f32) {
    let mut i = 0;
    while i < texts.len() {
        texts[i].life -= dt;
        texts[i].pos.y -= dt * 36.0;
        if texts[i].life <= 0.0 {
            texts.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

fn update_afterimages(images: &mut Vec<AfterImage>, dt: f32) {
    let mut i = 0;
    while i < images.len() {
        images[i].life -= dt;
        if images[i].life <= 0.0 {
            images.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

fn save_file_path() -> PathBuf {
    PathBuf::from("hyperion_save.json")
}

pub fn load_save_data() -> SaveData {
    std::fs::read_to_string(save_file_path())
        .ok()
        .and_then(|s| serde_json::from_str::<SaveData>(&s).ok())
        .unwrap_or_default()
}

pub fn write_save_data(data: &SaveData) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::fs::write(save_file_path(), json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{encode_wav, synth_space_song};

    #[test]
    fn ray_circle_intersection_hits_ahead_and_misses_behind() {
        let hit = ray_circle_hit(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(50.0, 0.0), 10.0);
        assert!(hit.is_some());
        assert!((hit.unwrap() - 40.0).abs() < 1e-3);

        let behind = ray_circle_hit(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(-50.0, 0.0), 10.0);
        assert!(behind.is_none());
    }

    #[test]
    fn segment_circle_distance_detects_grazing_laser() {
        let d2 = segment_circle_distance_sq(vec2(0.0, 0.0), vec2(100.0, 0.0), vec2(50.0, 5.0));
        assert!((d2 - 25.0).abs() < 1e-4);
    }

    #[test]
    fn all_laser_blueprints_produce_valid_bolts_and_metrics() {
        let presets = LaserBlueprint::preset_loadout();
        for bp in &presets {
            let m = bp.metrics();
            assert!(m.dps > 40.0, "expected positive dps for {}", bp.name);
            assert!(m.heat_load >= 0.15 && m.heat_load <= 1.0);
            let mut bolts = Vec::new();
            spawn_bolts_for_blueprint(&mut bolts, vec2(400.0, 400.0), vec2(0.0, -1.0), bp, 1.0, &m);
            if bp.emitter == EmitterType::HyperBeam {
                assert!(bolts.is_empty());
            } else {
                assert!(!bolts.is_empty(), "expected bolts for {}", bp.name);
            }
        }
    }

    #[test]
    fn wav_encoder_emits_valid_riff_header() {
        let wav = encode_wav(&[0.0, 0.5, -0.5, 0.25]);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(wav.len(), 44 + 8);
    }

    #[test]
    fn space_song_synthesizer_emits_non_silent_15s_wav() {
        for track in SpaceTrack::ALL {
            let wav = synth_space_song(track);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert!(
                wav.len() > 500_000,
                "expected multi-second WAV track for {:?}, got {} bytes",
                track,
                wav.len()
            );
            assert!(wav[44..].iter().any(|&b| b != 0));
        }
    }

    #[test]
    fn wave_10_scales_significantly_harder_than_wave_5() {
        let mut game = Game::new(1280.0, 800.0);
        game.wave = 5;
        let hp5 = game.wave_hp_scale();
        let spd5 = game.enemy_speed_scale();
        let fr5 = game.enemy_fire_rate_scale();
        let elite5 = game.elite_chance();

        game.wave = 10;
        assert!(game.wave_hp_scale() > hp5 * 1.6);
        assert!(game.enemy_speed_scale() > spd5);
        assert!(game.enemy_fire_rate_scale() > fr5);
        assert!(game.elite_chance() > elite5);
    }

    #[test]
    fn wave_buff_choices_upgrade_ship_and_advance_wave() {
        let mut game = Game::new(1280.0, 800.0);
        game.wave = 4;
        game.pending_buffs = vec![
            BuffChoice { kind: BuffKind::PlasmaAmp, boss_tier: true },
            BuffChoice { kind: BuffKind::FlareOverclock, boss_tier: true },
            BuffChoice { kind: BuffKind::ReinforcedHull, boss_tier: true },
        ];
        let base_dmg = game.upgrades.damage_mult;
        game.apply_buff_choice(0, None);
        assert!(game.upgrades.damage_mult > base_dmg + 0.25);
        assert_eq!(game.wave, 5);
        assert_eq!(game.upgrades.total_buffs, 1);
    }

    #[test]
    fn save_data_roundtrips_json() {
        let original = SaveData::default();
        let json = serde_json::to_string(&original).expect("serialize");
        let parsed: SaveData = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.custom_laser.name, original.custom_laser.name);
        assert_eq!(parsed.custom_laser.emitter, original.custom_laser.emitter);
    }

    #[test]
    fn auto_flare_only_launches_when_firing_and_intercepts_bomb_with_cooldown() {
        let mut game = Game::new(1280.0, 800.0);
        game.player.pos = vec2(640.0, 600.0);
        game.enemy_projectiles.push(EnemyProjectile {
            id: 42,
            pos: vec2(640.0, 420.0),
            vel: vec2(0.0, 220.0),
            radius: 6.0,
            damage: 14.0,
            color: NEON_MAGENTA,
            life: 3.0,
            is_beam_lance: false,
        });

        // When idle (not firing), flare must NOT launch
        assert!(!game.try_auto_launch_flare(false, None));
        assert!(game.flares.is_empty());

        // When firing & armed, flare launches and starts cooldown
        assert!(game.try_auto_launch_flare(true, None));
        assert_eq!(game.flares.len(), 1);
        assert!(game.player.flare_cooldown > 1.0);

        // Cooldown prevents immediate second launch even if another bomb arrives
        game.enemy_projectiles.push(EnemyProjectile {
            id: 43,
            pos: vec2(500.0, 450.0),
            vel: vec2(120.0, 120.0),
            radius: 6.0,
            damage: 14.0,
            color: NEON_CRIMSON,
            life: 3.0,
            is_beam_lance: false,
        });
        assert!(!game.try_auto_launch_flare(true, None));

        // Step flare physics until it intercepts bomb #42
        for _ in 0..40 {
            game.update_flares(0.016, None);
        }
        assert!(
            !game.enemy_projectiles.iter().any(|p| p.id == 42),
            "expected flare to intercept bomb #42"
        );
        assert!(game.score >= 25);
    }
}
