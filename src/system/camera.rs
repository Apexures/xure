use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use windows::core::Interface;
use windows::Win32::Media::MediaFoundation::{
    IMF2DBuffer, IMFActivate, IMFMediaSource, IMFSourceReader, MFCreateAttributes,
    MFCreateMediaType, MFCreateSourceReaderFromMediaSource, MFEnumDeviceSources, MFMediaType_Video,
    MFShutdown, MFStartup, MFVideoFormat_NV12, MFVideoFormat_RGB32, MFVideoFormat_YUY2,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
    MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE,
    MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED, MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING,
    MF_SOURCE_READER_FIRST_VIDEO_STREAM, MF_VERSION, MFSTARTUP_NOSOCKET,
};
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED,
};

/// On-demand Quick Mirror Peek webcam capture via native Windows Media Foundation.
/// Hardware camera handle is ONLY opened while `active == true` and released immediately on close!
pub struct CameraMirror {
    session_alive: Option<Arc<AtomicBool>>,
    frame: Arc<Mutex<Option<(u32, u32, Vec<u8>)>>>,
    error: Arc<Mutex<Option<String>>>,
}

impl CameraMirror {
    pub fn new() -> Self {
        Self {
            session_alive: None,
            frame: Arc::new(Mutex::new(None)),
            error: Arc::new(Mutex::new(None)),
        }
    }

    pub fn is_open(&self) -> bool {
        self.session_alive.is_some()
    }

    pub fn open(&mut self) {
        if self.session_alive.is_some() {
            return;
        }
        if let Ok(mut e) = self.error.lock() {
            *e = None;
        }
        let flag = Arc::new(AtomicBool::new(true));
        self.session_alive = Some(flag.clone());
        let frame_out = self.frame.clone();
        let err_out = self.error.clone();
        std::thread::spawn(move || {
            if let Err(msg) = run_camera_session(&flag, &frame_out) {
                if let Ok(mut e) = err_out.lock() {
                    *e = Some(msg);
                }
            }
        });
    }

    pub fn close(&mut self) {
        if let Some(prev) = self.session_alive.take() {
            prev.store(false, Ordering::Release);
        }
        if let Ok(mut f) = self.frame.lock() {
            *f = None;
        }
    }

    pub fn take_latest_frame(&self) -> Option<(u32, u32, Vec<u8>)> {
        self.frame.lock().ok().and_then(|mut f| f.take())
    }

    pub fn last_error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|e| e.clone())
    }
}

impl Drop for CameraMirror {
    fn drop(&mut self) {
        self.close();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PixelFmt {
    Rgb32,
    Yuy2,
    Nv12,
}

#[inline]
fn yuv_to_bgra(y: i32, u: i32, v: i32) -> (u8, u8, u8) {
    let c = (y - 16).max(0);
    let d = u - 128;
    let e = v - 128;
    let r = ((298 * c + 409 * e + 128) >> 8).clamp(0, 255) as u8;
    let g = ((298 * c - 100 * d - 208 * e + 128) >> 8).clamp(0, 255) as u8;
    let b = ((298 * c + 516 * d + 128) >> 8).clamp(0, 255) as u8;
    (b, g, r)
}

unsafe fn query_stream_format(reader: &IMFSourceReader) -> Result<(u32, u32, i32, PixelFmt), String> {
    let cur_type = reader
        .GetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32)
        .map_err(|e| format!("GetCurrentMediaType: {e}"))?;
    let packed = cur_type
        .GetUINT64(&MF_MT_FRAME_SIZE)
        .unwrap_or((640u64 << 32) | 480);
    let w = ((packed >> 32) as u32).clamp(64, 3840);
    let h = ((packed & 0xFFFF_FFFF) as u32).clamp(64, 2160);
    let sub = cur_type.GetGUID(&MF_MT_SUBTYPE).unwrap_or(MFVideoFormat_RGB32);
    let fmt = if sub == MFVideoFormat_YUY2 {
        PixelFmt::Yuy2
    } else if sub == MFVideoFormat_NV12 {
        PixelFmt::Nv12
    } else {
        PixelFmt::Rgb32
    };
    let default_pitch = match fmt {
        PixelFmt::Rgb32 => (w * 4) as i32,
        PixelFmt::Yuy2 => (w * 2) as i32,
        PixelFmt::Nv12 => w as i32,
    };
    let stride = cur_type
        .GetUINT32(&MF_MT_DEFAULT_STRIDE)
        .map(|u| u as i32)
        .unwrap_or(default_pitch);
    let stride = if stride == 0 { default_pitch } else { stride };
    Ok((w, h, stride, fmt))
}

unsafe fn convert_frame_mirrored(
    scan0: *const u8,
    pitch: isize,
    total_len: usize,
    w: u32,
    h: u32,
    fmt: PixelFmt,
) -> Option<(u32, u32, Vec<u8>)> {
    let dw = (w / 2).clamp(160, 640);
    let dh = (h / 2).clamp(120, 360);
    let mut out = vec![255u8; (dw * dh * 4) as usize];

    match fmt {
        PixelFmt::Rgb32 => {
            let row_abs = pitch.unsigned_abs();
            if row_abs < (w as usize) * 4 {
                return None;
            }
            for dy in 0..dh {
                let sy = ((dy * h) / dh).min(h - 1) as isize;
                let row_ptr = scan0.offset(sy * pitch);
                for dx in 0..dw {
                    let sx = (w - 1).saturating_sub((dx * w) / dw) as usize;
                    let px = row_ptr.add(sx * 4);
                    let di = (dy as usize * dw as usize + dx as usize) * 4;
                    out[di] = *px;
                    out[di + 1] = *px.add(1);
                    out[di + 2] = *px.add(2);
                    out[di + 3] = 255;
                }
            }
            Some((dw, dh, out))
        }
        PixelFmt::Yuy2 => {
            let row_abs = pitch.unsigned_abs();
            if row_abs < (w as usize) * 2 {
                return None;
            }
            for dy in 0..dh {
                let sy = ((dy * h) / dh).min(h - 1) as isize;
                let row_ptr = scan0.offset(sy * pitch);
                for dx in 0..dw {
                    let sx = (w - 1).saturating_sub((dx * w) / dw) as usize;
                    let pair = (sx & !1) * 2;
                    let y = if sx & 1 == 0 {
                        *row_ptr.add(pair) as i32
                    } else {
                        *row_ptr.add(pair + 2) as i32
                    };
                    let u = *row_ptr.add(pair + 1) as i32;
                    let v = *row_ptr.add(pair + 3) as i32;
                    let (b, g, r) = yuv_to_bgra(y, u, v);
                    let di = (dy as usize * dw as usize + dx as usize) * 4;
                    out[di] = b;
                    out[di + 1] = g;
                    out[di + 2] = r;
                    out[di + 3] = 255;
                }
            }
            Some((dw, dh, out))
        }
        PixelFmt::Nv12 => {
            let stride = pitch.unsigned_abs().max(w as usize);
            let uv_offset = stride * h as usize;
            if total_len < uv_offset + stride * ((h as usize) / 2) {
                return None;
            }
            for dy in 0..dh {
                let sy = ((dy * h) / dh).min(h - 1) as usize;
                let y_row = scan0.add(sy * stride);
                let uv_row = scan0.add(uv_offset + (sy / 2) * stride);
                for dx in 0..dw {
                    let sx = (w - 1).saturating_sub((dx * w) / dw) as usize;
                    let y = *y_row.add(sx) as i32;
                    let uv_i = sx & !1;
                    let u = *uv_row.add(uv_i) as i32;
                    let v = *uv_row.add(uv_i + 1) as i32;
                    let (b, g, r) = yuv_to_bgra(y, u, v);
                    let di = (dy as usize * dw as usize + dx as usize) * 4;
                    out[di] = b;
                    out[di + 1] = g;
                    out[di + 2] = r;
                    out[di + 3] = 255;
                }
            }
            Some((dw, dh, out))
        }
    }
}

fn run_camera_session(
    active: &Arc<AtomicBool>,
    out: &Arc<Mutex<Option<(u32, u32, Vec<u8>)>>>,
) -> Result<(), String> {
    unsafe {
        let com_ok = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let res = (|| -> Result<(), String> {
            MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).map_err(|e| format!("MFStartup: {e}"))?;
            let inner = (|| -> Result<(), String> {
                let mut attrs = None;
                MFCreateAttributes(&mut attrs, 1).map_err(|e| format!("MFCreateAttributes: {e}"))?;
                let attrs = attrs.ok_or("No attributes")?;
                attrs
                    .SetGUID(
                        &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
                        &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
                    )
                    .map_err(|e| format!("SetGUID: {e}"))?;

                let mut devices_ptr: *mut Option<IMFActivate> = std::ptr::null_mut();
                let mut count = 0u32;
                MFEnumDeviceSources(&attrs, &mut devices_ptr, &mut count)
                    .map_err(|e| format!("MFEnumDeviceSources: {e}"))?;
                if count == 0 || devices_ptr.is_null() {
                    return Err("Kamera tidak ditemukan".into());
                }

                let slice = std::slice::from_raw_parts(devices_ptr, count as usize);
                let activate = slice[0].clone();
                // Properly Release every COM IMFActivate pointer in the CoTaskMem array before freeing it!
                for i in 0..(count as usize) {
                    std::ptr::drop_in_place(devices_ptr.add(i));
                }
                CoTaskMemFree(Some(devices_ptr as *const _));
                let activate = activate.ok_or("Kamera tidak tersedia")?;
                let source: IMFMediaSource = activate
                    .ActivateObject()
                    .map_err(|e| format!("Gagal membuka kamera: {e}"))?;

                let mut reader_attrs = None;
                MFCreateAttributes(&mut reader_attrs, 1).ok();
                if let Some(ref ra) = reader_attrs {
                    let _ = ra.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1);
                }
                let reader: IMFSourceReader =
                    MFCreateSourceReaderFromMediaSource(&source, reader_attrs.as_ref())
                        .map_err(|e| format!("SourceReader: {e}"))?;

                // Prefer RGB32 (BGRA) from Media Foundation Video Processor; fall back cleanly to YUY2/NV12 if needed
                for subtype in [MFVideoFormat_RGB32, MFVideoFormat_YUY2, MFVideoFormat_NV12] {
                    if let Ok(mtype) = MFCreateMediaType() {
                        let _ = mtype.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video);
                        let _ = mtype.SetGUID(&MF_MT_SUBTYPE, &subtype);
                        if reader
                            .SetCurrentMediaType(
                                MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
                                None,
                                &mtype,
                            )
                            .is_ok()
                        {
                            break;
                        }
                    }
                }

                let (mut w, mut h, mut default_stride, mut fmt) = query_stream_format(&reader)?;

                while active.load(Ordering::Relaxed) {
                    let mut flags = 0u32;
                    let mut sample = None;
                    if reader
                        .ReadSample(
                            MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
                            0,
                            None,
                            Some(&mut flags),
                            None,
                            Some(&mut sample),
                        )
                        .is_err()
                    {
                        std::thread::sleep(Duration::from_millis(40));
                        continue;
                    }
                    if (flags & (MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32)) != 0 {
                        if let Ok((nw, nh, ns, nf)) = query_stream_format(&reader) {
                            w = nw;
                            h = nh;
                            default_stride = ns;
                            fmt = nf;
                        }
                    }
                    if let Some(smp) = sample {
                        if let Ok(buf) = smp.ConvertToContiguousBuffer() {
                            // Prefer IMF2DBuffer::Lock2D for exact hardware scanline0 + signed pitch!
                            let mut converted = None;
                            if let Ok(buf2d) = buf.cast::<IMF2DBuffer>() {
                                let mut scan0 = std::ptr::null_mut();
                                let mut pitch = 0i32;
                                if buf2d.Lock2D(&mut scan0, &mut pitch).is_ok() && !scan0.is_null() {
                                    let len_est = (pitch.unsigned_abs() as usize) * (h as usize) * 2;
                                    converted = convert_frame_mirrored(
                                        scan0,
                                        pitch as isize,
                                        len_est,
                                        w,
                                        h,
                                        fmt,
                                    );
                                    let _ = buf2d.Unlock2D();
                                }
                            }
                            if converted.is_none() {
                                let mut ptr = std::ptr::null_mut();
                                let mut cur_len = 0u32;
                                if buf.Lock(&mut ptr, None, Some(&mut cur_len)).is_ok()
                                    && !ptr.is_null()
                                {
                                    let pitch = default_stride as isize;
                                    let scan0 = if pitch < 0 {
                                        // Bottom-up DIB: start at the last row and step backward
                                        let row_abs = pitch.unsigned_abs();
                                        if (cur_len as usize) >= row_abs * (h as usize) {
                                            ptr.add(row_abs * (h as usize - 1))
                                        } else {
                                            ptr
                                        }
                                    } else {
                                        ptr
                                    };
                                    converted = convert_frame_mirrored(
                                        scan0,
                                        pitch,
                                        cur_len as usize,
                                        w,
                                        h,
                                        fmt,
                                    );
                                    let _ = buf.Unlock();
                                }
                            }
                            if let Some(frame) = converted {
                                if let Ok(mut dst) = out.lock() {
                                    *dst = Some(frame);
                                }
                            }
                        }
                    }
                    std::thread::sleep(Duration::from_millis(38)); // ~24 FPS mirror
                }
                let _ = source.Shutdown();
                Ok(())
            })();
            let _ = MFShutdown();
            inner
        })();
        if com_ok {
            CoUninitialize();
        }
        res
    }
}
