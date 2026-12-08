use std::f32::consts::TAU;

use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};

const SAMPLE_RATE: u32 = 22_050;

pub struct SoundBank {
    pub muted: bool,
    pub music_enabled: bool,
    music_playing: bool,
    current_music_vol: f32,
    space_song: Option<Sound>,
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
}

impl SoundBank {
    pub async fn init() -> Self {
        let space_song = load_wav(synth_space_song()).await;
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

        let mut bank = Self {
            muted: false,
            music_enabled: true,
            music_playing: false,
            current_music_vol: 0.0,
            space_song,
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
        };
        bank.update_music(0.28);
        bank
    }

    pub fn update_music(&mut self, target_volume: f32) {
        let should_play = !self.muted && self.music_enabled;
        let Some(song) = &self.space_song else {
            return;
        };

        if !should_play {
            if self.music_playing {
                stop_sound(song);
                self.music_playing = false;
                self.current_music_vol = 0.0;
            }
            return;
        }

        let vol = target_volume.clamp(0.0, 0.8);
        if !self.music_playing {
            play_sound(
                song,
                PlaySoundParams {
                    looped: true,
                    volume: vol,
                },
            );
            self.music_playing = true;
            self.current_music_vol = vol;
        } else if (self.current_music_vol - vol).abs() > 0.015 {
            set_sound_volume(song, vol);
            self.current_music_vol = vol;
        }
    }

    fn play(&self, sound: &Option<Sound>, volume: f32) {
        if self.muted {
            return;
        }
        if let Some(s) = sound {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: volume.clamp(0.0, 1.0),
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
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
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

/// Synthesize a seamless 8-bar (128 BPM, 15-second) retro-futuristic synthwave
/// space soundtrack in pure Rust: driving 16th-note bass, cosmic shimmer arpeggio,
/// warm nebula pad, heroic sci-fi lead melody, and punchy synth drums.
pub fn synth_space_song() -> Vec<u8> {
    let bpm = 128.0f32;
    let beat_dur = 60.0 / bpm; // 0.46875s
    let step_dur = beat_dur * 0.25; // 16th note
    let total_bars = 8usize;
    let total_steps = total_bars * 16; // 128 steps
    let total_dur = total_steps as f32 * step_dur;
    let total_samples = (total_dur * SAMPLE_RATE as f32).round() as usize;

    // 8-bar cosmic progression: Am | F | C | G | Am | F | Dm | E
    let bar_chords: [[f32; 4]; 8] = [
        [45.0, 57.0, 60.0, 64.0], // Am  (A2, A3, C4, E4)
        [41.0, 53.0, 57.0, 60.0], // F   (F2, F3, A3, C4)
        [48.0, 60.0, 64.0, 67.0], // C   (C3, C4, E4, G4)
        [43.0, 55.0, 59.0, 62.0], // G   (G2, G3, B3, D4)
        [45.0, 57.0, 60.0, 64.0], // Am
        [41.0, 53.0, 57.0, 60.0], // F
        [38.0, 50.0, 53.0, 57.0], // Dm  (D2, D3, F3, A3)
        [40.0, 52.0, 56.0, 59.0], // E   (E2, E3, G#3, B3)
    ];

    // Arpeggio pattern across chord tones (0..3) + octave shifts
    let arp_pattern: [(usize, f32); 16] = [
        (1, 0.0), (2, 0.0), (3, 0.0), (1, 12.0),
        (3, 0.0), (2, 0.0), (1, 12.0), (2, 12.0),
        (3, 12.0), (2, 12.0), (1, 12.0), (3, 0.0),
        (2, 0.0), (3, 0.0), (1, 12.0), (3, 0.0),
    ];

    // Heroic space synth lead melody: 8 bars x 8 eighth-note slots (0.0 = rest)
    let melody_8ths: [f32; 64] = [
        // Bar 1 (Am)
        69.0, 0.0, 72.0, 76.0, 0.0, 74.0, 72.0, 71.0,
        // Bar 2 (F)
        69.0, 0.0, 65.0, 69.0, 72.0, 0.0, 76.0, 0.0,
        // Bar 3 (C)
        79.0, 0.0, 76.0, 72.0, 74.0, 0.0, 72.0, 0.0,
        // Bar 4 (G)
        71.0, 0.0, 74.0, 79.0, 76.0, 74.0, 71.0, 0.0,
        // Bar 5 (Am)
        81.0, 0.0, 79.0, 76.0, 72.0, 0.0, 76.0, 79.0,
        // Bar 6 (F)
        81.0, 0.0, 77.0, 76.0, 72.0, 0.0, 74.0, 0.0,
        // Bar 7 (Dm)
        74.0, 0.0, 77.0, 81.0, 79.0, 77.0, 74.0, 72.0,
        // Bar 8 (E)
        76.0, 0.0, 79.0, 80.0, 76.0, 0.0, 71.0, 0.0,
    ];

    let mut samples = Vec::with_capacity(total_samples);
    let mut bass_p1 = 0.0f32;
    let mut bass_p2 = 0.0f32;
    let mut arp_p = 0.0f32;
    let mut lead_p1 = 0.0f32;
    let mut lead_p2 = 0.0f32;
    let mut pad_p = [0.0f32; 3];
    let mut bass_lp = 0.0f32;
    let mut lead_lp = 0.0f32;
    let mut rng = 0x7711_55AAu32;

    let inv_sr = 1.0 / SAMPLE_RATE as f32;

    for i in 0..total_samples {
        let t = i as f32 * inv_sr;
        let step_f = t / step_dur;
        let step_idx = (step_f as usize) % total_steps;
        let step_t = step_f.fract(); // 0..1 within current 16th note
        let bar_idx = (step_idx / 16) % total_bars;
        let step_in_bar = step_idx % 16;
        let beat_t = (t / beat_dur).fract(); // 0..1 within quarter-note beat

        let chord = bar_chords[bar_idx];

        // Pumping sidechain envelope on every quarter-note kick
        let sidechain = 0.35 + 0.65 * (beat_t * 3.0).min(1.0);

        // 1. Driving 16th-note synthwave bassline (root + occasional octave pop)
        let bass_oct = if step_in_bar % 4 == 2 { 12.0 } else { 0.0 };
        let bass_hz = midi_to_hz(chord[0] + bass_oct);
        bass_p1 += TAU * bass_hz * inv_sr;
        bass_p2 += TAU * (bass_hz * 1.004) * inv_sr;
        let bass_raw = saw_wave(bass_p1) * 0.45 + saw_wave(bass_p2) * 0.35 + bass_p1.sin() * 0.45;
        let bass_env = (1.0 - step_t * 0.72).max(0.15) * sidechain;
        let bass_cut = 0.16 + 0.18 * (1.0 - step_t);
        bass_lp += (bass_raw - bass_lp) * bass_cut;
        let bass_out = bass_lp * bass_env * 0.34;

        // 2. Sparkling cosmic space arpeggio
        let (arp_tone, arp_oct) = arp_pattern[step_in_bar];
        let arp_hz = midi_to_hz(chord[arp_tone] + arp_oct);
        arp_p += TAU * arp_hz * inv_sr;
        let arp_env = (1.0 - step_t).powf(1.6) * (step_t * 24.0).min(1.0);
        let arp_wave = pulse_wave(arp_p, 0.28) * 0.45 + tri_wave(arp_p) * 0.55;
        let arp_out = arp_wave * arp_env * 0.14 * sidechain;

        // 3. Lush ambient nebula pad (3 chord voices softly detuned)
        let mut pad_sum = 0.0f32;
        for v in 0..3 {
            let hz = midi_to_hz(chord[v + 1]) * (1.0 + (v as f32 - 1.0) * 0.003);
            pad_p[v] += TAU * hz * inv_sr;
            pad_sum += pad_p[v].sin() * 0.65 + tri_wave(pad_p[v]) * 0.35;
        }
        let pad_out = (pad_sum / 3.0) * 0.13 * sidechain;

        // 4. Heroic sci-fi synth lead melody (8th-note grid)
        let eighth_f = t / (step_dur * 2.0);
        let eighth_idx = (eighth_f as usize) % melody_8ths.len();
        let eighth_t = eighth_f.fract();
        let note = melody_8ths[eighth_idx];
        let lead_out = if note > 0.0 {
            let vibrato = 1.0 + (t * TAU * 5.8).sin() * 0.0055 * (eighth_t * 2.0).min(1.0);
            let lead_hz = midi_to_hz(note) * vibrato;
            lead_p1 += TAU * lead_hz * inv_sr;
            lead_p2 += TAU * (lead_hz * 0.996) * inv_sr;
            let raw = pulse_wave(lead_p1, 0.42) * 0.48 + saw_wave(lead_p2) * 0.52;
            lead_lp += (raw - lead_lp) * 0.24;
            let env = (eighth_t * 16.0).min(1.0) * (1.0 - eighth_t * 0.55);
            lead_lp * env * 0.21
        } else {
            lead_lp *= 0.96;
            lead_lp * 0.08
        };

        // 5. Punchy retro synth drums (Kick on 0, 8; Snare on 4, 12; Hi-Hat on odd 16ths)
        let mut drum_out = 0.0f32;
        // Kick on beats 1 & 3 (steps 0, 8) + syncopated kick on step 14 of even bars
        if step_in_bar == 0 || step_in_bar == 8 || (bar_idx % 2 == 1 && step_in_bar == 14) {
            let kt = step_t * step_dur;
            let k_freq = 145.0 * (-kt * 28.0).exp() + 44.0;
            let k_env = (-kt * 16.0).exp();
            drum_out += (TAU * k_freq * kt).sin() * k_env * 0.42;
        }
        // Gated retro snare on beats 2 & 4 (steps 4, 12)
        if step_in_bar == 4 || step_in_bar == 12 {
            let st = step_t * step_dur;
            let n = lcg_noise(&mut rng);
            let s_env = (1.0 - step_t).powf(1.7);
            let body = (TAU * 190.0 * st).sin() * (-st * 22.0).exp() * 0.5;
            drum_out += (n * 0.55 + body) * s_env * 0.24;
        }
        // Crisp 16th hi-hat
        if step_in_bar % 2 == 1 {
            let n = lcg_noise(&mut rng);
            let h_env = (1.0 - step_t).powf(5.5);
            drum_out += n * h_env * 0.085;
        }

        // Soft clip & subtle loop-boundary anti-click fade (first/last 4ms)
        let mut mix = bass_out + arp_out + pad_out + lead_out + drum_out;
        let edge_fade = ((i as f32) / 90.0)
            .min(((total_samples - 1 - i) as f32) / 90.0)
            .clamp(0.0, 1.0);
        mix = (mix * 1.12).tanh() * edge_fade;
        samples.push(mix);
    }

    encode_wav(&samples)
}
