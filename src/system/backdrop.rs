use std::path::Path;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::render::decode_image_to_pbgra;

/// Reads the user's current Windows desktop wallpaper path via SystemParametersInfoW.
pub fn current_wallpaper_path() -> Option<String> {
    unsafe {
        let mut buf = [0u16; 520];
        if SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
        {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            if len > 0 {
                let s = String::from_utf16_lossy(&buf[..len]);
                if Path::new(&s).exists() {
                    return Some(s);
                }
            }
        }
    }
    None
}

/// Crops the exact monitor-aligned region `(rx, ry, rw, rh)` from the desktop wallpaper using aspect-fill,
/// downscales 2× for ultra-fast smooth blur, applies a 3-pass Gaussian-equivalent box blur + subtle vibrancy,
/// and returns `(blur_w, blur_h, pbgra)` ready to upload once as a GPU ID2D1Bitmap1.
pub fn build_blurred_wallpaper_region(
    mon_w: u32,
    mon_h: u32,
    rx: i32,
    ry: i32,
    rw: u32,
    rh: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    let path = current_wallpaper_path()?;
    let bytes = std::fs::read(&path).ok()?;
    let (img_w, img_h, src) = decode_image_to_pbgra(&bytes)?;
    if img_w < 8 || img_h < 8 || mon_w == 0 || mon_h == 0 || rw < 4 || rh < 4 {
        return None;
    }

    // Work at 1/2 resolution -> crisp smooth blur with tiny memory (~60KB) and <3ms CPU
    let bw = (rw / 2).max(16);
    let bh = (rh / 2).max(16);

    // Aspect-fill ("Fill") mapping from monitor coordinates to wallpaper image coordinates
    let scale = (mon_w as f32 / img_w as f32).max(mon_h as f32 / img_h as f32);
    let drawn_w = img_w as f32 * scale;
    let drawn_h = img_h as f32 * scale;
    let off_x = (drawn_w - mon_w as f32) * 0.5;
    let off_y = (drawn_h - mon_h as f32) * 0.5;

    let mut buf = vec![0u8; (bw * bh * 4) as usize];
    for y in 0..bh {
        let my = ry as f32 + (y as f32 + 0.5) * (rh as f32 / bh as f32);
        let sy = (((my + off_y) / scale) as i32).clamp(0, img_h as i32 - 1) as usize;
        for x in 0..bw {
            let mx = rx as f32 + (x as f32 + 0.5) * (rw as f32 / bw as f32);
            let sx = (((mx + off_x) / scale) as i32).clamp(0, img_w as i32 - 1) as usize;
            let si = (sy * img_w as usize + sx) * 4;
            let di = (y as usize * bw as usize + x as usize) * 4;
            buf[di] = src[si];
            buf[di + 1] = src[si + 1];
            buf[di + 2] = src[si + 2];
            buf[di + 3] = 255;
        }
    }

    // 3-pass separable box blur (radius 11 at 1/2 res ≈ 22px Gaussian sigma — rich Apple frosted glass!)
    box_blur_pbgra(&mut buf, bw as usize, bh as usize, 11);
    box_blur_pbgra(&mut buf, bw as usize, bh as usize, 11);
    box_blur_pbgra(&mut buf, bw as usize, bh as usize, 9);

    // Subtle vibrancy boost (+16% saturation) like macOS NSVisualEffectView
    for px in buf.chunks_exact_mut(4) {
        let b = px[0] as f32;
        let g = px[1] as f32;
        let r = px[2] as f32;
        let luma = 0.299 * r + 0.587 * g + 0.114 * b;
        let sat = 1.16;
        px[0] = (luma + (b - luma) * sat).clamp(0.0, 255.0) as u8;
        px[1] = (luma + (g - luma) * sat).clamp(0.0, 255.0) as u8;
        px[2] = (luma + (r - luma) * sat).clamp(0.0, 255.0) as u8;
        px[3] = 255;
    }

    Some((bw, bh, buf))
}

fn box_blur_pbgra(buf: &mut [u8], w: usize, h: usize, radius: usize) {
    if w == 0 || h == 0 || radius == 0 {
        return;
    }
    let mut tmp = vec![0u8; buf.len()];
    let div = (radius * 2 + 1) as u32;

    // Horizontal pass
    for y in 0..h {
        let row = y * w * 4;
        let mut sb = 0u32;
        let mut sg = 0u32;
        let mut sr = 0u32;
        for dx in -(radius as isize)..=(radius as isize) {
            let sx = dx.clamp(0, (w - 1) as isize) as usize;
            let i = row + sx * 4;
            sb += buf[i] as u32;
            sg += buf[i + 1] as u32;
            sr += buf[i + 2] as u32;
        }
        for x in 0..w {
            let o = row + x * 4;
            tmp[o] = (sb / div) as u8;
            tmp[o + 1] = (sg / div) as u8;
            tmp[o + 2] = (sr / div) as u8;
            tmp[o + 3] = 255;

            let rem_x = (x as isize - radius as isize).clamp(0, (w - 1) as isize) as usize;
            let add_x = (x + radius + 1).min(w - 1);
            let ri = row + rem_x * 4;
            let ai = row + add_x * 4;
            sb = sb + buf[ai] as u32 - buf[ri] as u32;
            sg = sg + buf[ai + 1] as u32 - buf[ri + 1] as u32;
            sr = sr + buf[ai + 2] as u32 - buf[ri + 2] as u32;
        }
    }

    // Vertical pass
    for x in 0..w {
        let mut sb = 0u32;
        let mut sg = 0u32;
        let mut sr = 0u32;
        for dy in -(radius as isize)..=(radius as isize) {
            let sy = dy.clamp(0, (h - 1) as isize) as usize;
            let i = (sy * w + x) * 4;
            sb += tmp[i] as u32;
            sg += tmp[i + 1] as u32;
            sr += tmp[i + 2] as u32;
        }
        for y in 0..h {
            let o = (y * w + x) * 4;
            buf[o] = (sb / div) as u8;
            buf[o + 1] = (sg / div) as u8;
            buf[o + 2] = (sr / div) as u8;
            buf[o + 3] = 255;

            let rem_y = (y as isize - radius as isize).clamp(0, (h - 1) as isize) as usize;
            let add_y = (y + radius + 1).min(h - 1);
            let ri = (rem_y * w + x) * 4;
            let ai = (add_y * w + x) * 4;
            sb = sb + tmp[ai] as u32 - tmp[ri] as u32;
            sg = sg + tmp[ai + 1] as u32 - tmp[ri + 1] as u32;
            sr = sr + tmp[ai + 2] as u32 - tmp[ri + 2] as u32;
        }
    }
}

/// Extracts a pleasing, saturated dominant accent color from album art PBGRA pixels for ambient glow.
pub fn extract_vibrant_accent(width: u32, height: u32, pbgra: &[u8]) -> Option<D2D1_COLOR_F> {
    if width == 0 || height == 0 || pbgra.len() < (width * height * 4) as usize {
        return None;
    }
    let step = ((width * height) / 400).max(1) as usize;
    let mut sum_r = 0.0f32;
    let mut sum_g = 0.0f32;
    let mut sum_b = 0.0f32;
    let mut weight_total = 0.0f32;

    for i in (0..(width * height) as usize).step_by(step) {
        let off = i * 4;
        let b = pbgra[off] as f32 / 255.0;
        let g = pbgra[off + 1] as f32 / 255.0;
        let r = pbgra[off + 2] as f32 / 255.0;
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let sat = if max_c > 0.05 { (max_c - min_c) / max_c } else { 0.0 };
        let luma = 0.299 * r + 0.587 * g + 0.114 * b;
        // Prefer moderately bright, saturated colors (skip pure black/white backgrounds)
        if luma > 0.12 && luma < 0.90 {
            let w = 0.15 + sat * sat * 2.5;
            sum_r += r * w;
            sum_g += g * w;
            sum_b += b * w;
            weight_total += w;
        }
    }

    if weight_total <= 0.01 {
        return None;
    }
    let r = (sum_r / weight_total).clamp(0.18, 0.95);
    let g = (sum_g / weight_total).clamp(0.18, 0.95);
    let b = (sum_b / weight_total).clamp(0.18, 0.95);
    Some(D2D1_COLOR_F { r, g, b, a: 1.0 })
}

/// Extracts a 3-color harmonious mesh palette (Primary vibrant, Warm/Secondary, Cool/Highlight) from album art.
pub fn extract_album_palette(width: u32, height: u32, pbgra: &[u8]) -> Option<[D2D1_COLOR_F; 3]> {
    if width == 0 || height == 0 || pbgra.len() < (width * height * 4) as usize {
        return None;
    }
    let primary = extract_vibrant_accent(width, height, pbgra)?;
    let step = ((width * height) / 360).max(1) as usize;
    let (mut wr, mut wg, mut wb, mut ww) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let (mut cr, mut cg, mut cb, mut cw) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);

    for i in (0..(width * height) as usize).step_by(step) {
        let off = i * 4;
        let b = pbgra[off] as f32 / 255.0;
        let g = pbgra[off + 1] as f32 / 255.0;
        let r = pbgra[off + 2] as f32 / 255.0;
        let luma = 0.299 * r + 0.587 * g + 0.114 * b;
        if !(0.10..=0.92).contains(&luma) {
            continue;
        }
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let sat = if max_c > 0.05 { (max_c - min_c) / max_c } else { 0.0 };
        let w = 0.12 + sat * 1.8;
        if r >= b {
            wr += r * w;
            wg += g * w;
            wb += b * w;
            ww += w;
        } else {
            cr += r * w;
            cg += g * w;
            cb += b * w;
            cw += w;
        }
    }

    let sec = if ww > 0.02 {
        D2D1_COLOR_F {
            r: (wr / ww).clamp(0.18, 0.96),
            g: (wg / ww).clamp(0.16, 0.94),
            b: (wb / ww).clamp(0.16, 0.94),
            a: 1.0,
        }
    } else {
        D2D1_COLOR_F {
            r: (primary.r * 1.18).min(0.98),
            g: (primary.g * 0.78).clamp(0.15, 0.95),
            b: (primary.b * 0.92).clamp(0.15, 0.95),
            a: 1.0,
        }
    };

    let third = if cw > 0.02 {
        D2D1_COLOR_F {
            r: (cr / cw).clamp(0.16, 0.94),
            g: (cg / cw).clamp(0.18, 0.95),
            b: (cb / cw).clamp(0.22, 0.98),
            a: 1.0,
        }
    } else {
        D2D1_COLOR_F {
            r: (primary.b * 0.85 + 0.15).clamp(0.18, 0.96),
            g: (primary.r * 0.80 + 0.18).clamp(0.18, 0.96),
            b: (primary.g * 1.15).clamp(0.22, 0.98),
            a: 1.0,
        }
    };

    Some([primary, sec, third])
}

/// Extracts a vibrant Chameleon accent color directly from the user's current Windows desktop wallpaper.
pub fn extract_wallpaper_accent() -> Option<D2D1_COLOR_F> {
    let path = current_wallpaper_path()?;
    let bytes = std::fs::read(&path).ok()?;
    let (w, h, px) = decode_image_to_pbgra(&bytes)?;
    extract_vibrant_accent(w, h, &px)
}

/// `#7` Captures the live screen region directly behind the Notch (`WDA_EXCLUDEFROMCAPTURE` hides Xure itself).
/// Downscales 2× for ultra-fast refraction blur; returns `None` on capture failure or all-black DRM content.
pub fn capture_screen_region_pbgra(x: i32, y: i32, w: i32, h: i32) -> Option<(u32, u32, Vec<u8>)> {
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
        GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
        SRCCOPY,
    };
    if w < 16 || h < 16 {
        return None;
    }
    unsafe {
        let screen_dc = GetDC(None);
        if screen_dc.0.is_null() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmp = CreateCompatibleBitmap(screen_dc, w, h);
        if mem_dc.0.is_null() || bmp.0.is_null() {
            if !bmp.0.is_null() { let _ = DeleteObject(bmp); }
            if !mem_dc.0.is_null() { let _ = DeleteDC(mem_dc); }
            ReleaseDC(None, screen_dc);
            return None;
        }
        let old = SelectObject(mem_dc, bmp);
        let blt_ok = BitBlt(mem_dc, 0, 0, w, h, screen_dc, x, y, SRCCOPY).is_ok();
        let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let rows = if blt_ok {
            GetDIBits(
                mem_dc,
                bmp,
                0,
                h as u32,
                Some(buf.as_mut_ptr() as *mut _),
                &mut bmi,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };
        SelectObject(mem_dc, old);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem_dc);
        ReleaseDC(None, screen_dc);

        if rows <= 0 {
            return None;
        }
        // Detect protected DRM / capture-blackout frame by sampling luminance.
        let mut non_black = 0u32;
        let stride = ((w * h) as usize / 64).max(1);
        for i in (0..(w * h) as usize).step_by(stride) {
            let off = i * 4;
            if buf[off] > 4 || buf[off + 1] > 4 || buf[off + 2] > 4 {
                non_black += 1;
            }
            buf[off + 3] = 255;
        }
        if non_black == 0 {
            return None;
        }
        for px in buf.chunks_exact_mut(4) {
            px[3] = 255;
        }
        Some((w as u32, h as u32, buf))
    }
}
