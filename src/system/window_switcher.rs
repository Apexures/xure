use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextLengthW, GetWindowTextW, IsIconic, IsWindowVisible,
    SetForegroundWindow, ShowWindow, SW_RESTORE,
};

/// `#25` Lists visible non-cloaked top-level Windows for Peninsula-style `>win` switcher.
pub fn list_open_windows(ignore_hwnd: HWND, max_items: usize, filter: &str) -> Vec<(isize, String)> {
    struct Ctx {
        ignore: isize,
        out: Vec<(isize, String)>,
    }
    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut Ctx);
        if hwnd.0 as isize == ctx.ignore || !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut _,
            std::mem::size_of::<u32>() as u32,
        );
        if cloaked != 0 {
            return BOOL(1);
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 || len > 260 {
            return BOOL(1);
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let got = GetWindowTextW(hwnd, &mut buf);
        if got > 0 {
            let title = String::from_utf16_lossy(&buf[..got as usize]).trim().to_string();
            if !title.is_empty() && title != "Program Manager" && title != "Xure" {
                ctx.out.push((hwnd.0 as isize, title));
            }
        }
        BOOL(1)
    }

    let mut ctx = Ctx {
        ignore: ignore_hwnd.0 as isize,
        out: Vec::with_capacity(24),
    };
    unsafe {
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut Ctx as isize));
    }
    let q = filter.trim().to_ascii_lowercase();
    ctx.out
        .into_iter()
        .filter(|(_, t)| q.is_empty() || t.to_ascii_lowercase().contains(&q))
        .take(max_items.clamp(1, 20))
        .collect()
}

pub fn focus_window(raw_hwnd: isize) {
    unsafe {
        let hwnd = HWND(raw_hwnd as *mut _);
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}
