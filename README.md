# HYPERION // VANGUARD

A neon sci-fi arcade space shooter built in Rust (`macroquad`) featuring a **Custom Laser Forge**, live firing range, procedural retro-futuristic audio synthesis, tactical HUD, and multi-phase Dreadnought bosses.

## Features

- **Custom Laser Forge (`LASER FORGE`)** — Engineer your own Slot 5 laser weapon and test it live inside an interactive firing chamber before launching:
  - **5 Emitter Architectures**: `Pulse Lance`, `Hyper Beam` (continuous piercing raycast laser), `Prism Split` (chromatic fan), `Ricochet Rail` (wall-bouncing piercing railgun), and `Helix Wave` (braided twin sinusoidal energy ribbons).
  - **Full Wavelength Spectrum**: Continuous 360° hue slider + quick neon presets (`Cyan`, `Magenta`, `Solar`, `Ion Green`, `Crimson`, `Ultraviolet`).
  - **Optics & Barrel Array**: Tune beam caliber, fire cadence, and `1x` / `2x` / `3x` / `5x` barrel configurations with live DPS, Thermal Load, and Area Coverage meters.
  - **5 Tactical Mods**: `Standard`, `Cryo Stasis` (slow), `Tesla Arc` (chain lightning), `Siphon Core` (shield steal on kill), and `Nova Burst` (explosive death shockwave).
  - **Persistent Save**: High scores, best wave, kill count, and your custom laser blueprint are saved automatically to `hyperion_save.json`.
- **Custom Sci-Fi UI & Tactical HUD**:
  - Chamfered neon command deck, interactive sliders & chip selectors, segmented Hull/Shield/Overdrive telemetry, weapon hotbar with thermal gauge, live sweeping tactical radar minimap, and Dreadnought boss warning banners.
- **6 Enemy Archetypes, Elites & Escalating Bosses**:
  - Swarmer Interceptors, Viper Laser Snipers (with lock-on telegraph beams), Aegis Shield Cruisers, Prism Nova Mines, Orbital Gunships, Elite Overcharged variants (Wave 5+), multi-ship squad drops, and escalating **Hyperion Dreadnought MK-I / MK-II / MK-III** bosses every 4th wave.
- **Wave-Clear Roguelite Ship Buffs**:
  - Clearing each wave presents 3 stackable ship upgrade cards (`1`–`3` or click), with **BOSS MK-II Super Buffs** after Dreadnought victories.
- **Automated Point-Defense Flare (`Q`)**:
  - Homing interceptor flares that automatically shoot down incoming bombs on a cooldown — firing only while you actively shoot.
- **4 Procedural Space Soundtracks & Settings Jukebox (`src/audio.rs`)**:
  - Pure-Rust 16-bit PCM WAV synthesizer generating 4 looping space tracks (`Nebula Drive`, `Hypernova Overdrive`, `Astral Drift`, `Cyber Vortex`) plus all combat SFX in memory, with live track switching (`B` or Settings menu) and independent music/SFX volume sliders.

## Controls

| Input | Action |
|---|---|
| `W A S D` / Arrow Keys | Move starfighter |
| Mouse Cursor | 360° Precision aim |
| `Left Click` / `Space` | Fire active laser |
| `Shift` | Phase Dash (invulnerable blink + afterimages) |
| `Q` | Toggle Automated Point-Defense Flare (intercepts incoming bombs only while firing, with cooldown) |
| `E` / `Right Click` | Activate Hyper Overdrive (slow-mo + zero heat + boosted DPS) |
| `1`–`5` / Mouse Wheel | Switch weapon (`5` = your Custom Forge laser) |
| `M` / `N` / `B` | Mute all audio / Toggle space soundtrack / Cycle next space track |
| `Esc` / `P` | Pause |

## Running

```bash
cargo run --release
```

Run tests:

```bash
cargo test
```
