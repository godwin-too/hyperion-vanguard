use macroquad::prelude::Color;
use serde::{Deserialize, Serialize};

use crate::palette::{hsv_to_color, laser_core_color};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmitterType {
    PulseLance,
    HyperBeam,
    PrismSplit,
    RicochetRail,
    HelixWave,
}

impl EmitterType {
    pub const ALL: [EmitterType; 5] = [
        EmitterType::PulseLance,
        EmitterType::HyperBeam,
        EmitterType::PrismSplit,
        EmitterType::RicochetRail,
        EmitterType::HelixWave,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EmitterType::PulseLance => "PULSE LANCE",
            EmitterType::HyperBeam => "HYPER BEAM",
            EmitterType::PrismSplit => "PRISM SPLIT",
            EmitterType::RicochetRail => "RICOCHET RAIL",
            EmitterType::HelixWave => "HELIX WAVE",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            EmitterType::PulseLance => "PULSE",
            EmitterType::HyperBeam => "BEAM",
            EmitterType::PrismSplit => "PRISM",
            EmitterType::RicochetRail => "RAIL",
            EmitterType::HelixWave => "HELIX",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            EmitterType::PulseLance => "High-velocity focused plasma bolts with razor accuracy",
            EmitterType::HyperBeam => "Sustained piercing thermal ray with arcing discharge",
            EmitterType::PrismSplit => "Refracts into a wide chromatic fan of laser lances",
            EmitterType::RicochetRail => "Hyper-sonic rail laser that rebounds off arena walls",
            EmitterType::HelixWave => "Braided twin sinusoidal energy ribbons that sweep wide",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaserMod {
    None,
    CryoSlow,
    ChainArc,
    VampiricShield,
    VolatileNova,
}

impl LaserMod {
    pub const ALL: [LaserMod; 5] = [
        LaserMod::None,
        LaserMod::CryoSlow,
        LaserMod::ChainArc,
        LaserMod::VampiricShield,
        LaserMod::VolatileNova,
    ];

    pub fn label(self) -> &'static str {
        match self {
            LaserMod::None => "STANDARD",
            LaserMod::CryoSlow => "CRYO STASIS",
            LaserMod::ChainArc => "TESLA ARC",
            LaserMod::VampiricShield => "SIPHON CORE",
            LaserMod::VolatileNova => "NOVA BURST",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            LaserMod::None => "Balanced output with low thermal load",
            LaserMod::CryoSlow => "Chills struck targets, slowing movement by 45%",
            LaserMod::ChainArc => "Arcs high-voltage lightning to nearby hostiles",
            LaserMod::VampiricShield => "Restores ship shield energy on enemy kills",
            LaserMod::VolatileNova => "Kills trigger an explosive plasma shockwave",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaserBlueprint {
    pub name: String,
    pub emitter: EmitterType,
    /// Hue in degrees (0.0..360.0)
    pub hue: f32,
    /// Relative beam caliber (0.6..2.2)
    pub caliber: f32,
    /// Relative fire cadence (0.5..1.8)
    pub cadence: f32,
    /// Barrel count: 1, 2, 3, or 5
    pub barrels: u8,
    pub mod_type: LaserMod,
}

#[derive(Debug, Clone, Copy)]
pub struct LaserMetrics {
    pub dps: f32,
    pub heat_load: f32,
    pub coverage: f32,
    pub damage_per_shot: f32,
    pub fire_interval: f32,
}

impl LaserBlueprint {
    pub fn primary_color(&self) -> Color {
        hsv_to_color(self.hue, 0.88, 1.0)
    }

    pub fn core_color(&self) -> Color {
        laser_core_color(self.primary_color())
    }

    pub fn secondary_color(&self) -> Color {
        hsv_to_color((self.hue + 42.0) % 360.0, 0.85, 1.0)
    }

    /// Compute balanced combat stats from blueprint parameters so custom lasers
    /// feel unique while staying fun and responsive.
    pub fn metrics(&self) -> LaserMetrics {
        let barrels = self.barrels.clamp(1, 5) as f32;
        let caliber = self.caliber.clamp(0.6, 2.2);
        let cadence = self.cadence.clamp(0.5, 1.8);

        let (base_dmg, base_interval, coverage_base) = match self.emitter {
            EmitterType::PulseLance => (20.0, 0.145, 0.42),
            EmitterType::HyperBeam => (118.0, 0.05, 0.65),
            EmitterType::PrismSplit => (14.5, 0.21, 0.92),
            EmitterType::RicochetRail => (36.0, 0.28, 0.78),
            EmitterType::HelixWave => (17.5, 0.16, 0.72),
        };

        let fire_interval = (base_interval / cadence).clamp(0.04, 0.65);

        // Multi-barrel diminishes per-bolt damage slightly while raising total DPS and heat.
        let barrel_scale = 1.0 / (1.0 + (barrels - 1.0) * 0.24);
        let caliber_dmg = 0.72 + caliber * 0.34;
        let mod_heat = match self.mod_type {
            LaserMod::None => 1.0,
            LaserMod::CryoSlow => 1.08,
            LaserMod::ChainArc => 1.18,
            LaserMod::VampiricShield => 1.12,
            LaserMod::VolatileNova => 1.22,
        };

        let damage_per_shot = base_dmg * barrel_scale * caliber_dmg;
        let effective_streams = match self.emitter {
            EmitterType::HyperBeam => 1.0 + (barrels - 1.0) * 0.32,
            EmitterType::PrismSplit => barrels + 2.0,
            EmitterType::HelixWave => barrels * 1.6,
            _ => barrels,
        };

        let dps = if self.emitter == EmitterType::HyperBeam {
            base_dmg * caliber_dmg * (0.75 + cadence * 0.35) * effective_streams
        } else {
            (damage_per_shot * effective_streams) / fire_interval
        };

        let heat_load = ((0.18 + caliber * 0.16 + cadence * 0.16 + barrels * 0.07) * mod_heat)
            .clamp(0.15, 1.0);
        let coverage = (coverage_base + (barrels - 1.0) * 0.08 + caliber * 0.06).clamp(0.2, 1.0);

        LaserMetrics {
            dps,
            heat_load,
            coverage,
            damage_per_shot,
            fire_interval,
        }
    }

    pub fn preset_loadout() -> [LaserBlueprint; 5] {
        [
            LaserBlueprint {
                name: "VANGUARD PULSE".to_string(),
                emitter: EmitterType::PulseLance,
                hue: 190.0,
                caliber: 1.05,
                cadence: 1.25,
                barrels: 2,
                mod_type: LaserMod::None,
            },
            LaserBlueprint {
                name: "SOLAR HYPERBEAM".to_string(),
                emitter: EmitterType::HyperBeam,
                hue: 38.0,
                caliber: 1.45,
                cadence: 1.1,
                barrels: 1,
                mod_type: LaserMod::ChainArc,
            },
            LaserBlueprint {
                name: "CHROMATIC PRISM".to_string(),
                emitter: EmitterType::PrismSplit,
                hue: 315.0,
                caliber: 0.95,
                cadence: 1.05,
                barrels: 3,
                mod_type: LaserMod::CryoSlow,
            },
            LaserBlueprint {
                name: "AEGIS RAILGUN".to_string(),
                emitter: EmitterType::RicochetRail,
                hue: 148.0,
                caliber: 1.35,
                cadence: 0.95,
                barrels: 1,
                mod_type: LaserMod::VolatileNova,
            },
            LaserBlueprint {
                name: "CUSTOM FORGE MK-I".to_string(),
                emitter: EmitterType::HelixWave,
                hue: 278.0,
                caliber: 1.25,
                cadence: 1.2,
                barrels: 2,
                mod_type: LaserMod::VampiricShield,
            },
        ]
    }
}

pub const SPECTRUM_PRESETS: [(&str, f32); 6] = [
    ("CYAN", 190.0),
    ("MAGENTA", 322.0),
    ("SOLAR", 40.0),
    ("ION GREEN", 148.0),
    ("CRIMSON", 354.0),
    ("ULTRAVIOLET", 272.0),
];
