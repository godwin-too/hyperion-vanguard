use std::f32::consts::TAU;

use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use serde::{Deserialize, Serialize};

const SAMPLE_RATE: u32 = 22_050;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpaceTrack {
    NebulaDrive,
    HypernovaOverdrive,
    AstralDrift,
    CyberVortex,
}

impl SpaceTrack {
    pub const ALL: [SpaceTrack; 4] = [
        SpaceTrack::NebulaDrive,
        SpaceTrack::HypernovaOverdrive,
        SpaceTrack::AstralDrift,
        SpaceTrack::CyberVortex,
    ];

    pub fn index(self) -> usize {
        match self {
            SpaceTrack::NebulaDrive => 0,
            SpaceTrack::HypernovaOverdrive => 1,
            SpaceTrack::AstralDrift => 2,
            SpaceTrack::CyberVortex => 3,
        }
    }

    pub fn next(self) -> Self {
        let idx = (self.index() + 1) % Self::ALL.len();
        Self::ALL[idx]
    }

    pub fn title(self) -> &'static str {
        match self {
            SpaceTrack::NebulaDrive => "01 // NEBULA DRIVE",
            SpaceTrack::HypernovaOverdrive => "02 // HYPERNOVA OVERDRIVE",
            SpaceTrack::AstralDrift => "03 // ASTRAL DRIFT",
            SpaceTrack::CyberVortex => "04 // CYBER VORTEX",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            SpaceTrack::NebulaDrive => "128 BPM • Heroic Synthwave Space Anthem (Am)",
            SpaceTrack::HypernovaOverdrive => "146 BPM • High-Velocity Darksynth Boss Rush (Dm)",
            SpaceTrack::AstralDrift => "102 BPM • Deep Cosmic Chillwave & Shimmer Pads (Em)",
            SpaceTrack::CyberVortex => "138 BPM • Retro Arcade Chiptune Hyper-Arps (F#m)",
        }
    }
}

pub struct SoundBank {
    pub muted: bool,
    pub music_enabled: bool,
    pub music_volume: f32, // 0.0..1.0 user setting
    pub sfx_volume: f32,   // 0.0..1.0 user setting
    pub active_track: SpaceTrack,
    playing_track: Option<SpaceTrack>,
    current_music_vol: f32,
    tracks: [Option<Sound>; 4],
    pulse: Option<Sound>,
    rail: Option<Sound>,
    beam_hum: Option<Sound>,
    explosion_small: Option<Sound>,
    explosion_big: Option<Sound>,
    hit_spark: Option<Sound>,
    shield_hit: Option<Sound>,
    powerup: Option<Sound>,
    overdrive: Option<Sound>,
    boss_siren: Option<Sound>,
    ui_click: Option<Sound>,
    flare_launch: Option<Sound>,
    flare_intercept: Option<Sound>,
}

impl SoundBank {
    pub async fn init(initial_track: SpaceTrack, music_volume: f32, sfx_volume: f32) -> Self {
        let tracks = [
            load_wav(synth_space_song(SpaceTrack::NebulaDrive)).await,
            load_wav(synth_space_song(SpaceTrack::HypernovaOverdrive)).await,
            load_wav(synth_space_song(SpaceTrack::AstralDrift)).await,
            load_wav(synth_space_song(SpaceTrack::CyberVortex)).await,
        ];

        let pulse = load_wav(synth_laser_pulse()).await;
        let rail = load_wav(synth_railgun()).await;
        let beam_hum = load_wav(synth_beam_tick()).await;
        let explosion_small = load_wav(synth_explosion(0.24, 180.0, 0.75)).await;
        let explosion_big = load_wav(synth_explosion(0.55, 110.0, 0.95)).await;
        let hit_spark = load_wav(synth_hit_spark()).await;
        let shield_hit = load_wav(synth_shield_hit()).await;
        let powerup = load_wav(synth_powerup()).await;
        let overdrive = load_wav(synth_overdrive()).await;
        let boss_siren = load_wav(synth_boss_siren()).await;
        let ui_click = load_wav(synth_ui_click()).await;
        let flare_launch = load_wav(synth_flare_launch()).await;
        let flare_intercept = load_wav(synth_flare_intercept()).await;

        let mut bank = Self {
            muted: false,
            music_enabled: true,
            music_volume: music_volume.clamp(0.0, 1.0),
            sfx_volume: sfx_volume.clamp(0.0, 1.0),
            active_track: initial_track,
            playing_track: None,
            current_music_vol: 0.0,
            tracks,
            pulse,
            rail,
            beam_hum,
            explosion_small,
            explosion_big,
            hit_spark,
            shield_hit,
            powerup,
            overdrive,
            boss_siren,
            ui_click,
            flare_launch,
            flare_intercept,
        };
        bank.update_music(0.5);
        bank
    }

    pub fn select_track(&mut self, track: SpaceTrack) {
        if self.active_track != track {
            if let Some(prev) = self.playing_track.take() {
                if let Some(s) = &self.tracks[prev.index()] {
                    stop_sound(s);
                }
            }
            self.active_track = track;
            self.current_music_vol = 0.0;
        }
    }

    pub fn cycle_track(&mut self) -> SpaceTrack {
        let next = self.active_track.next();
        self.select_track(next);
        next
    }

    /// `scene_scale` is a contextual multiplier (e.g. 0.45 on pause, 0.85 in combat, 1.0 in overdrive).
    pub fn update_music(&mut self, scene_scale: f32) {
        let should_play = !self.muted && self.music_enabled && self.music_volume > 0.01;

        if !should_play {
            if let Some(prev) = self.playing_track.take() {
                if let Some(s) = &self.tracks[prev.index()] {
                    stop_sound(s);
                }
                self.current_music_vol = 0.0;
            }
            return;
        }

        // Stop old track if track changed
        if let Some(prev) = self.playing_track {
            if prev != self.active_track {
                if let Some(s) = &self.tracks[prev.index()] {
                    stop_sound(s);
                }
                self.playing_track = None;
            }
        }

        let Some(song) = &self.tracks[self.active_track.index()] else {
            return;
        };

        let vol = (0.48 * self.music_volume * scene_scale).clamp(0.0, 0.85);
        if self.playing_track.is_none() {
            play_sound(
                song,
                PlaySoundParams {
                    looped: true,
                    volume: vol,
                },
            );
            self.playing_track = Some(self.active_track);
            self.current_music_vol = vol;
        } else if (self.current_music_vol - vol).abs() > 0.012 {
            set_sound_volume(song, vol);
            self.current_music_vol = vol;
        }
    }

    fn play(&self, sound: &Option<Sound>, base_volume: f32) {
        if self.muted || self.sfx_volume <= 0.01 {
            return;
        }
        if let Some(s) = sound {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: (base_volume * self.sfx_volume).clamp(0.0, 1.0),
                },
            );
        }
    }

    pub fn play_pulse(&self) {
        self.play(&self.pulse, 0.22);
    }

    pub fn play_rail(&self) {
        self.play(&self.rail, 0.30);
    }

    pub fn play_beam_tick(&self) {
        self.play(&self.beam_hum, 0.14);
    }

    pub fn play_explosion_small(&self) {
        self.play(&self.explosion_small, 0.28);
    }

    pub fn play_explosion_big(&self) {
        self.play(&self.explosion_big, 0.42);
    }

    pub fn play_hit(&self) {
        self.play(&self.hit_spark, 0.14);
    }

    pub fn play_shield_hit(&self) {
        self.play(&self.shield_hit, 0.30);
    }

    pub fn play_powerup(&self) {
        self.play(&self.powerup, 0.32);
    }

    pub fn play_overdrive(&self) {
        self.play(&self.overdrive, 0.36);
    }

    pub fn play_boss_siren(&self) {
        self.play(&self.boss_siren, 0.35);
    }

    pub fn play_ui_click(&self) {
        self.play(&self.ui_click, 0.22);
    }

    pub fn play_flare_launch(&self) {
        self.play(&self.flare_launch, 0.26);
    }

    pub fn play_flare_intercept(&self) {
        self.play(&self.flare_intercept, 0.28);
    }
}

async fn load_wav(bytes: Vec<u8>) -> Option<Sound> {
    load_sound_from_bytes(&bytes).await.ok()
}

/// Encode mono f32 samples (-1.0..1.0) into a standard 16-bit PCM WAV byte buffer.
pub fn encode_wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let file_len = 36 + data_len;
    let mut out = Vec::with_capacity(44 + data_len as usize);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&file_len.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());

    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let pcm = (clamped * i16::MAX as f32) as i16;
        out.extend_from_slice(&pcm.to_le_bytes());
    }
    out
}

fn lcg_noise(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*state >> 9) as f32 / (1u32 << 23) as f32) * 2.0 - 1.0
}

fn synth_laser_pulse() -> Vec<u8> {
    let dur = 0.11;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 1350.0 * (1.0 - t).powf(1.8) + 210.0;
        phase += TAU * freq / SAMPLE_RATE as f32;
        let env = (1.0 - t).powf(1.5) * (t * 28.0).min(1.0);
        let wave = phase.sin() * 0.65 + (phase * 2.0).sin() * 0.25 + (phase * 0.5).sin() * 0.15;
        samples.push(wave * env * 0.75);
    }
    encode_wav(&samples)
}

fn synth_railgun() -> Vec<u8> {
    let dur = 0.24;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    let mut rng = 0x5EED1234u32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 960.0 * (1.0 - t).powf(2.4) + 75.0;
        phase += TAU * freq / SAMPLE_RATE as f32;
        let punch = (phase.sin() * 0.8 + (phase * 3.0).sin() * 0.25) * (1.0 - t).powf(1.3);
        let crack = lcg_noise(&mut rng) * (1.0 - t).powf(4.0) * 0.55;
        samples.push((punch + crack) * 0.8);
    }
    encode_wav(&samples)
}

fn synth_beam_tick() -> Vec<u8> {
    let dur = 0.09;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 260.0 + (t * TAU * 3.0).sin() * 35.0;
        phase += TAU * freq / SAMPLE_RATE as f32;
        let env = (t * std::f32::consts::PI).sin();
        let wave = phase.sin() * 0.5 + (phase * 2.0).sin() * 0.3 + (phase * 3.0).sin() * 0.2;
        samples.push(wave * env * 0.65);
    }
    encode_wav(&samples)
}

fn synth_explosion(dur: f32, base_freq: f32, gain: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut rng = 0xCAFEBABEu32;
    let mut lp = 0.0f32;
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let noise = lcg_noise(&mut rng);
        let cutoff = 0.22 * (1.0 - t * 0.82);
        lp += (noise - lp) * cutoff;
        let freq = base_freq * (1.0 - t * 0.72);
        phase += TAU * freq / SAMPLE_RATE as f32;
        let sub = phase.sin() * (1.0 - t).powf(1.8) * 0.65;
        let env = (1.0 - t).powf(1.4);
        samples.push((lp * 1.7 + sub) * env * gain);
    }
    encode_wav(&samples)
}

fn synth_hit_spark() -> Vec<u8> {
    let dur = 0.055;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 1800.0 - t * 900.0;
        phase += TAU * freq / SAMPLE_RATE as f32;
        samples.push(phase.sin() * (1.0 - t).powf(2.2) * 0.65);
    }
    encode_wav(&samples)
}

fn synth_shield_hit() -> Vec<u8> {
    let dur = 0.19;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut p1 = 0.0f32;
    let mut p2 = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        p1 += TAU * (520.0 - t * 180.0) / SAMPLE_RATE as f32;
        p2 += TAU * (780.0 + t * 120.0) / SAMPLE_RATE as f32;
        let env = (1.0 - t).powf(1.5);
        samples.push((p1.sin() * 0.55 + p2.sin() * 0.45) * env * 0.75);
    }
    encode_wav(&samples)
}

fn synth_powerup() -> Vec<u8> {
    let notes = [523.25f32, 659.25, 783.99, 1046.50];
    let step_dur = 0.065;
    let total = (SAMPLE_RATE as f32 * step_dur * notes.len() as f32) as usize;
    let mut samples = Vec::with_capacity(total);
    let mut phase = 0.0f32;
    for i in 0..total {
        let time = i as f32 / SAMPLE_RATE as f32;
        let idx = ((time / step_dur) as usize).min(notes.len() - 1);
        let local_t = (time - idx as f32 * step_dur) / step_dur;
        phase += TAU * notes[idx] / SAMPLE_RATE as f32;
        let env = (1.0 - local_t * 0.65) * (local_t * 14.0).min(1.0);
        samples.push((phase.sin() * 0.7 + (phase * 2.0).sin() * 0.25) * env * 0.7);
    }
    encode_wav(&samples)
}

fn synth_overdrive() -> Vec<u8> {
    let dur = 0.42;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 220.0 + t.powf(1.6) * 1100.0;
        phase += TAU * freq / SAMPLE_RATE as f32;
        let env = (t * 6.0).min(1.0) * (1.0 - t).powf(0.7);
        let wave = phase.sin() * 0.6 + (phase * 1.5).sin() * 0.35;
        samples.push(wave * env * 0.8);
    }
    encode_wav(&samples)
}

fn synth_boss_siren() -> Vec<u8> {
    let dur = 0.72;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let sweep = ((t * 2.0) % 1.0 - 0.5).abs() * 2.0;
        let freq = 290.0 + sweep * 260.0;
        phase += TAU * freq / SAMPLE_RATE as f32;
        let env = (t * 10.0).min(1.0) * ((1.0 - t) * 8.0).min(1.0);
        let sq = if phase.sin() >= 0.0 { 0.45 } else { -0.45 };
        samples.push((phase.sin() * 0.55 + sq) * env * 0.65);
    }
    encode_wav(&samples)
}

fn synth_ui_click() -> Vec<u8> {
    let dur = 0.038;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        phase += TAU * (1400.0 + t * 400.0) / SAMPLE_RATE as f32;
        samples.push(phase.sin() * (1.0 - t).powf(2.4) * 0.6);
    }
    encode_wav(&samples)
}

fn synth_flare_launch() -> Vec<u8> {
    let dur = 0.16;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    let mut rng = 0xF1A4_E123u32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 420.0 + t * 1180.0;
        phase += TAU * freq / SAMPLE_RATE as f32;
        let pop = phase.sin() * (1.0 - t).powf(1.8) * 0.52;
        let whoosh = lcg_noise(&mut rng) * (t * 8.0).min(1.0) * (1.0 - t).powf(1.4) * 0.36;
        samples.push((pop + whoosh) * 0.85);
    }
    encode_wav(&samples)
}

fn synth_flare_intercept() -> Vec<u8> {
    let dur = 0.18;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut p1 = 0.0f32;
    let mut p2 = 0.0f32;
    let mut rng = 0xB00B_5432u32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        p1 += TAU * (1120.0 - t * 380.0) / SAMPLE_RATE as f32;
        p2 += TAU * (1680.0 - t * 420.0) / SAMPLE_RATE as f32;
        let chime = (p1.sin() * 0.55 + p2.sin() * 0.45) * (1.0 - t).powf(1.6);
        let snap = lcg_noise(&mut rng) * (1.0 - t).powf(4.5) * 0.45;
        samples.push((chime + snap) * 0.78);
    }
    encode_wav(&samples)
}

fn midi_to_hz(midi: f32) -> f32 {
    440.0 * 2.0f32.powf((midi - 69.0) / 12.0)
}

fn saw_wave(phase: f32) -> f32 {
    let frac = (phase / TAU).fract();
    let frac = if frac < 0.0 { frac + 1.0 } else { frac };
    frac * 2.0 - 1.0
}

fn tri_wave(phase: f32) -> f32 {
    let frac = (phase / TAU).fract();
    let frac = if frac < 0.0 { frac + 1.0 } else { frac };
    1.0 - 4.0 * (frac - 0.5).abs()
}

fn pulse_wave(phase: f32, duty: f32) -> f32 {
    let frac = (phase / TAU).fract();
    let frac = if frac < 0.0 { frac + 1.0 } else { frac };
    if frac < duty { 1.0 } else { -1.0 }
}

struct TrackSpec {
    bpm: f32,
    chords: [[f32; 4]; 8],
    arp_pattern: [(usize, f32); 16],
    melody_8ths: [f32; 64],
    bass_drive: f32,
    lead_duty: f32,
    pad_gain: f32,
    arp_gain: f32,
    drum_gain: f32,
    double_kick: bool,
    bell_arp: bool,
}

/// Synthesize any of the 4 custom procedural space tracks as a seamlessly looping WAV buffer.
pub fn synth_space_song(track: SpaceTrack) -> Vec<u8> {
    let spec = match track {
        SpaceTrack::NebulaDrive => TrackSpec {
            bpm: 128.0,
            chords: [
                [45.0, 57.0, 60.0, 64.0], // Am
                [41.0, 53.0, 57.0, 60.0], // F
                [48.0, 60.0, 64.0, 67.0], // C
                [43.0, 55.0, 59.0, 62.0], // G
                [45.0, 57.0, 60.0, 64.0], // Am
                [41.0, 53.0, 57.0, 60.0], // F
                [38.0, 50.0, 53.0, 57.0], // Dm
                [40.0, 52.0, 56.0, 59.0], // E
            ],
            arp_pattern: [
                (1, 0.0), (2, 0.0), (3, 0.0), (1, 12.0),
                (3, 0.0), (2, 0.0), (1, 12.0), (2, 12.0),
                (3, 12.0), (2, 12.0), (1, 12.0), (3, 0.0),
                (2, 0.0), (3, 0.0), (1, 12.0), (3, 0.0),
            ],
            melody_8ths: [
                69.0, 0.0, 72.0, 76.0, 0.0, 74.0, 72.0, 71.0,
                69.0, 0.0, 65.0, 69.0, 72.0, 0.0, 76.0, 0.0,
                79.0, 0.0, 76.0, 72.0, 74.0, 0.0, 72.0, 0.0,
                71.0, 0.0, 74.0, 79.0, 76.0, 74.0, 71.0, 0.0,
                81.0, 0.0, 79.0, 76.0, 72.0, 0.0, 76.0, 79.0,
                81.0, 0.0, 77.0, 76.0, 72.0, 0.0, 74.0, 0.0,
                74.0, 0.0, 77.0, 81.0, 79.0, 77.0, 74.0, 72.0,
                76.0, 0.0, 79.0, 80.0, 76.0, 0.0, 71.0, 0.0,
            ],
            bass_drive: 1.0,
            lead_duty: 0.42,
            pad_gain: 0.13,
            arp_gain: 0.14,
            drum_gain: 1.0,
            double_kick: false,
            bell_arp: false,
        },
        SpaceTrack::HypernovaOverdrive => TrackSpec {
            bpm: 146.0,
            // Aggressive D-minor darksynth progression: Dm | Bb | Gm | A | Dm | C | Bb | A7
            chords: [
                [38.0, 50.0, 53.0, 57.0], // Dm
                [34.0, 46.0, 50.0, 53.0], // Bb
                [43.0, 55.0, 58.0, 62.0], // Gm
                [45.0, 57.0, 61.0, 64.0], // A
                [38.0, 50.0, 53.0, 57.0], // Dm
                [36.0, 48.0, 52.0, 55.0], // C
                [34.0, 46.0, 50.0, 53.0], // Bb
                [45.0, 57.0, 61.0, 67.0], // A7
            ],
            arp_pattern: [
                (1, 0.0), (1, 12.0), (2, 0.0), (3, 0.0),
                (1, 12.0), (3, 12.0), (2, 12.0), (3, 0.0),
                (1, 0.0), (3, 12.0), (2, 0.0), (1, 12.0),
                (3, 0.0), (2, 12.0), (3, 12.0), (1, 12.0),
            ],
            melody_8ths: [
                74.0, 74.0, 77.0, 81.0, 0.0, 79.0, 77.0, 76.0,
                74.0, 0.0, 70.0, 74.0, 77.0, 0.0, 74.0, 0.0,
                79.0, 79.0, 82.0, 81.0, 79.0, 77.0, 74.0, 0.0,
                76.0, 0.0, 79.0, 81.0, 85.0, 0.0, 81.0, 0.0,
                86.0, 0.0, 84.0, 81.0, 77.0, 81.0, 84.0, 86.0,
                84.0, 0.0, 79.0, 81.0, 79.0, 76.0, 72.0, 0.0,
                82.0, 0.0, 81.0, 77.0, 74.0, 77.0, 81.0, 0.0,
                81.0, 85.0, 88.0, 0.0, 85.0, 81.0, 76.0, 0.0,
            ],
            bass_drive: 1.55,
            lead_duty: 0.25,
            pad_gain: 0.09,
            arp_gain: 0.16,
            drum_gain: 1.18,
            double_kick: true,
            bell_arp: false,
        },
        SpaceTrack::AstralDrift => TrackSpec {
            bpm: 102.0,
            // Dreamy E-minor cosmic chillwave: Em9 | Cmaj7 | G | D | Em | C | Am | B7
            chords: [
                [40.0, 52.0, 55.0, 59.0], // Em
                [36.0, 48.0, 52.0, 59.0], // Cmaj7
                [43.0, 55.0, 59.0, 62.0], // G
                [38.0, 50.0, 54.0, 57.0], // D
                [40.0, 52.0, 55.0, 62.0], // Em7
                [36.0, 48.0, 52.0, 55.0], // C
                [45.0, 57.0, 60.0, 64.0], // Am
                [47.0, 59.0, 63.0, 66.0], // B
            ],
            arp_pattern: [
                (1, 12.0), (2, 12.0), (3, 12.0), (2, 12.0),
                (1, 12.0), (3, 0.0), (2, 12.0), (3, 12.0),
                (1, 24.0), (3, 12.0), (2, 12.0), (1, 12.0),
                (2, 12.0), (3, 12.0), (1, 12.0), (2, 0.0),
            ],
            melody_8ths: [
                76.0, 0.0, 0.0, 79.0, 83.0, 0.0, 79.0, 0.0,
                76.0, 0.0, 74.0, 0.0, 72.0, 0.0, 0.0, 0.0,
                79.0, 0.0, 0.0, 83.0, 86.0, 0.0, 83.0, 0.0,
                81.0, 0.0, 78.0, 0.0, 74.0, 0.0, 0.0, 0.0,
                88.0, 0.0, 0.0, 86.0, 83.0, 0.0, 79.0, 0.0,
                76.0, 0.0, 79.0, 0.0, 83.0, 0.0, 0.0, 0.0,
                81.0, 0.0, 79.0, 76.0, 72.0, 0.0, 76.0, 0.0,
                78.0, 0.0, 83.0, 0.0, 78.0, 0.0, 75.0, 0.0,
            ],
            bass_drive: 0.72,
            lead_duty: 0.50,
            pad_gain: 0.24,
            arp_gain: 0.17,
            drum_gain: 0.62,
            double_kick: false,
            bell_arp: true,
        },
        SpaceTrack::CyberVortex => TrackSpec {
            bpm: 138.0,
            // Energetic F#-minor arcade chiptune banger: F#m | D | A | E | F#m | Bm | D | C#7
            chords: [
                [42.0, 54.0, 57.0, 61.0], // F#m
                [38.0, 50.0, 54.0, 57.0], // D
                [45.0, 57.0, 61.0, 64.0], // A
                [40.0, 52.0, 56.0, 59.0], // E
                [42.0, 54.0, 57.0, 61.0], // F#m
                [47.0, 59.0, 62.0, 66.0], // Bm
                [38.0, 50.0, 54.0, 57.0], // D
                [37.0, 49.0, 53.0, 59.0], // C#7
            ],
            arp_pattern: [
                (1, 0.0), (2, 0.0), (3, 0.0), (2, 12.0),
                (1, 12.0), (3, 12.0), (2, 0.0), (3, 0.0),
                (1, 12.0), (2, 12.0), (3, 12.0), (2, 12.0),
                (1, 12.0), (3, 0.0), (2, 0.0), (1, 0.0),
            ],
            melody_8ths: [
                78.0, 0.0, 81.0, 85.0, 81.0, 78.0, 76.0, 78.0,
                81.0, 0.0, 78.0, 74.0, 78.0, 81.0, 86.0, 0.0,
                85.0, 0.0, 81.0, 76.0, 81.0, 85.0, 88.0, 0.0,
                83.0, 80.0, 76.0, 80.0, 83.0, 0.0, 80.0, 0.0,
                90.0, 0.0, 88.0, 85.0, 81.0, 85.0, 88.0, 0.0,
                86.0, 0.0, 83.0, 78.0, 83.0, 86.0, 90.0, 0.0,
                86.0, 85.0, 81.0, 78.0, 81.0, 85.0, 86.0, 0.0,
                85.0, 0.0, 89.0, 92.0, 89.0, 85.0, 80.0, 0.0,
            ],
            bass_drive: 1.25,
            lead_duty: 0.18,
            pad_gain: 0.10,
            arp_gain: 0.19,
            drum_gain: 1.05,
            double_kick: true,
            bell_arp: false,
        },
    };

    let beat_dur = 60.0 / spec.bpm;
    let step_dur = beat_dur * 0.25;
    let total_bars = 8usize;
    let total_steps = total_bars * 16;
    let total_dur = total_steps as f32 * step_dur;
    let total_samples = (total_dur * SAMPLE_RATE as f32).round() as usize;

    let mut samples = Vec::with_capacity(total_samples);
    let mut bass_p1 = 0.0f32;
    let mut bass_p2 = 0.0f32;
    let mut arp_p = 0.0f32;
    let mut arp_p2 = 0.0f32;
    let mut lead_p1 = 0.0f32;
    let mut lead_p2 = 0.0f32;
    let mut pad_p = [0.0f32; 3];
    let mut bass_lp = 0.0f32;
    let mut lead_lp = 0.0f32;
    let mut rng = 0x7711_55AAu32 ^ (track.index() as u32).wrapping_mul(0x9E37_79B9);

    let inv_sr = 1.0 / SAMPLE_RATE as f32;

    for i in 0..total_samples {
        let t = i as f32 * inv_sr;
        let step_f = t / step_dur;
        let step_idx = (step_f as usize) % total_steps;
        let step_t = step_f.fract();
        let bar_idx = (step_idx / 16) % total_bars;
        let step_in_bar = step_idx % 16;
        let beat_t = (t / beat_dur).fract();

        let chord = spec.chords[bar_idx];
        let sidechain = 0.36 + 0.64 * (beat_t * 3.0).min(1.0);

        // 1. Driving synthwave / darksynth bassline
        let bass_oct = if step_in_bar % 4 == 2 { 12.0 } else { 0.0 };
        let bass_hz = midi_to_hz(chord[0] + bass_oct);
        bass_p1 += TAU * bass_hz * inv_sr;
        bass_p2 += TAU * (bass_hz * 1.005) * inv_sr;
        let bass_raw = saw_wave(bass_p1) * 0.48 + saw_wave(bass_p2) * 0.34 + bass_p1.sin() * 0.45;
        let bass_env = (1.0 - step_t * 0.72).max(0.15) * sidechain;
        let bass_cut = (0.14 + 0.18 * (1.0 - step_t)) * spec.bass_drive.min(1.4);
        bass_lp += (bass_raw - bass_lp) * bass_cut.clamp(0.05, 0.65);
        let bass_out = (bass_lp * spec.bass_drive).tanh() * bass_env * 0.33;

        // 2. Cosmic arpeggio
        let (arp_tone, arp_oct) = spec.arp_pattern[step_in_bar];
        let arp_hz = midi_to_hz(chord[arp_tone] + arp_oct);
        arp_p += TAU * arp_hz * inv_sr;
        arp_p2 += TAU * (arp_hz * 2.002) * inv_sr;
        let arp_env = (1.0 - step_t).powf(if spec.bell_arp { 1.25 } else { 1.65 }) * (step_t * 24.0).min(1.0);
        let arp_wave = if spec.bell_arp {
            arp_p.sin() * 0.68 + arp_p2.sin() * 0.32
        } else {
            pulse_wave(arp_p, 0.28) * 0.48 + tri_wave(arp_p) * 0.52
        };
        let arp_out = arp_wave * arp_env * spec.arp_gain * sidechain;

        // 3. Ambient nebula pad
        let mut pad_sum = 0.0f32;
        for v in 0..3 {
            let hz = midi_to_hz(chord[v + 1]) * (1.0 + (v as f32 - 1.0) * 0.0035);
            pad_p[v] += TAU * hz * inv_sr;
            pad_sum += pad_p[v].sin() * 0.68 + tri_wave(pad_p[v]) * 0.32;
        }
        let pad_out = (pad_sum / 3.0) * spec.pad_gain * sidechain;

        // 4. Sci-fi lead melody
        let eighth_f = t / (step_dur * 2.0);
        let eighth_idx = (eighth_f as usize) % spec.melody_8ths.len();
        let eighth_t = eighth_f.fract();
        let note = spec.melody_8ths[eighth_idx];
        let lead_out = if note > 0.0 {
            let vibrato = 1.0 + (t * TAU * 5.6).sin() * 0.0055 * (eighth_t * 2.0).min(1.0);
            let lead_hz = midi_to_hz(note) * vibrato;
            lead_p1 += TAU * lead_hz * inv_sr;
            lead_p2 += TAU * (lead_hz * 0.996) * inv_sr;
            let raw = pulse_wave(lead_p1, spec.lead_duty) * 0.52 + saw_wave(lead_p2) * 0.48;
            lead_lp += (raw - lead_lp) * if spec.bell_arp { 0.16 } else { 0.28 };
            let env = (eighth_t * 16.0).min(1.0) * (1.0 - eighth_t * 0.52);
            lead_lp * env * 0.21
        } else {
            lead_lp *= 0.96;
            lead_lp * 0.07
        };

        // 5. Retro synth drums
        let mut drum_out = 0.0f32;
        let kick_hit = step_in_bar == 0
            || step_in_bar == 8
            || (spec.double_kick && (step_in_bar == 6 || step_in_bar == 14))
            || (!spec.double_kick && bar_idx % 2 == 1 && step_in_bar == 14);
        if kick_hit {
            let kt = step_t * step_dur;
            let k_freq = 148.0 * (-kt * 28.0).exp() + 44.0;
            let k_env = (-kt * 16.0).exp();
            drum_out += (TAU * k_freq * kt).sin() * k_env * 0.40;
        }
        if step_in_bar == 4 || step_in_bar == 12 {
            let st = step_t * step_dur;
            let n = lcg_noise(&mut rng);
            let s_env = (1.0 - step_t).powf(1.7);
            let body = (TAU * 190.0 * st).sin() * (-st * 22.0).exp() * 0.5;
            drum_out += (n * 0.55 + body) * s_env * 0.24;
        }
        if step_in_bar % 2 == 1 {
            let n = lcg_noise(&mut rng);
            let h_env = (1.0 - step_t).powf(5.5);
            drum_out += n * h_env * 0.085;
        }
        drum_out *= spec.drum_gain;

        let mut mix = bass_out + arp_out + pad_out + lead_out + drum_out;
        let edge_fade = ((i as f32) / 90.0)
            .min(((total_samples - 1 - i) as f32) / 90.0)
            .clamp(0.0, 1.0);
        mix = (mix * 1.12).tanh() * edge_fade;
        samples.push(mix);
    }

    encode_wav(&samples)
}
