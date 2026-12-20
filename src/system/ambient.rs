use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Duration;

use windows::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
    waveOutWrite, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_MAPPER, WHDR_DONE,
};

pub const AMBIENT_CHANNELS: usize = 8;

pub const AMBIENT_NAMES_ID: [&str; AMBIENT_CHANNELS] = [
    "Hujan", "Brown", "Pink", "Ombak", "Api", "Angin", "Jangkrik", "Vinyl",
];
pub const AMBIENT_NAMES_EN: [&str; AMBIENT_CHANNELS] = [
    "Rain", "Brown", "Pink", "Ocean", "Fire", "Wind", "Crickets", "Vinyl",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AmbientSound {
    Off = 0,
    Rain = 1,
    BrownNoise = 2,
    Ocean = 3,
}

impl AmbientSound {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Rain,
            2 => Self::BrownNoise,
            3 => Self::Ocean,
            _ => Self::Off,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Rain,
            Self::Rain => Self::BrownNoise,
            Self::BrownNoise => Self::Ocean,
            Self::Ocean => Self::Off,
        }
    }
}

struct MixerShared {
    levels: [AtomicU16; AMBIENT_CHANNELS], // 0..=1000
    master: AtomicU16,                     // 0..=1000
    mode: AtomicU8,
}

impl MixerShared {
    fn new() -> Self {
        Self {
            levels: std::array::from_fn(|_| AtomicU16::new(0)),
            master: AtomicU16::new(700),
            mode: AtomicU8::new(AmbientSound::Off as u8),
        }
    }

    fn any_active(&self) -> bool {
        if self.master.load(Ordering::Relaxed) == 0 {
            return false;
        }
        self.levels.iter().any(|l| l.load(Ordering::Relaxed) > 5)
    }

    fn snapshot(&self) -> ([f32; AMBIENT_CHANNELS], f32) {
        let levels = std::array::from_fn(|i| self.levels[i].load(Ordering::Relaxed) as f32 / 1000.0);
        let master = self.master.load(Ordering::Relaxed) as f32 / 1000.0;
        (levels, master)
    }
}

/// `#17` 8-channel offline procedural ambient focus mixer (`waveOut`, zero assets).
/// Channels: `[Rain, Brown, Pink, Ocean, Fireplace, Wind, Crickets, VinylCrackle]`.
/// Thread spawns only when at least one channel is non-zero and exits cleanly when all reach 0.
pub struct AmbientPlayer {
    shared: Arc<MixerShared>,
    session_alive: Option<Arc<AtomicBool>>,
}

impl AmbientPlayer {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(MixerShared::new()),
            session_alive: None,
        }
    }

    pub fn current(&self) -> AmbientSound {
        AmbientSound::from_u8(self.shared.mode.load(Ordering::Relaxed))
    }

    #[cfg(debug_assertions)]
    pub fn set_preview_mode(&mut self, next: AmbientSound) {
        self.shared.mode.store(next as u8, Ordering::Relaxed);
    }

    pub fn set_mode(&mut self, next: AmbientSound) {
        let mut lv = [0.0f32; AMBIENT_CHANNELS];
        match next {
            AmbientSound::Off => {}
            AmbientSound::Rain => lv[0] = 0.85,
            AmbientSound::BrownNoise => lv[1] = 0.85,
            AmbientSound::Ocean => lv[3] = 0.85,
        }
        self.shared.mode.store(next as u8, Ordering::Relaxed);
        let master = self.shared.master.load(Ordering::Relaxed) as f32 / 1000.0;
        self.set_mixer_levels(lv, master.max(0.1));
    }

    pub fn set_mixer_levels(&mut self, levels: [f32; AMBIENT_CHANNELS], master: f32) {
        for i in 0..AMBIENT_CHANNELS {
            let v = (levels[i].clamp(0.0, 1.0) * 1000.0).round() as u16;
            self.shared.levels[i].store(v, Ordering::Relaxed);
        }
        let m = (master.clamp(0.0, 1.0) * 1000.0).round() as u16;
        self.shared.master.store(m, Ordering::Relaxed);

        if self.shared.any_active() {
            if self.session_alive.is_none() {
                let alive = Arc::new(AtomicBool::new(true));
                self.session_alive = Some(alive.clone());
                let sh = self.shared.clone();
                std::thread::spawn(move || synth_loop(sh, alive));
            }
        } else if let Some(prev) = self.session_alive.take() {
            prev.store(false, Ordering::Release);
            self.shared.mode.store(AmbientSound::Off as u8, Ordering::Relaxed);
        }
    }
}

impl Drop for AmbientPlayer {
    fn drop(&mut self) {
        for l in &self.shared.levels {
            l.store(0, Ordering::Relaxed);
        }
        if let Some(prev) = self.session_alive.take() {
            prev.store(false, Ordering::Release);
        }
    }
}

struct SynthState {
    rng: u32,
    brown: f32,
    lp_brown: f32,
    lp_rain: f32,
    lp_ocean1: f32,
    lp_ocean2: f32,
    lp_fire: f32,
    lp_wind: f32,
    b0: f32,
    b1: f32,
    b2: f32,
    ocean_phase: f32,
    wind_phase: f32,
    drop_env: f32,
    drop_phase: f32,
    drop_freq: f32,
    crackle_env: f32,
    vinyl_env: f32,
    cricket_phase: f32,
    cricket_lfo: f32,
}

impl SynthState {
    fn new() -> Self {
        Self {
            rng: 0x1357_9BDF,
            brown: 0.0,
            lp_brown: 0.0,
            lp_rain: 0.0,
            lp_ocean1: 0.0,
            lp_ocean2: 0.0,
            lp_fire: 0.0,
            lp_wind: 0.0,
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            ocean_phase: 0.0,
            wind_phase: 0.0,
            drop_env: 0.0,
            drop_phase: 0.0,
            drop_freq: 900.0,
            crackle_env: 0.0,
            vinyl_env: 0.0,
            cricket_phase: 0.0,
            cricket_lfo: 0.0,
        }
    }

    #[inline]
    fn white(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }

    fn fill_buffer(&mut self, levels: [f32; AMBIENT_CHANNELS], master: f32, out: &mut [i16], sr: f32) {
        let tau = std::f32::consts::TAU;
        for sample in out.iter_mut() {
            let w = self.white();
            // Shared pink filter (used by Rain, Pink, Wind)
            self.b0 = 0.997 * self.b0 + w * 0.029;
            self.b1 = 0.985 * self.b1 + w * 0.032;
            self.b2 = 0.950 * self.b2 + w * 0.048;
            let pink = self.b0 + self.b1 + self.b2 + w * 0.022;

            // Shared brown base (used by Brown, Ocean, Fire)
            self.brown = (self.brown + w * 0.042).clamp(-1.0, 1.0) * 0.996;

            let mut mix = 0.0f32;

            // 0: Rain (pink + soft droplet pings)
            if levels[0] > 0.005 {
                self.lp_rain += (pink - self.lp_rain) * 0.24;
                if self.drop_env < 0.001 && (self.rng & 0x3FFF) == 0 {
                    self.drop_env = 0.16;
                    self.drop_freq = 650.0 + ((self.rng >> 14) & 0x3FF) as f32;
                    self.drop_phase = 0.0;
                }
                let mut drop_sig = 0.0;
                if self.drop_env > 0.001 {
                    self.drop_phase += tau * self.drop_freq / sr;
                    drop_sig = self.drop_phase.sin() * self.drop_env;
                    self.drop_env *= 0.993;
                }
                mix += (self.lp_rain * 0.55 + drop_sig * 0.25).clamp(-0.9, 0.9) * 0.42 * levels[0];
            }

            // 1: Brown Noise
            if levels[1] > 0.005 {
                self.lp_brown += (self.brown - self.lp_brown) * 0.14;
                mix += self.lp_brown * 0.36 * levels[1];
            }

            // 2: Pure Pink Noise
            if levels[2] > 0.005 {
                mix += (pink * 0.24).clamp(-0.8, 0.8) * levels[2];
            }

            // 3: Ocean Surf
            if levels[3] > 0.005 {
                self.ocean_phase = (self.ocean_phase + tau * 0.11 / sr) % tau;
                let swell = 0.28 + 0.72 * (0.5 + 0.5 * self.ocean_phase.sin()).powf(1.8);
                let cutoff = 0.05 + swell * 0.22;
                self.lp_ocean1 += (self.brown - self.lp_ocean1) * cutoff;
                self.lp_ocean2 += (self.lp_ocean1 - self.lp_ocean2) * (cutoff * 0.8);
                mix += (self.lp_ocean2 * swell * 0.52).clamp(-0.9, 0.9) * levels[3];
            }

            // 4: Fireplace (warm roar + organic crackle pops)
            if levels[4] > 0.005 {
                self.lp_fire += (self.brown - self.lp_fire) * 0.09;
                if (self.rng & 0x1FFF) == 0 {
                    self.crackle_env = 0.45 + ((self.rng >> 13) & 0xFF) as f32 / 512.0;
                }
                let pop = w * self.crackle_env;
                self.crackle_env *= 0.92;
                mix += (self.lp_fire * 0.35 + pop * 0.26).clamp(-0.9, 0.9) * levels[4];
            }

            // 5: Wind (sweeping soft breeze)
            if levels[5] > 0.005 {
                self.wind_phase = (self.wind_phase + tau * 0.17 / sr) % tau;
                let gust = 0.30 + 0.70 * (0.5 + 0.5 * self.wind_phase.sin()).powf(1.4);
                let cut = 0.04 + gust * 0.16;
                self.lp_wind += (pink - self.lp_wind) * cut;
                mix += (self.lp_wind * (0.35 + gust * 0.45) * 0.34).clamp(-0.9, 0.9) * levels[5];
            }

            // 6: Night Crickets (soft rhythmic 4.1 kHz chirps)
            if levels[6] > 0.005 {
                self.cricket_lfo = (self.cricket_lfo + tau * 0.95 / sr) % tau;
                let gate = (self.cricket_lfo.sin() - 0.35).max(0.0);
                let pulse = ((self.cricket_lfo * 18.0).sin() * 0.5 + 0.5).powf(2.0);
                self.cricket_phase = (self.cricket_phase + tau * 4120.0 / sr) % tau;
                mix += self.cricket_phase.sin() * gate * pulse * 0.055 * levels[6];
            }

            // 7: Vinyl Crackle (whisper warmth + sparse needle dust ticks)
            if levels[7] > 0.005 {
                if (self.rng & 0x3FFF) == 0 {
                    self.vinyl_env = 0.28 + ((self.rng >> 14) & 0x7F) as f32 / 256.0;
                }
                let tick = w * self.vinyl_env;
                self.vinyl_env *= 0.80;
                mix += (pink * 0.028 + tick * 0.24).clamp(-0.8, 0.8) * levels[7];
            }

            let val = (mix * master).tanh();
            *sample = (val * 32767.0).clamp(-32767.0, 32767.0) as i16;
        }
    }
}

fn synth_loop(shared: Arc<MixerShared>, alive: Arc<AtomicBool>) {
    const SR: u32 = 22_050;
    const CHUNK: usize = 2048;

    unsafe {
        let wf = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: 1,
            nSamplesPerSec: SR,
            nAvgBytesPerSec: SR * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut hwo = HWAVEOUT::default();
        if waveOutOpen(Some(&mut hwo), WAVE_MAPPER, &wf, 0, 0, Default::default()) != 0 {
            return;
        }

        let mut bufs = [vec![0i16; CHUNK], vec![0i16; CHUNK]];
        let mut hdrs = [WAVEHDR::default(), WAVEHDR::default()];
        let mut synth = SynthState::new();

        for i in 0..2 {
            let (lv, m) = shared.snapshot();
            synth.fill_buffer(lv, m, &mut bufs[i], SR as f32);
            hdrs[i].lpData = windows::core::PSTR(bufs[i].as_mut_ptr() as *mut u8);
            hdrs[i].dwBufferLength = (CHUNK * 2) as u32;
            let _ = waveOutPrepareHeader(hwo, &mut hdrs[i], std::mem::size_of::<WAVEHDR>() as u32);
            let _ = waveOutWrite(hwo, &mut hdrs[i], std::mem::size_of::<WAVEHDR>() as u32);
        }

        while alive.load(Ordering::Acquire) && shared.any_active() {
            let (lv, m) = shared.snapshot();
            for i in 0..2 {
                if (hdrs[i].dwFlags & WHDR_DONE) != 0 {
                    synth.fill_buffer(lv, m, &mut bufs[i], SR as f32);
                    let _ = waveOutWrite(hwo, &mut hdrs[i], std::mem::size_of::<WAVEHDR>() as u32);
                }
            }
            std::thread::sleep(Duration::from_millis(25));
        }

        let _ = waveOutReset(hwo);
        for hdr in &mut hdrs {
            let _ = waveOutUnprepareHeader(hwo, hdr, std::mem::size_of::<WAVEHDR>() as u32);
        }
        let _ = waveOutClose(hwo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_produces_audio_without_clipping() {
        let mut synth = SynthState::new();
        let mut out = vec![0i16; 1024];
        let levels = [0.6, 0.3, 0.2, 0.4, 0.3, 0.2, 0.2, 0.2];
        synth.fill_buffer(levels, 0.8, &mut out, 22_050.0);
        assert!(out.iter().any(|&s| s.abs() > 10));
        assert!(out.iter().all(|&s| s > i16::MIN));
    }
}
