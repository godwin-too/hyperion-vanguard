use macroquad::prelude::*;

use crate::laser_forge::LaserMod;

#[derive(Debug, Clone)]
pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub aim_dir: Vec2,
    pub tilt: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub shield: f32,
    pub max_shield: f32,
    pub shield_regen_delay: f32,
    pub shield_flash: f32,
    pub damage_flash: f32,
    pub fire_cooldown: f32,
    pub heat: f32,
    pub overheated: bool,
    pub dash_cooldown: f32,
    pub dash_timer: f32,
    pub invuln_timer: f32,
    pub overdrive: f32,        // 0..100
    pub overdrive_timer: f32,  // > 0 while active
    pub rapid_buff_timer: f32, // temporary powerup
    pub active_slot: usize,
    pub muzzle_flash: f32,
}

impl Player {
    pub fn new(pos: Vec2) -> Self {
        Self {
            pos,
            vel: Vec2::ZERO,
            aim_dir: vec2(0.0, -1.0),
            tilt: 0.0,
            hp: 100.0,
            max_hp: 100.0,
            shield: 80.0,
            max_shield: 80.0,
            shield_regen_delay: 0.0,
            shield_flash: 0.0,
            damage_flash: 0.0,
            fire_cooldown: 0.0,
            heat: 0.0,
            overheated: false,
            dash_cooldown: 0.0,
            dash_timer: 0.0,
            invuln_timer: 0.0,
            overdrive: 35.0,
            overdrive_timer: 0.0,
            rapid_buff_timer: 0.0,
            active_slot: 0,
            muzzle_flash: 0.0,
        }
    }

    pub fn radius(&self) -> f32 {
        17.0
    }

    pub fn is_overdrive_active(&self) -> bool {
        self.overdrive_timer > 0.0
    }
}

#[derive(Debug, Clone)]
pub struct PlayerLaserBolt {
    pub pos: Vec2,
    pub prev_pos: Vec2,
    pub vel: Vec2,
    pub base_dir: Vec2,
    pub damage: f32,
    pub width: f32,
    pub color: Color,
    pub core_color: Color,
    pub life: f32,
    pub bounces_left: u8,
    pub pierce_left: u8,
    pub helix_amp: f32,
    pub helix_phase: f32,
    pub helix_freq: f32,
    pub mod_type: LaserMod,
    pub trail: Vec<Vec2>,
    pub hit_ids: Vec<u64>,
}

#[derive(Debug, Clone)]
pub struct ActiveBeam {
    pub origin: Vec2,
    pub end: Vec2,
    pub width: f32,
    pub color: Color,
    pub core_color: Color,
    pub intensity: f32,
    pub hit_something: bool,
}

#[derive(Debug, Clone)]
pub struct LightningArc {
    pub points: Vec<Vec2>,
    pub color: Color,
    pub life: f32,
    pub max_life: f32,
    pub width: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Swarmer,
    ViperSniper,
    AegisCruiser,
    NovaMine,
    OrbitalTurret,
    DreadnoughtBoss,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub id: u64,
    pub kind: EnemyKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub shield: f32,
    pub max_shield: f32,
    pub score_value: u32,
    pub age: f32,
    pub phase_offset: f32,
    pub fire_timer: f32,
    pub hit_flash: f32,
    pub slow_timer: f32,
    pub aim_angle: f32,
    /// Sniper / Boss telegraph beam charge (0..1)
    pub telegraph_timer: f32,
    pub telegraph_duration: f32,
    pub telegraph_target: Vec2,
    pub boss_pattern: u8,
    pub boss_beam_timer: f32,
}

#[derive(Debug, Clone)]
pub struct EnemyProjectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub damage: f32,
    pub color: Color,
    pub life: f32,
    pub is_beam_lance: bool,
}

#[derive(Debug, Clone)]
pub struct EnemyBeamHazard {
    pub origin: Vec2,
    pub end: Vec2,
    pub width: f32,
    pub color: Color,
    pub damage_per_sec: f32,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerUpKind {
    HullRepair,
    ShieldSurge,
    OverdriveCell,
    RapidOverclock,
}

impl PowerUpKind {
    pub fn label(self) -> &'static str {
        match self {
            PowerUpKind::HullRepair => "+HULL",
            PowerUpKind::ShieldSurge => "+SHIELD",
            PowerUpKind::OverdriveCell => "+OVERDRIVE",
            PowerUpKind::RapidOverclock => "OVERCLOCK",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PowerUp {
    pub pos: Vec2,
    pub vel: Vec2,
    pub kind: PowerUpKind,
    pub life: f32,
    pub pulse: f32,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub color: Color,
    pub size: f32,
    pub life: f32,
    pub max_life: f32,
    pub spark: bool,
}

#[derive(Debug, Clone)]
pub struct Shockwave {
    pub pos: Vec2,
    pub radius: f32,
    pub max_radius: f32,
    pub color: Color,
    pub life: f32,
    pub max_life: f32,
    pub thickness: f32,
}

#[derive(Debug, Clone)]
pub struct FloatingText {
    pub pos: Vec2,
    pub text: String,
    pub color: Color,
    pub life: f32,
    pub max_life: f32,
    pub scale: f32,
}

#[derive(Debug, Clone)]
pub struct AfterImage {
    pub pos: Vec2,
    pub aim_dir: Vec2,
    pub tilt: f32,
    pub color: Color,
    pub life: f32,
    pub max_life: f32,
}
