use macroquad::prelude::*;

use crate::laser_forge::LaserMod;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuffKind {
    PlasmaAmp,
    HyperCycler,
    ReinforcedHull,
    AegisCapacitor,
    FlareOverclock,
    PhaseThrusters,
    OverdriveCore,
    CritResonator,
}

impl BuffKind {
    pub const ALL: [BuffKind; 8] = [
        BuffKind::PlasmaAmp,
        BuffKind::HyperCycler,
        BuffKind::ReinforcedHull,
        BuffKind::AegisCapacitor,
        BuffKind::FlareOverclock,
        BuffKind::PhaseThrusters,
        BuffKind::OverdriveCore,
        BuffKind::CritResonator,
    ];

    pub fn title(self) -> &'static str {
        match self {
            BuffKind::PlasmaAmp => "PLASMA AMPLIFIER",
            BuffKind::HyperCycler => "HYPER CYCLER",
            BuffKind::ReinforcedHull => "REINFORCED HULL",
            BuffKind::AegisCapacitor => "AEGIS CAPACITOR",
            BuffKind::FlareOverclock => "FLARE PDS OVERCLOCK",
            BuffKind::PhaseThrusters => "PHASE THRUSTERS",
            BuffKind::OverdriveCore => "OVERDRIVE CORE",
            BuffKind::CritResonator => "CRIT RESONATOR",
        }
    }

    pub fn stat_summary(self, boss_tier: bool) -> &'static str {
        match (self, boss_tier) {
            (BuffKind::PlasmaAmp, false) => "+18% Laser Damage (Stacks)",
            (BuffKind::PlasmaAmp, true) => "+30% Laser Damage (BOSS MK-II)",
            (BuffKind::HyperCycler, false) => "+15% Fire Rate  •  -14% Heat Buildup",
            (BuffKind::HyperCycler, true) => "+24% Fire Rate  •  -22% Heat Buildup",
            (BuffKind::ReinforcedHull, false) => "+30 Max Hull  •  Restore +50 Hull",
            (BuffKind::ReinforcedHull, true) => "+55 Max Hull  •  Full Hull Repair",
            (BuffKind::AegisCapacitor, false) => "+30 Max Shield  •  +35% Shield Regen",
            (BuffKind::AegisCapacitor, true) => "+50 Max Shield  •  +55% Shield Regen",
            (BuffKind::FlareOverclock, false) => "-24% Auto-Flare Cooldown  •  +20px Blast",
            (BuffKind::FlareOverclock, true) => "-35% Auto-Flare Cooldown  •  +34px Blast",
            (BuffKind::PhaseThrusters, false) => "+13% Thruster Speed  •  -22% Dash CD",
            (BuffKind::PhaseThrusters, true) => "+20% Thruster Speed  •  -34% Dash CD",
            (BuffKind::OverdriveCore, false) => "+30% Overdrive Charge  •  +1.5s Duration",
            (BuffKind::OverdriveCore, true) => "+50% Overdrive Charge  •  +2.5s Duration",
            (BuffKind::CritResonator, false) => "+18% Critical Laser Chance (2.0x Crit)",
            (BuffKind::CritResonator, true) => "+28% Critical Laser Chance (2.0x Crit)",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BuffChoice {
    pub kind: BuffKind,
    pub boss_tier: bool,
}

#[derive(Debug, Clone)]
pub struct RunUpgrades {
    pub damage_mult: f32,
    pub fire_rate_mult: f32,
    pub heat_scale: f32,
    pub speed_mult: f32,
    pub dash_cd_mult: f32,
    pub shield_regen_mult: f32,
    pub flare_cd_mult: f32,
    pub flare_blast_bonus: f32,
    pub overdrive_gain_mult: f32,
    pub overdrive_duration_bonus: f32,
    pub crit_chance: f32,
    pub total_buffs: u32,
}

impl Default for RunUpgrades {
    fn default() -> Self {
        Self {
            damage_mult: 1.0,
            fire_rate_mult: 1.0,
            heat_scale: 1.0,
            speed_mult: 1.0,
            dash_cd_mult: 1.0,
            shield_regen_mult: 1.0,
            flare_cd_mult: 1.0,
            flare_blast_bonus: 0.0,
            overdrive_gain_mult: 1.0,
            overdrive_duration_bonus: 0.0,
            crit_chance: 0.0,
            total_buffs: 0,
        }
    }
}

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
    pub flare_armed: bool,
    pub flare_cooldown: f32,
    pub flare_max_cooldown: f32,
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
            flare_armed: true,
            flare_cooldown: 0.0,
            flare_max_cooldown: 2.6,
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
    pub elite: bool,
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
    pub id: u64,
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub damage: f32,
    pub color: Color,
    pub life: f32,
    pub is_beam_lance: bool,
}

#[derive(Debug, Clone)]
pub struct InterceptorFlare {
    pub pos: Vec2,
    pub vel: Vec2,
    pub target_proj_id: u64,
    pub life: f32,
    pub trail: Vec<Vec2>,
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
