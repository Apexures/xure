use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    HHOOK, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN,
    WM_SYSKEYUP,
};

// PRIVACY GUARANTEE:
// - When `OSD_ACTIVE == false` (default), `vkCode` is NEVER read or stored (strict count-only for Bongo/Mech Sound!).
// - When user explicitly enables Keystroke Presenter OSD (`#31`), only live display tokens are queued transiently in memory.
static KEY_DOWN_PULSES: AtomicU32 = AtomicU32::new(0);
static KEY_UP_PULSES: AtomicU32 = AtomicU32::new(0);
static HOOK_ACTIVE: AtomicBool = AtomicBool::new(false);
static OSD_ACTIVE: AtomicBool = AtomicBool::new(false);
static OSD_SHORTCUTS_ONLY: AtomicBool = AtomicBool::new(true);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static OSD_LAST_TOKEN: Mutex<Option<(String, Instant)>> = Mutex::new(None);

fn vk_label(vk: u32) -> String {
    match vk {
        0x20 => "Space".into(),
        0x0D => "Enter".into(),
        0x08 => "Backspace".into(),
        0x09 => "Tab".into(),
        0x1B => "Esc".into(),
        0x25 => "←".into(),
        0x26 => "↑".into(),
        0x27 => "→".into(),
        0x28 => "↓".into(),
        0x2E => "Del".into(),
        0x70..=0x7B => format!("F{}", vk - 0x6F),
        0x41..=0x5A | 0x30..=0x39 => char::from_u32(vk).map(|c| c.to_string()).unwrap_or_default(),
        _ => String::new(),
    }
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam.0 as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            KEY_DOWN_PULSES.fetch_add(1, Ordering::Relaxed);
            if OSD_ACTIVE.load(Ordering::Relaxed) && lparam.0 != 0 {
                let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
                let vk = kb.vkCode;
                if !matches!(vk, 0xA0..=0xA5 | 0x10..=0x12) {
                    let ctrl = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
                    let alt = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
                    let shift = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
                    let shortcuts_only = OSD_SHORTCUTS_ONLY.load(Ordering::Relaxed);
                    if !shortcuts_only || ctrl || alt {
                        let key = vk_label(vk);
                        if !key.is_empty() {
                            let mut parts = Vec::with_capacity(4);
                            if ctrl { parts.push("Ctrl"); }
                            if alt { parts.push("Alt"); }
                            if shift { parts.push("Shift"); }
                            parts.push(&key);
                            if let Ok(mut slot) = OSD_LAST_TOKEN.try_lock() {
                                *slot = Some((parts.join(" + "), Instant::now()));
                            }
                        }
                    }
                }
            }
        } else if msg == WM_KEYUP || msg == WM_SYSKEYUP {
            KEY_UP_PULSES.fetch_add(1, Ordering::Relaxed);
        }
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

/// Shared non-blocking `WH_KEYBOARD_LL` coordinator for `#18` Bongo Cat, `#29` Mech Sound, and `#31` Keystroke OSD.
pub struct SharedInputHook {
    running: bool,
    window_start: Instant,
    window_keys: u32,
    pub rolling_wpm: u32,
    pub last_pulse_at: Option<Instant>,
}

impl SharedInputHook {
    pub fn new() -> Self {
        Self {
            running: false,
            window_start: Instant::now(),
            window_keys: 0,
            rolling_wpm: 0,
            last_pulse_at: None,
        }
    }

    pub fn configure(&mut self, enable_hook: bool, osd_on: bool, osd_shortcuts_only: bool) {
        OSD_ACTIVE.store(osd_on, Ordering::Relaxed);
        OSD_SHORTCUTS_ONLY.store(osd_shortcuts_only, Ordering::Relaxed);
        if !osd_on {
            if let Ok(mut slot) = OSD_LAST_TOKEN.lock() {
                *slot = None;
            }
        }
        if enable_hook && !self.running {
            self.running = true;
            HOOK_ACTIVE.store(true, Ordering::Release);
            std::thread::spawn(|| unsafe {
                let tid = GetCurrentThreadId();
                HOOK_THREAD_ID.store(tid, Ordering::Release);
                let Ok(hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), None, 0) else {
                    HOOK_ACTIVE.store(false, Ordering::Release);
                    HOOK_THREAD_ID.store(0, Ordering::Release);
                    return;
                };
                let mut msg = MSG::default();
                while HOOK_ACTIVE.load(Ordering::Acquire) {
                    if !GetMessageW(&mut msg, None, 0, 0).as_bool() {
                        break;
                    }
                    if msg.message == WM_QUIT {
                        break;
                    }
                }
                let _ = UnhookWindowsHookEx(hook);
                HOOK_THREAD_ID.store(0, Ordering::Release);
            });
        } else if !enable_hook && self.running {
            self.running = false;
            HOOK_ACTIVE.store(false, Ordering::Release);
            let tid = HOOK_THREAD_ID.load(Ordering::Acquire);
            if tid != 0 {
                unsafe {
                    let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
                }
            }
            self.rolling_wpm = 0;
            self.window_keys = 0;
            KEY_DOWN_PULSES.store(0, Ordering::Relaxed);
            KEY_UP_PULSES.store(0, Ordering::Relaxed);
        }
    }

    /// Consumes pending `(key_down, key_up)` pulse counts.
    pub fn poll_pulses(&mut self) -> (u32, u32) {
        if !self.running {
            return (0, 0);
        }
        let down = KEY_DOWN_PULSES.swap(0, Ordering::Relaxed);
        let up = KEY_UP_PULSES.swap(0, Ordering::Relaxed);
        if down > 0 {
            self.window_keys += down;
            self.last_pulse_at = Some(Instant::now());
        }
        let elapsed = self.window_start.elapsed().as_secs_f32();
        if elapsed >= 2.0 {
            let instant_wpm = ((self.window_keys as f32 / elapsed) * 12.0).round() as u32;
            self.rolling_wpm = (self.rolling_wpm + instant_wpm) / 2;
            self.window_keys = 0;
            self.window_start = Instant::now();
        }
        if self.last_pulse_at.map(|t| t.elapsed() > Duration::from_secs(3)).unwrap_or(true) {
            self.rolling_wpm = 0;
        }
        (down, up)
    }

    pub fn current_osd_token(linger_ms: u32) -> Option<String> {
        let guard = OSD_LAST_TOKEN.lock().ok()?;
        let (tok, at) = guard.as_ref()?;
        if at.elapsed().as_millis() <= linger_ms as u128 {
            Some(tok.clone())
        } else {
            None
        }
    }
}

impl Drop for SharedInputHook {
    fn drop(&mut self) {
        self.configure(false, false, true);
    }
}
