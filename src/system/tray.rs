use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos,
    PostMessageW, SetForegroundWindow, TrackPopupMenu, HICON, ICONINFO, MF_CHECKED, MF_SEPARATOR,
    MF_STRING, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, WM_APP, WM_NULL,
};

pub const WM_TRAY_ICON: u32 = WM_APP + 10;

pub const TRAY_CMD_TOGGLE: u32 = 1001;
pub const TRAY_CMD_PIN: u32 = 1002;
pub const TRAY_CMD_QUICK: u32 = 1003;
pub const TRAY_CMD_OCR: u32 = 1004;
pub const TRAY_CMD_SNIP: u32 = 1005;
pub const TRAY_CMD_COLOR: u32 = 1006;
pub const TRAY_CMD_POMODORO: u32 = 1007;
pub const TRAY_CMD_SETTINGS: u32 = 1009;
pub const TRAY_CMD_QUIT: u32 = 1010;

pub struct TrayIcon {
    hwnd: HWND,
    hicon: HICON,
    installed: bool,
}

impl TrayIcon {
    pub fn install(hwnd: HWND) -> Self {
        let hicon = create_xure_icon();
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAY_ICON,
            hIcon: hicon,
            ..Default::default()
        };
        let tip: Vec<u16> = "Xure — Smart Notch".encode_utf16().collect();
        for (i, ch) in tip.iter().take(nid.szTip.len() - 1).enumerate() {
            nid.szTip[i] = *ch;
        }
        let installed = unsafe { Shell_NotifyIconW(NIM_ADD, &nid).as_bool() };
        Self {
            hwnd,
            hicon,
            installed,
        }
    }

    pub fn show_menu(&self, pinned: bool, is_id: bool) -> u32 {
        unsafe {
            let Ok(hmenu) = CreatePopupMenu() else {
                return 0;
            };
            let add_item = |id: u32, label: &str, checked: bool| {
                let w: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
                let flags = if checked {
                    MF_STRING | MF_CHECKED
                } else {
                    MF_STRING
                };
                let _ = AppendMenuW(hmenu, flags, id as usize, PCWSTR(w.as_ptr()));
            };
            let add_sep = || {
                let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
            };

            if is_id {
                add_item(TRAY_CMD_TOGGLE, "Buka / Tutup Xure (Ctrl+Alt+N)", false);
                add_item(TRAY_CMD_PIN, "Pin Notch Terbuka", pinned);
                add_sep();
                add_item(TRAY_CMD_QUICK, "Pencarian Cepat & Kurs (Ctrl+Alt+Space)", false);
                add_item(TRAY_CMD_OCR, "Smart OCR Offline (Ctrl+Alt+O)", false);
                add_item(TRAY_CMD_SNIP, "Screenshot Area (Ctrl+Alt+S)", false);
                add_item(TRAY_CMD_COLOR, "Color Picker Loupe (Ctrl+Alt+C)", false);
                add_item(TRAY_CMD_POMODORO, "Pomodoro & Tugas", false);
                add_sep();
                add_item(TRAY_CMD_SETTINGS, "Pengaturan...", false);
                add_sep();
                add_item(TRAY_CMD_QUIT, "Keluar dari Xure", false);
            } else {
                add_item(TRAY_CMD_TOGGLE, "Toggle Xure (Ctrl+Alt+N)", false);
                add_item(TRAY_CMD_PIN, "Pin Notch Open", pinned);
                add_sep();
                add_item(TRAY_CMD_QUICK, "Quick Search & Tools (Ctrl+Alt+Space)", false);
                add_item(TRAY_CMD_OCR, "Smart Offline OCR (Ctrl+Alt+O)", false);
                add_item(TRAY_CMD_SNIP, "Screen Snip (Ctrl+Alt+S)", false);
                add_item(TRAY_CMD_COLOR, "Color Picker Loupe (Ctrl+Alt+C)", false);
                add_item(TRAY_CMD_POMODORO, "Pomodoro & Tasks", false);
                add_sep();
                add_item(TRAY_CMD_SETTINGS, "Settings...", false);
                add_sep();
                add_item(TRAY_CMD_QUIT, "Quit Xure", false);
            }

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(self.hwnd);
            let cmd = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                None,
            );
            let _ = PostMessageW(self.hwnd, WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(hmenu);
            cmd.0 as u32
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe {
            if self.installed {
                let nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: self.hwnd,
                    uID: 1,
                    ..Default::default()
                };
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            if !self.hicon.0.is_null() {
                let _ = DestroyIcon(self.hicon);
            }
        }
    }
}

/// Procedurally renders a sleek 32x32 glowing "X" dark glass icon for the tray & window (zero .ico files needed).
pub fn create_xure_icon() -> HICON {
    unsafe {
        let size = 32i32;
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let Ok(hbmp): Result<HBITMAP, _> = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            return HICON::default();
        };
        if !bits.is_null() {
            let pixels = std::slice::from_raw_parts_mut(bits as *mut u8, (size * size * 4) as usize);
            for y in 0..size {
                for x in 0..size {
                    let fx = (x as f32) - 15.5;
                    let fy = (y as f32) - 15.5;
                    // Rounded squircle SDF
                    let ax = fx.abs() - 9.5;
                    let ay = fy.abs() - 9.5;
                    let sdf = (ax.max(0.0).hypot(ay.max(0.0)) + ax.max(ay).min(0.0)) - 5.0;
                    let idx = ((y * size + x) * 4) as usize;
                    if sdf <= 0.5 {
                        let alpha = ((0.5 - sdf).clamp(0.0, 1.0) * 255.0) as u8;
                        // Dark obsidian glass with subtle blue-cyan diagonal "X"
                        let d1 = (fx - fy).abs() / std::f32::consts::SQRT_2;
                        let d2 = (fx + fy).abs() / std::f32::consts::SQRT_2;
                        let in_x = fx.abs() < 8.5 && fy.abs() < 8.5 && (d1 < 2.2 || d2 < 2.2);
                        let (r, g, b) = if in_x {
                            (105u8, 195u8, 255u8)
                        } else if sdf > -1.2 {
                            (85u8, 125u8, 185u8)
                        } else {
                            (14u8, 18u8, 28u8)
                        };
                        pixels[idx] = b;
                        pixels[idx + 1] = g;
                        pixels[idx + 2] = r;
                        pixels[idx + 3] = alpha;
                    }
                }
            }
        }
        let hmask = CreateBitmap(size, size, 1, 1, None);
        let ii = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hmask,
            hbmColor: hbmp,
        };
        let icon = CreateIconIndirect(&ii).unwrap_or_default();
        let _ = DeleteObject(hbmp);
        let _ = DeleteObject(hmask);
        icon
    }
}
