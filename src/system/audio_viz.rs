use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator,
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};

pub const NUM_BANDS: usize = 12;

/// Real-time WASAPI loopback 12-band musical spectrum analyzer.
/// Lazily activates only when music is playing and visualization is visible — 0% CPU when idle.
pub struct AudioSpectrum {
    active: Arc<AtomicBool>,
    shutdown: Arc<AtomicBool>,
    bands: Arc<Mutex<[f32; NUM_BANDS]>>,
    running_thread: bool,
}

impl AudioSpectrum {
    pub fn new() -> Self {
        Self {
            active: Arc::new(AtomicBool::new(false)),
            shutdown: Arc::new(AtomicBool::new(false)),
            bands: Arc::new(Mutex::new([0.0; NUM_BANDS])),
            running_thread: false,
        }
    }

    pub fn set_active(&mut self, on: bool) {
        let prev = self.active.swap(on, Ordering::Relaxed);
        if on && !self.running_thread {
            self.running_thread = true;
            let flag = self.active.clone();
            let stop = self.shutdown.clone();
            let out = self.bands.clone();
            std::thread::spawn(move || capture_loop(flag, stop, out));
        } else if !on && prev {
            if let Ok(mut b) = self.bands.lock() {
                *b = [0.0; NUM_BANDS];
            }
        }
    }

    pub fn bands(&self) -> [f32; NUM_BANDS] {
        self.bands.lock().map(|b| *b).unwrap_or([0.0; NUM_BANDS])
    }
}

impl Drop for AudioSpectrum {
    fn drop(&mut self) {
        self.active.store(false, Ordering::Relaxed);
        self.shutdown.store(true, Ordering::Relaxed);
    }
}

fn capture_loop(
    active: Arc<AtomicBool>,
    shutdown: Arc<AtomicBool>,
    out_bands: Arc<Mutex<[f32; NUM_BANDS]>>,
) {
    while !shutdown.load(Ordering::Relaxed) {
        while !active.load(Ordering::Relaxed) {
            if shutdown.load(Ordering::Relaxed) {
                return;
            }
            std::thread::sleep(Duration::from_millis(120));
        }
        let _ = run_wasapi_session(&active, &shutdown, &out_bands);
        // Back off briefly before retrying if audio device changed
        if active.load(Ordering::Relaxed) && !shutdown.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(400));
        }
    }
}

fn run_wasapi_session(
    active: &Arc<AtomicBool>,
    shutdown: &Arc<AtomicBool>,
    out_bands: &Arc<Mutex<[f32; NUM_BANDS]>>,
) -> windows::core::Result<()> {
    unsafe {
        let com_ok = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let res = (|| -> windows::core::Result<()> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let active_dev_id = device
                .GetId()
                .ok()
                .map(|p| {
                    let s = p.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(p.0 as *const _));
                    s
                })
                .unwrap_or_default();
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;

            let mix_ptr = client.GetMixFormat()?;
            if mix_ptr.is_null() {
                return Ok(());
            }
            let wf: WAVEFORMATEX = *mix_ptr;
            let sample_rate = wf.nSamplesPerSec.max(8000) as f32;
            let channels = wf.nChannels.max(1) as usize;
            let bits = wf.wBitsPerSample;
            // Detect true 32-bit IEEE float vs 32-bit signed integer PCM (USB DACs!)
            const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
            const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
            const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT_BYTES: [u8; 16] = [
                0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00,
                0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
            ];
            let is_float32 = if bits == 32 {
                if wf.wFormatTag == WAVE_FORMAT_IEEE_FLOAT {
                    true
                } else if wf.wFormatTag == WAVE_FORMAT_EXTENSIBLE && wf.cbSize >= 22 {
                    let raw_wf = std::slice::from_raw_parts(mix_ptr as *const u8, 40);
                    raw_wf[24..40] == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT_BYTES
                } else {
                    false
                }
            } else {
                false
            };

            // 50ms buffer duration in 100-ns units
            let init_res = client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK,
                500_000,
                0,
                mix_ptr,
                None,
            );
            CoTaskMemFree(Some(mix_ptr as *const _));
            init_res?;

            let capture: IAudioCaptureClient = client.GetService()?;
            client.Start()?;

            // 12 perceptual log-spaced musical frequencies (Hz)
            let freqs: [f32; NUM_BANDS] = [
                65.0, 115.0, 190.0, 320.0, 520.0, 860.0, 1400.0, 2250.0, 3600.0, 5500.0, 8200.0,
                11800.0,
            ];
            let mut ring = Vec::<f32>::with_capacity(1024);
            let mut smoothed = [0.0f32; NUM_BANDS];
            let mut dev_check_ticks = 0u32;

            while active.load(Ordering::Relaxed) && !shutdown.load(Ordering::Relaxed) {
                // Rebind seamlessly if user switches speakers <-> headphones/Bluetooth TWS!
                dev_check_ticks += 1;
                if dev_check_ticks >= 150 {
                    dev_check_ticks = 0;
                    if let Ok(cur_dev) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) {
                        if let Ok(p) = cur_dev.GetId() {
                            let cur_id = p.to_string().unwrap_or_default();
                            CoTaskMemFree(Some(p.0 as *const _));
                            if !cur_id.is_empty() && cur_id != active_dev_id {
                                break;
                            }
                        }
                    }
                }

                let Ok(mut pkt_len) = capture.GetNextPacketSize() else {
                    // AUDCLNT_E_DEVICE_INVALIDATED -> break and rebind cleanly!
                    break;
                };
                let mut got_audio = false;
                let mut stream_err = false;
                while pkt_len > 0 {
                    let mut data_ptr = std::ptr::null_mut();
                    let mut num_frames = 0u32;
                    let mut flags = 0u32;
                    if capture
                        .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
                        .is_err()
                    {
                        stream_err = true;
                        break;
                    }
                    let silent = (flags & 0x2) != 0; // AUDCLNT_BUFFERFLAGS_SILENT
                    if !silent && !data_ptr.is_null() && num_frames > 0 {
                        got_audio = true;
                        let frames = num_frames as usize;
                        if bits == 32 && is_float32 {
                            let slice =
                                std::slice::from_raw_parts(data_ptr as *const f32, frames * channels);
                            for f in 0..frames {
                                let mut mono = 0.0f32;
                                for c in 0..channels {
                                    let s = slice[f * channels + c];
                                    if s.is_finite() {
                                        mono += s.clamp(-2.0, 2.0);
                                    }
                                }
                                ring.push(mono / channels as f32);
                            }
                        } else if bits == 32 {
                            let slice =
                                std::slice::from_raw_parts(data_ptr as *const i32, frames * channels);
                            for f in 0..frames {
                                let mut mono = 0.0f32;
                                for c in 0..channels {
                                    mono += slice[f * channels + c] as f32 / 2_147_483_648.0;
                                }
                                ring.push(mono / channels as f32);
                            }
                        } else if bits == 16 {
                            let slice =
                                std::slice::from_raw_parts(data_ptr as *const i16, frames * channels);
                            for f in 0..frames {
                                let mut mono = 0.0f32;
                                for c in 0..channels {
                                    mono += slice[f * channels + c] as f32 / 32768.0;
                                }
                                ring.push(mono / channels as f32);
                            }
                        }
                    }
                    let _ = capture.ReleaseBuffer(num_frames);
                    match capture.GetNextPacketSize() {
                        Ok(n) => pkt_len = n,
                        Err(_) => {
                            stream_err = true;
                            break;
                        }
                    }
                }
                if stream_err {
                    break;
                }

                if ring.len() > 512 {
                    let excess = ring.len() - 512;
                    ring.drain(0..excess);
                }

                if got_audio && ring.len() >= 256 {
                    let slice = &ring[ring.len() - 256..];
                    let raw = compute_goertzel_bands(slice, sample_rate, &freqs);
                    for i in 0..NUM_BANDS {
                        // Fast attack, graceful release
                        let target = raw[i];
                        if target > smoothed[i] {
                            smoothed[i] = smoothed[i] * 0.35 + target * 0.65;
                        } else {
                            smoothed[i] = smoothed[i] * 0.78 + target * 0.22;
                        }
                    }
                } else {
                    for v in &mut smoothed {
                        *v *= 0.80;
                    }
                }

                if let Ok(mut b) = out_bands.lock() {
                    *b = smoothed;
                }
                std::thread::sleep(Duration::from_millis(16));
            }

            let _ = client.Stop();
            Ok(())
        })();
        if com_ok {
            CoUninitialize();
        }
        res
    }
}

/// Pure-Rust Goertzel DFT bank with Hann windowing — exact perceptual band energy with zero crates.
pub fn compute_goertzel_bands(samples: &[f32], sample_rate: f32, freqs: &[f32; NUM_BANDS]) -> [f32; NUM_BANDS] {
    let n = samples.len();
    if n < 16 {
        return [0.0; NUM_BANDS];
    }
    let nf = n as f32;
    let mut out = [0.0f32; NUM_BANDS];

    for (bi, &freq) in freqs.iter().enumerate() {
        let omega = 2.0 * std::f32::consts::PI * freq / sample_rate;
        let coeff = 2.0 * omega.cos();
        let mut s_prev = 0.0f32;
        let mut s_prev2 = 0.0f32;
        for (i, &x) in samples.iter().enumerate() {
            // Hann window reduces spectral leakage cleanly
            let w = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (nf - 1.0)).cos());
            let s = x * w + coeff * s_prev - s_prev2;
            s_prev2 = s_prev;
            s_prev = s;
        }
        let power = (s_prev2 * s_prev2 + s_prev * s_prev - coeff * s_prev * s_prev2).max(0.0);
        let mag = power.sqrt() / (nf * 0.18);
        // Perceptual log boost + gentle high-frequency compensation
        let tilt = 1.0 + (bi as f32 / NUM_BANDS as f32) * 1.4;
        let v = (1.0 + mag * 9.0 * tilt).ln() / 2.6;
        out[bi] = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goertzel_detects_pure_sine_band() {
        let sr = 48000.0;
        let freqs: [f32; NUM_BANDS] = [
            65.0, 115.0, 190.0, 320.0, 520.0, 860.0, 1400.0, 2250.0, 3600.0, 5500.0, 8200.0,
            11800.0,
        ];
        // Generate a clean 1400 Hz sine (index 6)
        let samples: Vec<f32> = (0..256)
            .map(|i| (2.0 * std::f32::consts::PI * 1400.0 * i as f32 / sr).sin() * 0.5)
            .collect();
        let bands = compute_goertzel_bands(&samples, sr, &freqs);
        assert!(bands[6] > 0.55, "1400Hz band={}", bands[6]);
        assert!(bands[6] > bands[0] * 2.0, "peak should exceed bass band");
    }
}
