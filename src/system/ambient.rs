use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Duration;

use windows::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
    waveOutWrite, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_MAPPER, WHDR_DONE,
};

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

/// Offline procedural ambient focus audio synthesizer (Rain / Brown Noise / Ocean).
/// Zero MP3 assets, zero external crates — thread spawns only when enabled and exits immediately on Off.
pub struct AmbientPlayer {
    mode: Arc<AtomicU8>,
    session_alive: Option<Arc<AtomicBool>>,
}

impl AmbientPlayer {
    pub fn new() -> Self {
        Self {
            mode: Arc::new(AtomicU8::new(AmbientSound::Off as u8)),
            session_alive: None,
        }
    }

    pub fn current(&self) -> AmbientSound {
        AmbientSound::from_u8(self.mode.load(Ordering::Relaxed))
    }

    #[cfg(debug_assertions)]
    pub fn set_preview_mode(&mut self, next: AmbientSound) {
        self.mode.store(next as u8, Ordering::Relaxed);
    }

    pub fn set_mode(&mut self, next: AmbientSound) {
        self.mode.store(next as u8, Ordering::Relaxed);
        if next != AmbientSound::Off {
            if self.session_alive.is_none() {
                let alive = Arc::new(AtomicBool::new(true));
                self.session_alive = Some(alive.clone());
                let m = self.mode.clone();
                std::thread::spawn(move || synth_loop(m, alive));
            }
        } else if let Some(prev) = self.session_alive.take() {
            // Guarantees the previous audio thread ALWAYS exits even on rapid Off -> On clicks!
            prev.store(false, Ordering::Release);
        }
    }
}

impl Drop for AmbientPlayer {
    fn drop(&mut self) {
        self.mode.store(AmbientSound::Off as u8, Ordering::Relaxed);
        if let Some(prev) = self.session_alive.take() {
            prev.store(false, Ordering::Release);
        }
    }
}

struct SynthState {
    rng: u32,
    brown: f32,
    lp1: f32,
    lp2: f32,
    b0: f32,
    b1: f32,
    b2: f32,
    phase: f32,
    drop_env: f32,
    drop_phase: f32,
    drop_freq: f32,
}

impl SynthState {
    fn new() -> Self {
        Self {
            rng: 0x1357_9BDF,
            brown: 0.0,
            lp1: 0.0,
            lp2: 0.0,
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            phase: 0.0,
            drop_env: 0.0,
            drop_phase: 0.0,
            drop_freq: 900.0,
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

    fn fill_buffer(&mut self, mode: AmbientSound, out: &mut [i16], sr: f32) {
        for sample in out.iter_mut() {
            let w = self.white();
            let val = match mode {
                AmbientSound::Off => 0.0,
                AmbientSound::BrownNoise => {
                    self.brown = (self.brown + w * 0.042).clamp(-1.0, 1.0) * 0.996;
                    self.lp1 += (self.brown - self.lp1) * 0.14;
                    self.lp1 * 0.36
                }
                AmbientSound::Rain => {
                    // Paul Kellet 3-pole pink noise approximation + gentle droplet pings
                    self.b0 = 0.997 * self.b0 + w * 0.029;
                    self.b1 = 0.985 * self.b1 + w * 0.032;
                    self.b2 = 0.950 * self.b2 + w * 0.048;
                    let pink = self.b0 + self.b1 + self.b2 + w * 0.022;
                    self.lp1 += (pink - self.lp1) * 0.24;

                    // Occasional soft raindrop tap
                    if self.drop_env < 0.001 && (self.rng & 0x3FFF) == 0 {
                        self.drop_env = 0.16;
                        self.drop_freq = 650.0 + ((self.rng >> 14) & 0x3FF) as f32;
                        self.drop_phase = 0.0;
                    }
                    let mut drop_sig = 0.0;
                    if self.drop_env > 0.001 {
                        self.drop_phase += 2.0 * std::f32::consts::PI * self.drop_freq / sr;
                        drop_sig = self.drop_phase.sin() * self.drop_env;
                        self.drop_env *= 0.993;
                    }
                    (self.lp1 * 0.55 + drop_sig * 0.25).clamp(-0.9, 0.9) * 0.42
                }
                AmbientSound::Ocean => {
                    // Slow breathing surf wave LFO (~0.11 Hz = 9s wave cycle)
                    self.phase += 2.0 * std::f32::consts::PI * 0.11 / sr;
                    if self.phase > 6.283_185 {
                        self.phase -= 6.283_185;
                    }
                    let swell = 0.28 + 0.72 * (0.5 + 0.5 * self.phase.sin()).powf(1.8);
                    self.brown = (self.brown + w * 0.055).clamp(-1.0, 1.0) * 0.992;
                    let cutoff = 0.05 + swell * 0.22;
                    self.lp1 += (self.brown - self.lp1) * cutoff;
                    self.lp2 += (self.lp1 - self.lp2) * (cutoff * 0.8);
                    (self.lp2 * swell * 0.52).clamp(-0.9, 0.9)
                }
            };
            *sample = (val * 32767.0).clamp(-32767.0, 32767.0) as i16;
        }
    }
}

fn synth_loop(mode_flag: Arc<AtomicU8>, alive: Arc<AtomicBool>) {
    const SR: u32 = 22_050;
    const CHUNK: usize = 2048; // ~93ms per buffer

    unsafe {
        let wf = WAVEFORMATEX {
            wFormatTag: 1, // WAVE_FORMAT_PCM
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
            let m = AmbientSound::from_u8(mode_flag.load(Ordering::Relaxed));
            synth.fill_buffer(m, &mut bufs[i], SR as f32);
            hdrs[i].lpData = windows::core::PSTR(bufs[i].as_mut_ptr() as *mut u8);
            hdrs[i].dwBufferLength = (CHUNK * 2) as u32;
            let _ = waveOutPrepareHeader(hwo, &mut hdrs[i], std::mem::size_of::<WAVEHDR>() as u32);
            let _ = waveOutWrite(hwo, &mut hdrs[i], std::mem::size_of::<WAVEHDR>() as u32);
        }

        while alive.load(Ordering::Acquire)
            && AmbientSound::from_u8(mode_flag.load(Ordering::Relaxed)) != AmbientSound::Off
        {
            let m = AmbientSound::from_u8(mode_flag.load(Ordering::Relaxed));
            for i in 0..2 {
                if (hdrs[i].dwFlags & WHDR_DONE) != 0 {
                    synth.fill_buffer(m, &mut bufs[i], SR as f32);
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
