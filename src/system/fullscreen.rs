use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetLastInputInfo, RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, LASTINPUTINFO,
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
};
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowRect, IsWindowVisible,
};

pub const HK_TOGGLE_NOTCH: i32 = 1;
pub const HK_QUICK_TOOLS: i32 = 2;
pub const HK_SMART_OCR: i32 = 3;
pub const HK_SCREEN_SNIP: i32 = 4;
pub const HK_COLOR_PICKER: i32 = 5;
pub const HK_BOSS_KEY: i32 = 6;

pub fn register_global_hotkeys(hwnd: HWND) {
    unsafe {
        let mods = HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_NOREPEAT.0);
        // Ctrl+Alt+N = Toggle / Pin Notch
        let _ = RegisterHotKey(hwnd, HK_TOGGLE_NOTCH, mods, b'N' as u32);
        // Ctrl+Alt+Space = Quick Search / Math / Translate / Currency
        let _ = RegisterHotKey(hwnd, HK_QUICK_TOOLS, mods, 0x20);
        // Ctrl+Alt+O = Smart Offline OCR
        let _ = RegisterHotKey(hwnd, HK_SMART_OCR, mods, b'O' as u32);
        // Ctrl+Alt+S = Screen Snip
        let _ = RegisterHotKey(hwnd, HK_SCREEN_SNIP, mods, b'S' as u32);
        // Ctrl+Alt+C = Color Picker Loupe
        let _ = RegisterHotKey(hwnd, HK_COLOR_PICKER, mods, b'C' as u32);
        // Ctrl+Alt+H = Boss-Key Privacy Mask
        let _ = RegisterHotKey(hwnd, HK_BOSS_KEY, mods, b'H' as u32);
    }
}

pub fn unregister_global_hotkeys(hwnd: HWND) {
    unsafe {
        for id in [HK_TOGGLE_NOTCH, HK_QUICK_TOOLS, HK_SMART_OCR, HK_SCREEN_SNIP, HK_COLOR_PICKER, HK_BOSS_KEY] {
            let _ = UnregisterHotKey(hwnd, id);
        }
    }
}

/// Returns true when a fullscreen game or video covers the monitor where Xure currently sits.
pub fn is_fullscreen_app_active(own_hwnd: HWND, notch_mon: RECT) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || fg == own_hwnd || !IsWindowVisible(fg).as_bool() {
            return false;
        }
        let mut class_buf = [0u16; 64];
        let clen = GetClassNameW(fg, &mut class_buf);
        if clen > 0 {
            let cls = String::from_utf16_lossy(&class_buf[..clen as usize]);
            if cls == "Progman" || cls == "WorkerW" || cls == "Shell_TrayWnd" {
                return false;
            }
        }
        let mut wrect = RECT::default();
        if GetWindowRect(fg, &mut wrect).is_err() {
            return false;
        }
        let hmon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
            return false;
        }
        let mr = mi.rcMonitor;
        // Only hide if the fullscreen app is on the SAME monitor as Xure!
        let same_monitor = mr.left == notch_mon.left
            && mr.top == notch_mon.top
            && mr.right == notch_mon.right
            && mr.bottom == notch_mon.bottom;
        if !same_monitor {
            return false;
        }
        if let Ok(state) = SHQueryUserNotificationState() {
            if state == QUNS_RUNNING_D3D_FULL_SCREEN {
                return true;
            }
        }
        wrect.left <= mr.left + 1
            && wrect.top <= mr.top + 1
            && wrect.right >= mr.right - 1
            && wrect.bottom >= mr.bottom - 1
    }
}

/// Seconds since last keyboard/mouse input.
pub fn idle_seconds() -> u64 {
    unsafe {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut info).as_bool() {
            let now = (GetTickCount64() & 0xFFFF_FFFF) as u32;
            let diff = now.wrapping_sub(info.dwTime);
            (diff / 1000) as u64
        } else {
            0
        }
    }
}

/// Trims unused working-set pages when collapsed to keep idle RAM ~2-5 MB.
pub fn trim_working_set() {
    unsafe {
        let proc = GetCurrentProcess();
        let _ = SetProcessWorkingSetSize(proc, usize::MAX, usize::MAX);
    }
}
