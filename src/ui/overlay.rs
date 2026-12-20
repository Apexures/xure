use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontIndirectW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, EndPaint, FillRect, FrameRect, GetDC, ReleaseDC,
    RoundRect, SelectObject, SetBkMode, SetDIBitsToDevice, SetTextColor, StretchBlt, TextOutW,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, LOGFONTW, PAINTSTRUCT,
    PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, LoadCursorW, PostQuitMessage, RegisterClassW,
    SetForegroundWindow, SetWindowLongPtrW, ShowWindow, TranslateMessage, GWLP_USERDATA,
    IDC_CROSS, MSG, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SW_SHOW, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONDOWN,
    WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::config::{screenshots_dir, Language};
use crate::i18n::Strings;
use crate::render::save_bgra_to_png;
use crate::services::astro::LocalDateTime;
use crate::system::clipboard::write_clipboard_bgra;
use crate::system::ocr::{capture_screen_region, recognize_text_offline};
use crate::ui::BgResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayMode {
    Ocr,
    Snip,
    ColorPicker,
}

static OVERLAY_ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorFormat {
    Hex,
    Rgb,
    Hsl,
    Oklch,
    Tailwind,
}

impl ColorFormat {
    pub fn next(self) -> Self {
        match self {
            Self::Hex => Self::Rgb,
            Self::Rgb => Self::Hsl,
            Self::Hsl => Self::Oklch,
            Self::Oklch => Self::Tailwind,
            Self::Tailwind => Self::Hex,
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Oklch => "OKLCH",
            Self::Tailwind => "TW",
        }
    }

    pub fn format_rgb(self, r: u8, g: u8, b: u8) -> String {
        match self {
            Self::Hex => format!("#{:02X}{:02X}{:02X}", r, g, b),
            Self::Rgb => format!("rgb({r}, {g}, {b})"),
            Self::Hsl => {
                let (h, s, l) = rgb_to_hsl(r, g, b);
                format!("hsl({h}, {s}%, {l}%)")
            }
            Self::Oklch => {
                let (l, c, h) = rgb_to_oklch(r, g, b);
                format!("oklch({l:.2} {c:.3} {h:.0})")
            }
            Self::Tailwind => format!("bg-[#{:02X}{:02X}{:02X}]", r, g, b),
        }
    }
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (i32, i32, i32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-5 {
        return (0, 0, (l * 100.0).round() as i32);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let mut h = if (max - rf).abs() < 1e-5 {
        (gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }
    } else if (max - gf).abs() < 1e-5 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h /= 6.0;
    ((h * 360.0).round() as i32, (s * 100.0).round() as i32, (l * 100.0).round() as i32)
}

fn rgb_to_oklch(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let lin = |u: u8| -> f32 {
        let x = u as f32 / 255.0;
        if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    let (lr, lg, lb) = (lin(r), lin(g), lin(b));
    let l_ = (0.41222146 * lr + 0.53633255 * lg + 0.051445995 * lb).cbrt();
    let m_ = (0.2119035 * lr + 0.6806995 * lg + 0.10739696 * lb).cbrt();
    let s_ = (0.08830246 * lr + 0.28171885 * lg + 0.6299787 * lb).cbrt();
    let l = 0.21045426 * l_ + 0.7936178 * m_ - 0.004072047 * s_;
    let a = 1.9779985 * l_ - 2.4285922 * m_ + 0.4505937 * s_;
    let b_ok = 0.025904037 * l_ + 0.78277177 * m_ - 0.80867577 * s_;
    let c = (a * a + b_ok * b_ok).sqrt();
    let mut h = b_ok.atan2(a).to_degrees();
    if h < 0.0 {
        h += 360.0;
    }
    (l.clamp(0.0, 1.0), c.max(0.0), h)
}

/// `#32` WCAG 2.1 relative luminance & contrast ratio against black/white.
pub fn relative_luminance(r: u8, g: u8, b: u8) -> f32 {
    let lin = |u: u8| -> f32 {
        let x = u as f32 / 255.0;
        if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

pub fn wcag_contrast_ratio(rgb_a: (u8, u8, u8), rgb_b: (u8, u8, u8)) -> f32 {
    let la = relative_luminance(rgb_a.0, rgb_a.1, rgb_a.2);
    let lb = relative_luminance(rgb_b.0, rgb_b.1, rgb_b.2);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

pub fn wcag_grade(ratio: f32) -> &'static str {
    if ratio >= 7.0 { "AAA" } else if ratio >= 4.5 { "AA" } else if ratio >= 3.0 { "AA+" } else { "Low" }
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        ((r1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

/// `#32` Generates complementary/analogous/triadic harmony swatches.
pub fn harmony_swatches(r: u8, g: u8, b: u8, mode: crate::theme::HarmonyMode) -> Vec<(u8, u8, u8)> {
    let (h, s, l) = rgb_to_hsl(r, g, b);
    let sf = (s as f32 / 100.0).clamp(0.25, 0.95);
    let lf = (l as f32 / 100.0).clamp(0.18, 0.82);
    match mode {
        crate::theme::HarmonyMode::Off => Vec::new(),
        crate::theme::HarmonyMode::Complementary => vec![hsl_to_rgb(h as f32 + 180.0, sf, lf)],
        crate::theme::HarmonyMode::Analogous => vec![
            hsl_to_rgb(h as f32 - 30.0, sf, lf),
            hsl_to_rgb(h as f32 + 30.0, sf, lf),
        ],
        crate::theme::HarmonyMode::Triadic => vec![
            hsl_to_rgb(h as f32 + 120.0, sf, lf),
            hsl_to_rgb(h as f32 + 240.0, sf, lf),
        ],
    }
}

struct OverlayState {
    mode: OverlayMode,
    color_fmt: ColorFormat,
    pin_immediate: bool,
    lang: Language,
    vw: i32,
    vh: i32,
    bgra: Vec<u8>,
    dim_dc: HDC,
    dim_bmp: HBITMAP,
    orig_dc: HDC,
    orig_bmp: HBITMAP,
    back_dc: HDC,
    back_bmp: HBITMAP,
    dragging: bool,
    start_x: i32,
    start_y: i32,
    cur_x: i32,
    cur_y: i32,
    completed: bool,
    cancelled: bool,
}

impl Drop for OverlayState {
    fn drop(&mut self) {
        unsafe {
            if !self.dim_dc.0.is_null() {
                let _ = DeleteDC(self.dim_dc);
            }
            if !self.dim_bmp.0.is_null() {
                let _ = DeleteObject(self.dim_bmp);
            }
            if !self.orig_dc.0.is_null() {
                let _ = DeleteDC(self.orig_dc);
            }
            if !self.orig_bmp.0.is_null() {
                let _ = DeleteObject(self.orig_bmp);
            }
            if !self.back_dc.0.is_null() {
                let _ = DeleteDC(self.back_dc);
            }
            if !self.back_bmp.0.is_null() {
                let _ = DeleteObject(self.back_bmp);
            }
        }
    }
}

impl OverlayState {
    fn sample_rgb(&self, x: i32, y: i32) -> (u8, u8, u8) {
        let sx = x.clamp(0, self.vw - 1) as usize;
        let sy = y.clamp(0, self.vh - 1) as usize;
        let idx = (sy * self.vw as usize + sx) * 4;
        if idx + 2 < self.bgra.len() {
            (self.bgra[idx + 2], self.bgra[idx + 1], self.bgra[idx])
        } else {
            (0, 0, 0)
        }
    }

    fn selection_rect(&self) -> (i32, i32, i32, i32) {
        let x0 = self.start_x.min(self.cur_x).clamp(0, self.vw);
        let y0 = self.start_y.min(self.cur_y).clamp(0, self.vh);
        let x1 = self.start_x.max(self.cur_x).clamp(0, self.vw);
        let y1 = self.start_y.max(self.cur_y).clamp(0, self.vh);
        (x0, y0, x1 - x0, y1 - y0)
    }

    fn crop_bgra(&self, x: i32, y: i32, w: i32, h: i32) -> Vec<u8> {
        let mut out = vec![0u8; (w * h * 4) as usize];
        let src_stride = (self.vw * 4) as usize;
        let dst_stride = (w * 4) as usize;
        for row in 0..(h as usize) {
            let s_off = ((y as usize + row) * src_stride) + (x as usize * 4);
            let d_off = row * dst_stride;
            out[d_off..d_off + dst_stride].copy_from_slice(&self.bgra[s_off..s_off + dst_stride]);
        }
        out
    }
}

/// Launches a modal fullscreen capture overlay on a dedicated UI thread so the main notch never stalls.
static LOUPE_WCAG_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static LOUPE_HARMONY_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);

pub fn set_loupe_prefs(wcag_on: bool, mode: crate::theme::HarmonyMode) {
    LOUPE_WCAG_ON.store(wcag_on, std::sync::atomic::Ordering::Relaxed);
    let m = match mode {
        crate::theme::HarmonyMode::Off => 0,
        crate::theme::HarmonyMode::Complementary => 1,
        crate::theme::HarmonyMode::Analogous => 2,
        crate::theme::HarmonyMode::Triadic => 3,
    };
    LOUPE_HARMONY_MODE.store(m, std::sync::atomic::Ordering::Relaxed);
}

pub fn spawn_overlay(mode: OverlayMode, lang: Language, _owner_hwnd: HWND, bg_tx: mpsc::Sender<BgResult>) {
    if OVERLAY_ACTIVE.swap(true, Ordering::AcqRel) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("xure-overlay".into())
        .spawn(move || {
            run_overlay_modal(mode, lang, bg_tx);
            OVERLAY_ACTIVE.store(false, Ordering::Release);
        });
    if spawned.is_err() {
        OVERLAY_ACTIVE.store(false, Ordering::Release);
    }
}

struct ComGuard(bool);

impl ComGuard {
    fn init() -> Self {
        let ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
        Self(ok)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn run_overlay_modal(mode: OverlayMode, lang: Language, bg_tx: mpsc::Sender<BgResult>) {
    let _com = ComGuard::init();
    unsafe {
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);

        let Ok((_, _, bgra)) = capture_screen_region(vx, vy, vw, vh) else {
            return;
        };

        // Precompute softly dimmed backdrop for Snip/OCR; keep untouched for ColorPicker
        let dim_bgra = if mode == OverlayMode::ColorPicker {
            bgra.clone()
        } else {
            let mut d = bgra.clone();
            for px in d.chunks_exact_mut(4) {
                px[0] = (px[0] as u16 * 55 / 100) as u8;
                px[1] = (px[1] as u16 * 55 / 100) as u8;
                px[2] = (px[2] as u16 * 55 / 100) as u8;
            }
            d
        };

        // Pre-upload full-screen GDI bitmaps ONCE so dragging Snip/OCR/Loupe runs at zero-alloc 144Hz!
        let screen_dc = GetDC(HWND::default());
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: vw,
                biHeight: -vh,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let dim_dc = CreateCompatibleDC(screen_dc);
        let dim_bmp = CreateCompatibleBitmap(screen_dc, vw, vh);
        SelectObject(dim_dc, dim_bmp);
        SetDIBitsToDevice(dim_dc, 0, 0, vw as u32, vh as u32, 0, 0, 0, vh as u32, dim_bgra.as_ptr() as *const _, &bmi, DIB_RGB_COLORS);

        let orig_dc = CreateCompatibleDC(screen_dc);
        let orig_bmp = CreateCompatibleBitmap(screen_dc, vw, vh);
        SelectObject(orig_dc, orig_bmp);
        SetDIBitsToDevice(orig_dc, 0, 0, vw as u32, vh as u32, 0, 0, 0, vh as u32, bgra.as_ptr() as *const _, &bmi, DIB_RGB_COLORS);

        let back_dc = CreateCompatibleDC(screen_dc);
        let back_bmp = CreateCompatibleBitmap(screen_dc, vw, vh);
        SelectObject(back_dc, back_bmp);
        ReleaseDC(HWND::default(), screen_dc);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);

        let mut state = Box::new(OverlayState {
            mode,
            color_fmt: ColorFormat::Hex,
            pin_immediate: false,
            lang,
            vw,
            vh,
            bgra,
            dim_dc,
            dim_bmp,
            orig_dc,
            orig_bmp,
            back_dc,
            back_bmp,
            dragging: false,
            start_x: pt.x - vx,
            start_y: pt.y - vy,
            cur_x: pt.x - vx,
            cur_y: pt.y - vy,
            completed: false,
            cancelled: false,
        });

        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let cls_name: Vec<u16> = "XureCaptureOverlayClass\0".encode_utf16().collect();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(overlay_wndproc),
            hInstance: hinstance.into(),
            hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
            lpszClassName: PCWSTR(cls_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let hwnd = match CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            PCWSTR(cls_name.as_ptr()),
            PCWSTR::null(),
            WS_POPUP,
            vx,
            vy,
            vw,
            vh,
            None,
            None,
            hinstance,
            None,
        ) {
            Ok(h) => h,
            Err(_) => return,
        };

        let state_ptr = &mut *state as *mut OverlayState as isize;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetCapture(hwnd);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = ReleaseCapture();
        let _ = DestroyWindow(hwnd);

        if state.cancelled || !state.completed {
            return;
        }

        match state.mode {
            OverlayMode::ColorPicker => {
                let (r, g, b) = state.sample_rgb(state.cur_x, state.cur_y);
                let hex = format!("#{:02X}{:02X}{:02X}", r, g, b);
                let formatted = state.color_fmt.format_rgb(r, g, b);
                let _ = bg_tx.send(BgResult::ColorPicked {
                    formatted,
                    hex,
                    rgb: (r, g, b),
                });
            }
            OverlayMode::Ocr => {
                let (rx, ry, rw, rh) = state.selection_rect();
                if rw > 8 && rh > 8 {
                    let cropped = state.crop_bgra(rx, ry, rw, rh);
                    let res = recognize_text_offline(rw as u32, rh as u32, &cropped);
                    let _ = bg_tx.send(BgResult::OcrDone(res));
                }
            }
            OverlayMode::Snip => {
                let (rx, ry, rw, rh) = state.selection_rect();
                if rw > 4 && rh > 4 {
                    let cropped = state.crop_bgra(rx, ry, rw, rh);
                    let _ = write_clipboard_bgra(HWND::default(), rw as u32, rh as u32, &cropped);
                    let now = LocalDateTime::now();
                    let filename = format!(
                        "xure-{:04}{:02}{:02}-{:02}{:02}{:02}.png",
                        now.year, now.month, now.day, now.hour, now.minute, now.second
                    );
                    let full_path = screenshots_dir().join(filename);
                    let res = save_bgra_to_png(&full_path, rw as u32, rh as u32, &cropped)
                        .map(|_| full_path.to_string_lossy().into_owned());
                    let arc_img = Arc::new((rw as u32, rh as u32, cropped));
                    if state.pin_immediate {
                        spawn_pinned_snip_window(Arc::clone(&arc_img));
                    }
                    let _ = bg_tx.send(BgResult::SnipDone {
                        res,
                        pinned_bgra: Some(arc_img),
                    });
                }
            }
        }
    }
}

unsafe extern "system" fn overlay_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_KEYDOWN => {
            if wparam.0 == 0x1B {
                // Escape
                st.cancelled = true;
                PostQuitMessage(0);
                return LRESULT(0);
            } else if wparam.0 == 0x09 && st.mode == OverlayMode::ColorPicker {
                // Tab cycles HEX -> RGB -> HSL -> OKLCH -> Tailwind
                st.color_fmt = st.color_fmt.next();
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
                return LRESULT(0);
            } else if (wparam.0 == b'P' as usize || wparam.0 == b'p' as usize)
                && st.mode == OverlayMode::Snip
                && st.dragging
            {
                st.pin_immediate = true;
                st.dragging = false;
                st.completed = true;
                PostQuitMessage(0);
                return LRESULT(0);
            }
        }
        WM_RBUTTONDOWN => {
            st.cancelled = true;
            PostQuitMessage(0);
            return LRESULT(0);
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            st.cur_x = x;
            st.cur_y = y;
            if st.mode == OverlayMode::ColorPicker {
                st.completed = true;
                PostQuitMessage(0);
            } else {
                st.dragging = true;
                st.start_x = x;
                st.start_y = y;
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            }
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            st.cur_x = (lparam.0 & 0xFFFF) as i16 as i32;
            st.cur_y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            if st.dragging || st.mode == OverlayMode::ColorPicker {
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            }
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            if st.dragging {
                st.cur_x = (lparam.0 & 0xFFFF) as i16 as i32;
                st.cur_y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                st.dragging = false;
                st.completed = true;
                PostQuitMessage(0);
            }
            return LRESULT(0);
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            paint_overlay(hdc, st);
            let _ = EndPaint(hwnd, &ps);
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn create_ui_font(px_height: i32, weight: i32) -> windows::Win32::Graphics::Gdi::HFONT {
    let mut lf = LOGFONTW {
        lfHeight: -px_height,
        lfWeight: weight,
        lfQuality: windows::Win32::Graphics::Gdi::FONT_QUALITY(5), // CLEARTYPE_QUALITY
        ..Default::default()
    };
    for (i, c) in "Segoe UI".encode_utf16().enumerate() {
        if i < lf.lfFaceName.len() - 1 {
            lf.lfFaceName[i] = c;
        }
    }
    CreateFontIndirectW(&lf)
}

unsafe fn draw_rounded_pill(hdc: HDC, l: i32, t: i32, r: i32, b: i32, rad: i32, fill_bgr: u32, stroke_bgr: u32) {
    let br = CreateSolidBrush(COLORREF(fill_bgr));
    let pen = CreatePen(PS_SOLID, 1, COLORREF(stroke_bgr));
    let old_br = SelectObject(hdc, br);
    let old_pen = SelectObject(hdc, pen);
    let _ = RoundRect(hdc, l, t, r, b, rad, rad);
    SelectObject(hdc, old_br);
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(br);
    let _ = DeleteObject(pen);
}

unsafe fn paint_overlay(hdc: HDC, st: &OverlayState) {
    let mem_dc = st.back_dc;
    let _ = BitBlt(mem_dc, 0, 0, st.vw, st.vh, st.dim_dc, 0, 0, SRCCOPY);
    let font = create_ui_font(14, 600);
    let old_font = SelectObject(mem_dc, font);

    if st.mode == OverlayMode::ColorPicker {
        let cell = 13i32;
        let loupe_size = cell * 11; // 143x143 crisp 11x11 pixel grid
        let badge_w = 278i32;
        let mut lx = st.cur_x + 24;
        let mut ly = st.cur_y + 24;
        if lx + badge_w + 14 > st.vw {
            lx = (st.cur_x - badge_w - 24).max(8);
        }
        if ly + loupe_size + 58 > st.vh {
            ly = (st.cur_y - loupe_size - 62).max(8);
        }

        // Soft outer shadow + rounded glass loupe frame
        draw_rounded_pill(mem_dc, lx - 5, ly - 5, lx + loupe_size + 5, ly + loupe_size + 5, 16, 0x0018120E, 0x00FFE066);

        let _ = StretchBlt(
            mem_dc,
            lx,
            ly,
            loupe_size,
            loupe_size,
            st.orig_dc,
            (st.cur_x - 5).clamp(0, (st.vw - 11).max(0)),
            (st.cur_y - 5).clamp(0, (st.vh - 11).max(0)),
            11,
            11,
            SRCCOPY,
        );

        // Subtle pixel grid lines inside the loupe
        let grid_pen = CreatePen(PS_SOLID, 1, COLORREF(0x002E2A26));
        let old_p = SelectObject(mem_dc, grid_pen);
        for k in 1..11 {
            let gx = lx + k * cell;
            let gy = ly + k * cell;
            let _ = windows::Win32::Graphics::Gdi::MoveToEx(mem_dc, gx, ly, None);
            let _ = windows::Win32::Graphics::Gdi::LineTo(mem_dc, gx, ly + loupe_size);
            let _ = windows::Win32::Graphics::Gdi::MoveToEx(mem_dc, lx, gy, None);
            let _ = windows::Win32::Graphics::Gdi::LineTo(mem_dc, lx + loupe_size, gy);
        }
        SelectObject(mem_dc, old_p);
        let _ = DeleteObject(grid_pen);

        // Bright center target pixel box
        let border_brush = CreateSolidBrush(COLORREF(0x00FFCC44));
        let cx = lx + 5 * cell;
        let cy = ly + 5 * cell;
        let cross = RECT { left: cx - 1, top: cy - 1, right: cx + cell + 1, bottom: cy + cell + 1 };
        FrameRect(mem_dc, &cross, border_brush);
        let _ = DeleteObject(border_brush);

        // Multi-format rounded pill badge underneath loupe (`Tab` cycles format + `#32` WCAG contrast & harmonies!)
        let (r, g, b) = st.sample_rgb(st.cur_x, st.cur_y);
        let by0 = ly + loupe_size + 10;
        draw_rounded_pill(mem_dc, lx - 5, by0, lx - 5 + badge_w, by0 + 54, 14, 0x001B1613, 0x00584A3E);

        let swatch_bgr = ((b as u32) << 16) | ((g as u32) << 8) | (r as u32);
        draw_rounded_pill(mem_dc, lx + 3, by0 + 8, lx + 23, by0 + 28, 6, swatch_bgr, 0x00FFFFFF);

        SetBkMode(mem_dc, TRANSPARENT);
        SetTextColor(mem_dc, COLORREF(0x00FFF8F0));
        let formatted = st.color_fmt.format_rgb(r, g, b);
        let label = format!("{}  [Tab: {}]", formatted, st.color_fmt.tag());
        let wlbl: Vec<u16> = label.encode_utf16().collect();
        let _ = TextOutW(mem_dc, lx + 30, by0 + 8, &wlbl);

        // `#32` Live WCAG AA/AAA contrast vs white & black + configurable harmony swatches
        let show_wcag = LOUPE_WCAG_ON.load(std::sync::atomic::Ordering::Relaxed);
        let h_mode = match LOUPE_HARMONY_MODE.load(std::sync::atomic::Ordering::Relaxed) {
            0 => crate::theme::HarmonyMode::Off,
            2 => crate::theme::HarmonyMode::Analogous,
            3 => crate::theme::HarmonyMode::Triadic,
            _ => crate::theme::HarmonyMode::Complementary,
        };
        if show_wcag {
            let cw = wcag_contrast_ratio((r, g, b), (255, 255, 255));
            let cb = wcag_contrast_ratio((r, g, b), (0, 0, 0));
            let wcag_txt = format!("W {:.1}:1 {}  ·  B {:.1}:1 {}", cw, wcag_grade(cw), cb, wcag_grade(cb));
            let ww: Vec<u16> = wcag_txt.encode_utf16().collect();
            SetTextColor(mem_dc, COLORREF(0x00B8D4B8));
            let _ = TextOutW(mem_dc, lx + 6, by0 + 31, &ww);
        }
        for (i, (hr, hg, hb)) in harmony_swatches(r, g, b, h_mode).into_iter().enumerate() {
            let hbgr = ((hb as u32) << 16) | ((hg as u32) << 8) | (hr as u32);
            let sx = lx + badge_w - 48 + (i as i32) * 20;
            draw_rounded_pill(mem_dc, sx, by0 + 31, sx + 15, by0 + 46, 4, hbgr, 0x00FFFFFF);
        }
    } else if st.dragging {
        let (rx, ry, rw, rh) = st.selection_rect();
        if rw > 2 && rh > 2 {
            let _ = BitBlt(mem_dc, rx, ry, rw, rh, st.orig_dc, rx, ry, SRCCOPY);

            // Outer soft glow + crisp inner cyan-blue rounded selection border
            let glow_pen = CreatePen(PS_SOLID, 4, COLORREF(0x00784818));
            let main_pen = CreatePen(PS_SOLID, 2, COLORREF(0x00FFBE48));
            let null_brush = windows::Win32::Graphics::Gdi::GetStockObject(
                windows::Win32::Graphics::Gdi::NULL_BRUSH,
            );
            let old_br = SelectObject(mem_dc, null_brush);
            let old_pen = SelectObject(mem_dc, glow_pen);
            let _ = RoundRect(mem_dc, rx - 1, ry - 1, rx + rw + 1, ry + rh + 1, 10, 10);
            SelectObject(mem_dc, main_pen);
            let _ = RoundRect(mem_dc, rx, ry, rx + rw, ry + rh, 8, 8);
            SelectObject(mem_dc, old_pen);
            SelectObject(mem_dc, old_br);
            let _ = DeleteObject(glow_pen);
            let _ = DeleteObject(main_pen);

            // Rounded floating dimension & shortcut pill
            let tag_y = if ry >= 38 { ry - 32 } else { (ry + rh + 8).min(st.vh - 34) };
            let is_ocr = st.mode == OverlayMode::Ocr;
            let dim = if is_ocr {
                format!("OCR  ·  {rw} × {rh} px")
            } else {
                format!("SNIP  ·  {rw} × {rh} px   [P: Pin]")
            };
            let pill_w = if is_ocr { 156 } else { 236 };
            draw_rounded_pill(mem_dc, rx, tag_y, rx + pill_w, tag_y + 26, 12, 0x001C1612, 0x00FFBE48);
            SetBkMode(mem_dc, TRANSPARENT);
            SetTextColor(mem_dc, COLORREF(0x00FFFFFF));
            let wdim: Vec<u16> = dim.encode_utf16().collect();
            let _ = TextOutW(mem_dc, rx + 10, tag_y + 4, &wdim);
        }
    } else {
        // Floating top rounded glass hint pill
        let s = Strings::of(st.lang);
        let hint = if st.mode == OverlayMode::Ocr {
            s.overlay_ocr_hint()
        } else {
            s.overlay_snip_hint()
        };
        let pw = 490;
        let px = ((st.vw - pw) / 2).max(16);
        draw_rounded_pill(mem_dc, px, 22, px + pw, 56, 17, 0x001D1712, 0x007A5B3E);
        SetBkMode(mem_dc, TRANSPARENT);
        SetTextColor(mem_dc, COLORREF(0x00FFFFFF));
        let whint: Vec<u16> = hint.encode_utf16().collect();
        let _ = TextOutW(mem_dc, px + 20, 30, &whint);
    }

    SelectObject(mem_dc, old_font);
    let _ = DeleteObject(font);
    let _ = BitBlt(hdc, 0, 0, st.vw, st.vh, mem_dc, 0, 0, SRCCOPY);
}

// ─────────────────────────────────────────────────────────────────────────────
// Pin-to-Screen Floating Always-On-Top Snip Reference Window
// (Drag to move, Scroll to zoom 0.5x..2.5x, Right-Click or Esc to close)
// ─────────────────────────────────────────────────────────────────────────────

struct PinnedSnipState {
    src_w: i32,
    src_h: i32,
    scale: f32,
    bgra: Arc<(u32, u32, Vec<u8>)>,
}

pub fn spawn_pinned_snip_window(img: Arc<(u32, u32, Vec<u8>)>) {
    if img.0 < 4 || img.1 < 4 {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("xure-pin-snip".into())
        .spawn(move || unsafe {
            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            let cls_name: Vec<u16> = "XurePinnedSnipClass\0".encode_utf16().collect();
            let wc = WNDCLASSW {
                lpfnWndProc: Some(pinned_snip_wndproc),
                hInstance: hinstance.into(),
                hCursor: LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_SIZEALL)
                    .unwrap_or_default(),
                lpszClassName: PCWSTR(cls_name.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let w = (img.0 as i32).clamp(64, 1400);
            let h = (img.1 as i32).clamp(48, 900);
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let wx = (pt.x - w / 2).max(24);
            let wy = (pt.y - h / 2).max(24);

            let Ok(hwnd) = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                PCWSTR(cls_name.as_ptr()),
                PCWSTR::null(),
                WS_POPUP,
                wx,
                wy,
                w + 6,
                h + 6,
                None,
                None,
                hinstance,
                None,
            ) else {
                return;
            };

            let mut st = Box::new(PinnedSnipState {
                src_w: img.0 as i32,
                src_h: img.1 as i32,
                scale: 1.0,
                bgra: img,
            });
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, &mut *st as *mut PinnedSnipState as isize);
            let _ = ShowWindow(hwnd, SW_SHOW);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let _ = DestroyWindow(hwnd);
        });
}

unsafe extern "system" fn pinned_snip_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, SendMessageW, SetWindowPos, HTCAPTION, HWND_TOPMOST, SWP_NOACTIVATE,
        SWP_NOMOVE, WM_MOUSEWHEEL, WM_NCLBUTTONDOWN,
    };
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PinnedSnipState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_LBUTTONDOWN => {
            let _ = ReleaseCapture();
            let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
            return LRESULT(0);
        }
        WM_RBUTTONDOWN => {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        WM_KEYDOWN => {
            if wparam.0 == 0x1B {
                PostQuitMessage(0);
                return LRESULT(0);
            }
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) as u16) as i16;
            let next = (st.scale + if delta > 0 { 0.12 } else { -0.12 }).clamp(0.4, 2.5);
            if (next - st.scale).abs() > 0.01 {
                st.scale = next;
                let nw = ((st.src_w as f32 * st.scale).round() as i32).max(48) + 6;
                let nh = ((st.src_h as f32 * st.scale).round() as i32).max(36) + 6;
                let _ = SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, nw, nh, SWP_NOMOVE | SWP_NOACTIVATE);
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(hwnd, None, false);
            }
            return LRESULT(0);
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rc);
            let ww = (rc.right - rc.left).max(8);
            let wh = (rc.bottom - rc.top).max(8);

            let border_br = CreateSolidBrush(COLORREF(0x00FFBE48));
            let dark_br = CreateSolidBrush(COLORREF(0x00161310));
            let full_rc = RECT { left: 0, top: 0, right: ww, bottom: wh };
            let inner_rc = RECT { left: 2, top: 2, right: ww - 2, bottom: wh - 2 };
            FillRect(hdc, &full_rc, border_br);
            FillRect(hdc, &inner_rc, dark_br);
            let _ = DeleteObject(border_br);
            let _ = DeleteObject(dark_br);

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: st.src_w,
                    biHeight: -st.src_h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let _ = windows::Win32::Graphics::Gdi::SetStretchBltMode(
                hdc,
                windows::Win32::Graphics::Gdi::STRETCH_HALFTONE,
            );
            let _ = windows::Win32::Graphics::Gdi::StretchDIBits(
                hdc,
                3,
                3,
                ww - 6,
                wh - 6,
                0,
                0,
                st.src_w,
                st.src_h,
                Some(st.bgra.2.as_ptr() as *const _),
                &bmi,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            let _ = EndPaint(hwnd, &ps);
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_color_picker_modes_accurately() {
        assert_eq!(ColorFormat::Hex.format_rgb(59, 130, 246), "#3B82F6");
        assert_eq!(ColorFormat::Rgb.format_rgb(59, 130, 246), "rgb(59, 130, 246)");
        assert_eq!(ColorFormat::Tailwind.format_rgb(59, 130, 246), "bg-[#3B82F6]");
        assert!(ColorFormat::Hsl.format_rgb(59, 130, 246).starts_with("hsl("));
        assert!(ColorFormat::Oklch.format_rgb(59, 130, 246).starts_with("oklch("));
    }

    #[test]
    fn wcag_contrast_and_harmonies_are_accurate() {
        let bw = wcag_contrast_ratio((0, 0, 0), (255, 255, 255));
        assert!((bw - 21.0).abs() < 0.05);
        assert_eq!(wcag_grade(bw), "AAA");
        assert_eq!(harmony_swatches(255, 0, 0, crate::theme::HarmonyMode::Complementary).len(), 1);
        assert_eq!(harmony_swatches(255, 0, 0, crate::theme::HarmonyMode::Triadic).len(), 2);
    }
}
