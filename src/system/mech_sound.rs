use windows::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutUnprepareHeader, waveOutWrite,
    HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_MAPPER, WHDR_DONE,
};

use crate::theme::MechProfile;

/// `#29` Zero-asset offline Klack-style mechanical keyboard switch synthesizer via Win32 `waveOut`.
/// Generates short filtered noise/sine click impulses per profile (`Thocky`, `Creamy`, `Typewriter`, `Soft`).
pub fn play_mech_click(profile: MechProfile, volume: f32, pitch_var: f32, is_key_up: bool, seed: u32) {
    let vol = volume.clamp(0.05, 1.0) * if is_key_up { 0.58 } else { 1.0 };
    std::thread::spawn(move || {
        const SR: u32 = 22_050;
        const LEN: usize = 640; // ~29ms crisp transient
        let mut rng = seed.wrapping_mul(1664525).wrapping_add(1013904223) | 1;
        let jitter = (((rng & 0xFF) as f32 / 255.0) * 2.0 - 1.0) * pitch_var.clamp(0.0, 0.5);
        let (base_hz, decay, click_mix) = match profile {
            MechProfile::Thocky => (if is_key_up { 310.0 } else { 185.0 }, 0.986, 0.42),
            MechProfile::Creamy => (if is_key_up { 520.0 } else { 360.0 }, 0.988, 0.34),
            MechProfile::Typewriter => (if is_key_up { 1380.0 } else { 980.0 }, 0.978, 0.72),
            MechProfile::Soft => (if is_key_up { 420.0 } else { 260.0 }, 0.982, 0.18),
        };
        let freq = (base_hz * (1.0 + jitter)).max(90.0);
        let mut pcm = vec![0i16; LEN];
        let mut env = 1.0f32;
        let mut lp = 0.0f32;
        let mut phase = 0.0f32;
        for s in &mut pcm {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            let white = ((rng as f32) / (u32::MAX as f32)) * 2.0 - 1.0;
            lp += (white - lp) * if matches!(profile, MechProfile::Typewriter) { 0.72 } else { 0.36 };
            phase += std::f32::consts::TAU * freq / SR as f32;
            let body = phase.sin() * (1.0 - click_mix);
            let click = lp * click_mix;
            let val = (body + click) * env * vol * 0.75;
            *s = (val * 32767.0).clamp(-32767.0, 32767.0) as i16;
            env *= decay;
        }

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
            let mut hdr = WAVEHDR {
                lpData: windows::core::PSTR(pcm.as_mut_ptr() as *mut u8),
                dwBufferLength: (LEN * 2) as u32,
                ..Default::default()
            };
            let _ = waveOutPrepareHeader(hwo, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
            let _ = waveOutWrite(hwo, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
            let mut spins = 0;
            while (hdr.dwFlags & WHDR_DONE) == 0 && spins < 30 {
                std::thread::sleep(std::time::Duration::from_millis(5));
                spins += 1;
            }
            let _ = waveOutUnprepareHeader(hwo, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
            let _ = waveOutClose(hwo);
        }
    });
}
