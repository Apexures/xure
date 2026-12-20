#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod http;
mod i18n;
mod icons;
mod physics;
mod render;
mod services;
mod system;
mod theme;
mod ui;

use std::time::Instant;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    GetLastError, COLORREF, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, GetMonitorInfoW, GetStockObject, MonitorFromPoint, SetWindowRgn, BLACK_BRUSH,
    HBRUSH, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, ReleaseCapture, SetFocus, TrackMouseEvent, TME_LEAVE,
    TRACKMOUSEEVENT, VK_CONTROL, VK_DELETE, VK_MENU,
};
use windows::Win32::UI::Shell::HDROP;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, KillTimer, LoadCursorW, PeekMessageW,
    PostMessageW, PostQuitMessage, RegisterClassW, SendMessageW, SetForegroundWindow,
    SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TranslateMessage, GWLP_USERDATA, HTCAPTION, HWND_TOPMOST, IDC_ARROW, LWA_ALPHA, MSG, PM_REMOVE,
    SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_SHOW, SW_SHOWNOACTIVATE, WM_ACTIVATE, WM_CHAR,
    WM_CLIPBOARDUPDATE, WM_CLOSE, WM_DESTROY, WM_DROPFILES, WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCLBUTTONDOWN, WM_QUIT,
    WM_RBUTTONUP, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::render::{D2DRenderer, FontWeight, TextAlign};
use crate::system::audio::WM_VOLUME_CHANGED;
use crate::system::backdrop::{build_blurred_wallpaper_region, extract_wallpaper_accent};
use crate::system::clipboard::{
    extract_dropped_files, read_clipboard_image, read_clipboard_text, register_clipboard_listener,
    take_ole_dropped_files, unregister_clipboard_listener, WM_OLE_DRAG_STATE, WM_OLE_FILES_DROPPED,
};
use crate::system::media::MediaCommand;
use crate::theme::{rgba, Palette};
use crate::system::fullscreen::{
    idle_seconds, is_fullscreen_app_active, register_global_hotkeys, trim_working_set,
    unregister_global_hotkeys, HK_BOSS_KEY, HK_COLOR_PICKER, HK_QUICK_TOOLS, HK_SCREEN_SNIP,
    HK_SMART_OCR, HK_TOGGLE_NOTCH,
};
use crate::system::tray::{
    TrayIcon, TRAY_CMD_COLOR, TRAY_CMD_OCR, TRAY_CMD_PIN, TRAY_CMD_POMODORO, TRAY_CMD_QUICK,
    TRAY_CMD_QUIT, TRAY_CMD_SETTINGS, TRAY_CMD_SNIP, TRAY_CMD_TOGGLE, WM_TRAY_ICON,
};
use crate::ui::notch::{NotchApp, WINDOW_CANVAS_H, WINDOW_CANVAS_W};
use crate::ui::overlay::{spawn_overlay, OverlayMode};
use crate::ui::settings::{SettingsView, SETTINGS_H, SETTINGS_W};
use crate::ui::NotchTab;

const NOTCH_CLASS: &str = "XureNotchWindowClass";
const SETTINGS_CLASS: &str = "XureSettingsWindowClass";
const DIMMER_CLASS: &str = "XureDimmerWindowClass";
const FLOAT_LYRICS_CLASS: &str = "XureFloatingLyricsWindowClass";
const AMBILIGHT_CLASS: &str = "XureAmbilightWindowClass";
const TELEPROMPTER_CLASS: &str = "XureTeleprompterWindowClass";
const OSD_CLASS: &str = "XureKeystrokeOsdWindowClass";
const TELEPROMPTER_W: i32 = 460;
const TELEPROMPTER_H: i32 = 96;
const OSD_W: i32 = 340;
const OSD_H: i32 = 46;
const FLOAT_LYRICS_W: i32 = 580;
const FLOAT_LYRICS_H: i32 = 54;
const TIMER_FRAME: usize = 1;
const TIMER_STARTUP_TRIM: usize = 3;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_MOUSEHWHEEL: u32 = 0x020E;
const WM_DPICHANGED: u32 = 0x02E0;
const WM_WAKE_EXISTING: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 42;

struct AppHost {
    notch_hwnd: HWND,
    settings_hwnd: HWND,
    dimmer_hwnd: HWND,
    float_lyrics_hwnd: HWND,
    ambilight_hwnd: HWND,
    teleprompter_hwnd: HWND,
    osd_hwnd: HWND,
    notch_renderer: D2DRenderer,
    settings_renderer: Option<D2DRenderer>,
    float_lyrics_renderer: Option<D2DRenderer>,
    ambilight_renderer: Option<D2DRenderer>,
    teleprompter_renderer: Option<D2DRenderer>,
    osd_renderer: Option<D2DRenderer>,
    shake_last_x: i32,
    shake_last_dir: i32,
    shake_score: f32,
    notch_backdrop: Option<ID2D1Bitmap1>,
    live_lens_bmp: Option<ID2D1Bitmap1>,
    last_lens_capture: Instant,
    wda_excluded: bool,
    settings_backdrop: Option<ID2D1Bitmap1>,
    app: NotchApp,
    settings: SettingsView,
    tray: Option<TrayIcon>,
    dpi: f32,
    dpi_scale: f32,
    last_frame: Instant,
    fast_timer: bool,
    was_expanded: bool,
    tracking_mouse: bool,
    last_rgn_w: i32,
    last_rgn_h: i32,
    active_monitor: RECT,
    click_through: bool,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn primary_monitor_rect() -> RECT {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            mi.rcMonitor
        } else {
            RECT { left: 0, top: 0, right: 1920, bottom: 1080 }
        }
    }
}

fn monitor_rect_at_point(pt: POINT) -> RECT {
    unsafe {
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            mi.rcMonitor
        } else {
            primary_monitor_rect()
        }
    }
}

fn rects_equal(a: RECT, b: RECT) -> bool {
    a.left == b.left && a.top == b.top && a.right == b.right && a.bottom == b.bottom
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let log_path = crate::config::data_dir().join("crash.log");
        let _ = std::fs::write(&log_path, format!("{info}\n"));
    }));
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let preview_dir = {
            let mut args = std::env::args().skip(1);
            if args.next().as_deref() == Some("--preview") {
                args.next()
            } else {
                None
            }
        };

        let mutex_name = wide("Local\\XureNotchSingleInstanceV2");
        let _mutex = if preview_dir.is_none() {
            let m = CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr()));
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let cls = wide(NOTCH_CLASS);
                if let Ok(existing) = FindWindowW(PCWSTR(cls.as_ptr()), PCWSTR::null()) {
                    let _ = PostMessageW(existing, WM_WAKE_EXISTING, WPARAM(0), LPARAM(0));
                }
                return;
            }
            Some(m)
        } else {
            None
        };

        let _ = OleInitialize(None);

        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let notch_cls = wide(NOTCH_CLASS);
        let settings_cls = wide(SETTINGS_CLASS);
        let dimmer_cls = wide(DIMMER_CLASS);
        let float_cls = wide(FLOAT_LYRICS_CLASS);
        let ambilight_cls = wide(AMBILIGHT_CLASS);
        let tele_cls = wide(TELEPROMPTER_CLASS);
        let osd_cls = wide(OSD_CLASS);

        for (cls, proc_fn, bg_brush) in [
            (
                &notch_cls,
                notch_wndproc as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
                HBRUSH::default(),
            ),
            (&settings_cls, settings_wndproc, HBRUSH::default()),
            (
                &dimmer_cls,
                passthrough_wndproc,
                HBRUSH(GetStockObject(BLACK_BRUSH).0),
            ),
            (&float_cls, passthrough_wndproc, HBRUSH::default()),
            (&ambilight_cls, passthrough_wndproc, HBRUSH::default()),
            (&tele_cls, passthrough_wndproc, HBRUSH::default()),
            (&osd_cls, passthrough_wndproc, HBRUSH::default()),
        ] {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(proc_fn),
                hInstance: hinstance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: bg_brush,
                lpszClassName: PCWSTR(cls.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
        }

        let mon = primary_monitor_rect();
        let mon_w = mon.right - mon.left;

        let notch_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP,
            PCWSTR(notch_cls.as_ptr()),
            PCWSTR(wide("Xure").as_ptr()),
            WS_POPUP,
            mon.left + (mon_w - WINDOW_CANVAS_W) / 2,
            mon.top,
            WINDOW_CANVAS_W,
            WINDOW_CANVAS_H,
            None,
            None,
            hinstance,
            None,
        )
        .expect("CreateWindowExW notch failed");

        let dpi = GetDpiForWindow(notch_hwnd).max(96) as f32;
        let dpi_scale = dpi / 96.0;
        let phys_w = ((WINDOW_CANVAS_W as f32) * dpi_scale).round() as i32;
        let phys_h = ((WINDOW_CANVAS_H as f32) * dpi_scale).round() as i32;
        let notch_x = mon.left + (mon_w - phys_w) / 2;
        let _ = SetWindowPos(
            notch_hwnd,
            HWND_TOPMOST,
            notch_x,
            mon.top,
            phys_w,
            phys_h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );

        let notch_renderer = D2DRenderer::new(notch_hwnd, phys_w as u32, phys_h as u32, dpi)
            .expect("Failed to initialize Direct2D/DirectComposition renderer");

        let mut host = Box::new(AppHost {
            notch_hwnd,
            settings_hwnd: HWND::default(),
            dimmer_hwnd: HWND::default(),
            float_lyrics_hwnd: HWND::default(),
            ambilight_hwnd: HWND::default(),
            teleprompter_hwnd: HWND::default(),
            osd_hwnd: HWND::default(),
            notch_renderer,
            settings_renderer: None,
            float_lyrics_renderer: None,
            ambilight_renderer: None,
            teleprompter_renderer: None,
            osd_renderer: None,
            shake_last_x: 0,
            shake_last_dir: 0,
            shake_score: 0.0,
            notch_backdrop: None,
            live_lens_bmp: None,
            last_lens_capture: Instant::now() - std::time::Duration::from_secs(5),
            wda_excluded: false,
            settings_backdrop: None,
            app: NotchApp::new(),
            settings: SettingsView::new(),
            tray: Some(TrayIcon::install(notch_hwnd)),
            dpi,
            dpi_scale,
            last_frame: Instant::now(),
            fast_timer: false,
            was_expanded: false,
            tracking_mouse: false,
            last_rgn_w: 0,
            last_rgn_h: 0,
            active_monitor: mon,
            click_through: false,
        });

        let host_ptr = &mut *host as *mut AppHost as isize;
        SetWindowLongPtrW(notch_hwnd, GWLP_USERDATA, host_ptr);
        host.app.volume_monitor.set_notify_hwnd(notch_hwnd);
        // Apply saved NotchPosition (Left / Center / Right) right on startup
        if host.app.config.notch_position != crate::config::NotchPosition::Center {
            let target_mon = host.active_monitor;
            host.relocate_notch_to_monitor(target_mon);
        }

        register_global_hotkeys(notch_hwnd);
        register_clipboard_listener(notch_hwnd);

        host.rebuild_backdrops();

        #[cfg(debug_assertions)]
        if let Some(out_dir) = preview_dir {
            render_visual_qa_previews(&mut host, &out_dir);
            host.close_settings_window();
            OleUninitialize();
            return;
        }
        let _ = preview_dir;

        host.update_notch_hit_region();
        host.render_notch();
        let _ = ShowWindow(notch_hwnd, SW_SHOWNOACTIVATE);

        SetTimer(notch_hwnd, TIMER_FRAME, 50, None);
        SetTimer(notch_hwnd, TIMER_STARTUP_TRIM, 3500, None);

        trim_working_set();

        // Hybrid message loop:
        // - Zero-CPU GetMessageW sleep while idle
        // - Native hardware VSync-locked PeekMessageW loop (60/120/144/165Hz) while animating!
        let mut msg = MSG::default();
        let mut was_vsync = false;
        'main_loop: loop {
            if host.needs_vsync_loop() {
                if !was_vsync {
                    was_vsync = true;
                    host.last_frame = Instant::now() - std::time::Duration::from_millis(8);
                }
                while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_QUIT {
                        break 'main_loop;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                    if host.app.pending_open_settings {
                        host.open_settings_window();
                    }
                }
                host.on_vsync_frame();
            } else {
                was_vsync = false;
                if !GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
                    break 'main_loop;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
                if host.app.pending_open_settings {
                    host.open_settings_window();
                }
            }
        }

        crate::system::audio::set_keep_awake(false);
        unregister_global_hotkeys(notch_hwnd);
        unregister_clipboard_listener(notch_hwnd);
        host.tray = None;
        host.sync_extra_dimmer_window(false);
        host.sync_floating_lyrics_window(false);
        host.close_settings_window();
        OleUninitialize();
    }
}

impl AppHost {
    fn rebuild_backdrops(&mut self) {
        self.app.wallpaper_accent = extract_wallpaper_accent();
        self.rebuild_notch_backdrop();

        // Settings window backdrop (if open)
        if !self.settings_hwnd.0.is_null() {
            self.refresh_settings_backdrop();
        }
    }

    fn notch_win_left(&self) -> i32 {
        let mon = self.active_monitor;
        let mon_w = (mon.right - mon.left).max(1);
        let phys_w = ((WINDOW_CANVAS_W as f32) * self.dpi_scale).round() as i32;
        let margin = (20.0 * self.dpi_scale).round() as i32;
        match self.app.config.notch_position {
            crate::config::NotchPosition::Left => (mon.left + margin).min(mon.right - phys_w),
            crate::config::NotchPosition::Center => mon.left + (mon_w - phys_w) / 2,
            crate::config::NotchPosition::Right => (mon.right - phys_w - margin).max(mon.left),
        }
    }

    fn rebuild_notch_backdrop(&mut self) {
        let mon = self.active_monitor;
        let mon_w = (mon.right - mon.left).max(1) as u32;
        let mon_h = (mon.bottom - mon.top).max(1) as u32;
        let phys_w = ((WINDOW_CANVAS_W as f32) * self.dpi_scale).round() as u32;
        let phys_h = ((WINDOW_CANVAS_H as f32) * self.dpi_scale).round() as u32;
        let nx = self.notch_win_left() - mon.left;
        self.notch_backdrop = build_blurred_wallpaper_region(mon_w, mon_h, nx, 0, phys_w, phys_h)
            .and_then(|(w, h, px)| self.notch_renderer.create_bitmap_from_pbgra(w, h, &px));
    }

    fn relocate_notch_to_monitor(&mut self, mon: RECT) {
        self.active_monitor = mon;
        self.app.pending_notch_relocate = false;
        let phys_w = ((WINDOW_CANVAS_W as f32) * self.dpi_scale).round() as i32;
        let phys_h = ((WINDOW_CANVAS_H as f32) * self.dpi_scale).round() as i32;
        let nx = self.notch_win_left();
        unsafe {
            let _ = SetWindowPos(
                self.notch_hwnd,
                HWND_TOPMOST,
                nx,
                mon.top,
                phys_w,
                phys_h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        let new_dpi = unsafe { GetDpiForWindow(self.notch_hwnd).max(96) as f32 };
        if (new_dpi - self.dpi).abs() > 0.5 {
            self.dpi = new_dpi;
            self.dpi_scale = new_dpi / 96.0;
            let n_phys_w = ((WINDOW_CANVAS_W as f32) * self.dpi_scale).round() as i32;
            let n_phys_h = ((WINDOW_CANVAS_H as f32) * self.dpi_scale).round() as i32;
            let n_nx = self.notch_win_left();
            unsafe {
                let _ = SetWindowPos(
                    self.notch_hwnd,
                    HWND_TOPMOST,
                    n_nx,
                    mon.top,
                    n_phys_w,
                    n_phys_h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
            self.recreate_renderers();
        } else {
            self.rebuild_notch_backdrop();
        }
        if !self.dimmer_hwnd.0.is_null() {
            unsafe {
                let _ = SetWindowPos(
                    self.dimmer_hwnd,
                    HWND_TOPMOST,
                    mon.left,
                    mon.top,
                    mon.right - mon.left,
                    mon.bottom - mon.top,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
        if !self.float_lyrics_hwnd.0.is_null() {
            let fw = ((FLOAT_LYRICS_W as f32) * self.dpi_scale).round() as i32;
            let fh = ((FLOAT_LYRICS_H as f32) * self.dpi_scale).round() as i32;
            let fx = mon.left + ((mon.right - mon.left) - fw) / 2;
            let fy = mon.bottom - fh - (76.0 * self.dpi_scale).round() as i32;
            unsafe {
                let _ = SetWindowPos(
                    self.float_lyrics_hwnd,
                    HWND_TOPMOST,
                    fx,
                    fy,
                    fw,
                    fh,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
        self.last_rgn_w = 0;
        self.last_rgn_h = 0;
        self.update_notch_hit_region();
        self.render_notch();
    }

    fn sync_extra_dimmer_window(&mut self, enable: bool) {
        unsafe {
            if enable {
                if self.dimmer_hwnd.0.is_null() {
                    let hinstance = GetModuleHandleW(None).unwrap_or_default();
                    let cls = wide(DIMMER_CLASS);
                    let mon = self.active_monitor;
                    if let Ok(hwnd) = CreateWindowExW(
                        WS_EX_LAYERED
                            | WS_EX_TRANSPARENT
                            | WS_EX_TOPMOST
                            | WS_EX_TOOLWINDOW
                            | WS_EX_NOACTIVATE,
                        PCWSTR(cls.as_ptr()),
                        PCWSTR(wide("XureDimmer").as_ptr()),
                        WS_POPUP,
                        mon.left,
                        mon.top,
                        mon.right - mon.left,
                        mon.bottom - mon.top,
                        None,
                        None,
                        hinstance,
                        None,
                    ) {
                        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 108, LWA_ALPHA);
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                        // Keep Notch above dimmer
                        let _ = SetWindowPos(
                            self.notch_hwnd,
                            HWND_TOPMOST,
                            0,
                            0,
                            0,
                            0,
                            windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE
                                | windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE
                                | SWP_NOACTIVATE,
                        );
                        self.dimmer_hwnd = hwnd;
                    }
                }
            } else if !self.dimmer_hwnd.0.is_null() {
                let _ = DestroyWindow(self.dimmer_hwnd);
                self.dimmer_hwnd = HWND::default();
            }
        }
    }

    fn sync_floating_lyrics_window(&mut self, enable: bool) {
        unsafe {
            if enable {
                if self.float_lyrics_hwnd.0.is_null() {
                    let hinstance = GetModuleHandleW(None).unwrap_or_default();
                    let cls = wide(FLOAT_LYRICS_CLASS);
                    let mon = self.active_monitor;
                    let fw = ((FLOAT_LYRICS_W as f32) * self.dpi_scale).round() as i32;
                    let fh = ((FLOAT_LYRICS_H as f32) * self.dpi_scale).round() as i32;
                    let fx = mon.left + ((mon.right - mon.left) - fw) / 2;
                    let fy = mon.bottom - fh - (76.0 * self.dpi_scale).round() as i32;
                    if let Ok(hwnd) = CreateWindowExW(
                        WS_EX_TOPMOST
                            | WS_EX_TOOLWINDOW
                            | WS_EX_NOREDIRECTIONBITMAP
                            | WS_EX_NOACTIVATE,
                        PCWSTR(cls.as_ptr()),
                        PCWSTR(wide("XureLyrics").as_ptr()),
                        WS_POPUP,
                        fx,
                        fy,
                        fw,
                        fh,
                        None,
                        None,
                        hinstance,
                        None,
                    ) {
                        // 100% OS click-through region so floating desktop lyrics never block games/apps
                        let rgn = CreateRectRgn(0, 0, 0, 0);
                        let _ = SetWindowRgn(hwnd, rgn, false);
                        self.float_lyrics_renderer = self
                            .notch_renderer
                            .new_shared(hwnd, fw as u32, fh as u32, self.dpi)
                            .ok();
                        self.float_lyrics_hwnd = hwnd;
                        self.render_floating_lyrics();
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    }
                }
            } else if !self.float_lyrics_hwnd.0.is_null() {
                self.float_lyrics_renderer = None;
                let _ = DestroyWindow(self.float_lyrics_hwnd);
                self.float_lyrics_hwnd = HWND::default();
            }
        }
    }

    fn render_floating_lyrics(&mut self) {
        let Some(ref fr) = self.float_lyrics_renderer else { return };
        let pal = Palette::for_theme(
            self.app.config.theme,
            self.app.config.accent,
            self.app.wallpaper_accent,
        );
        fr.begin_frame();
        let w = FLOAT_LYRICS_W as f32;
        let h = FLOAT_LYRICS_H as f32;
        fr.fill_rounded_rect(4.0, 4.0, w - 8.0, h - 8.0, 22.0, rgba(10, 12, 18, 0.82));
        fr.stroke_rounded_rect(4.5, 4.5, w - 9.0, h - 9.0, 22.0, 1.1, pal.accent_soft);

        let pos_ms = self.app.effective_lyrics_pos_ms();
        let win = self.app.lyrics_track.window_karaoke(pos_ms, self.app.media_snap.duration_ms);
        let curr_line = win.cur;
        let progress = win.line_progress;
        let text = if !curr_line.is_empty() {
            curr_line
        } else if self.app.media_snap.has_session && !self.app.media_snap.title.is_empty() {
            &self.app.media_snap.title
        } else if self.app.s().id {
            "Menunggu lagu atau lirik sinkron..."
        } else {
            "Waiting for track or synced lyrics..."
        };
        if !curr_line.is_empty() {
            fr.draw_karaoke_text(
                text,
                22.0,
                4.0,
                w - 44.0,
                h - 8.0,
                16.0,
                FontWeight::Bold,
                TextAlign::Center,
                false,
                progress,
                rgba(255, 255, 255, 0.98),
                pal.accent,
                rgba(210, 218, 236, 0.42),
            );
        } else {
            fr.draw_text(
                text,
                22.0,
                4.0,
                w - 44.0,
                h - 8.0,
                14.0,
                FontWeight::SemiBold,
                TextAlign::Center,
                false,
                rgba(235, 240, 252, 0.85),
            );
        }
        let _ = fr.end_frame_synced(false);
    }

    /// Guaranteed OS-level cross-process click-through for DirectComposition windows via empty SetWindowRgn(0,0,0,0)!
    fn set_notch_click_through(&mut self, enable: bool) {
        if self.click_through == enable {
            return;
        }
        self.click_through = enable;
        self.last_rgn_w = -1;
        self.last_rgn_h = -1;
        if enable {
            unsafe {
                let rgn = CreateRectRgn(0, 0, 0, 0);
                let _ = SetWindowRgn(self.notch_hwnd, rgn, false);
            }
        } else {
            self.update_notch_hit_region();
        }
    }

    fn refresh_settings_backdrop(&mut self) {
        let Some(ref sr) = self.settings_renderer else { return };
        let mon = primary_monitor_rect();
        let mon_w = (mon.right - mon.left).max(1) as u32;
        let mon_h = (mon.bottom - mon.top).max(1) as u32;
        let mut rc = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.settings_hwnd, &mut rc);
        }
        let sw = (rc.right - rc.left).max(2) as u32;
        let sh = (rc.bottom - rc.top).max(2) as u32;
        self.settings_backdrop =
            build_blurred_wallpaper_region(mon_w, mon_h, rc.left - mon.left, rc.top - mon.top, sw, sh)
                .and_then(|(w, h, px)| sr.create_bitmap_from_pbgra(w, h, &px));
    }

    fn recreate_renderers(&mut self) {
        let phys_w = ((WINDOW_CANVAS_W as f32) * self.dpi_scale).round() as u32;
        let phys_h = ((WINDOW_CANVAS_H as f32) * self.dpi_scale).round() as u32;
        self.notch_backdrop = None;
        self.settings_backdrop = None;
        self.settings_renderer = None;
        self.float_lyrics_renderer = None;
        self.app.invalidate_gpu_caches();
        if let Ok(nr) = D2DRenderer::new(self.notch_hwnd, phys_w, phys_h, self.dpi) {
            self.notch_renderer = nr;
            if !self.settings_hwnd.0.is_null() {
                let sw = ((SETTINGS_W as f32) * self.dpi_scale).round() as u32;
                let sh = ((SETTINGS_H as f32) * self.dpi_scale).round() as u32;
                self.settings_renderer = self
                    .notch_renderer
                    .new_shared(self.settings_hwnd, sw, sh, self.dpi)
                    .ok();
            }
            if !self.float_lyrics_hwnd.0.is_null() {
                let fw = ((FLOAT_LYRICS_W as f32) * self.dpi_scale).round() as u32;
                let fh = ((FLOAT_LYRICS_H as f32) * self.dpi_scale).round() as u32;
                self.float_lyrics_renderer = self
                    .notch_renderer
                    .new_shared(self.float_lyrics_hwnd, fw, fh, self.dpi)
                    .ok();
            }
            self.rebuild_backdrops();
        }
    }

    fn render_notch(&mut self) {
        self.render_notch_synced(false);
    }

    /// `#12` Click-through feathered top-edge Mini Ambilight glow strip driven by `album_mesh`.
    fn sync_ambilight_window(&mut self) {
        let want = self.app.config.appearance.ambilight_enabled
            && !self.app.hidden_fullscreen
            && (!self.app.config.appearance.ambilight_music_only
                || (self.app.media_snap.has_session && self.app.media_snap.is_playing));
        unsafe {
            if want {
                let mon = self.active_monitor;
                let mw = (mon.right - mon.left).max(100);
                let mh = ((self.app.config.appearance.ambilight_height * self.dpi_scale).round() as i32).max(12);
                if self.ambilight_hwnd.0.is_null() {
                    let hinstance = GetModuleHandleW(None).unwrap_or_default();
                    let cls = wide(AMBILIGHT_CLASS);
                    if let Ok(hwnd) = CreateWindowExW(
                        WS_EX_TOPMOST
                            | WS_EX_TOOLWINDOW
                            | WS_EX_NOREDIRECTIONBITMAP
                            | WS_EX_NOACTIVATE,
                        PCWSTR(cls.as_ptr()),
                        PCWSTR(wide("XureAmbilight").as_ptr()),
                        WS_POPUP,
                        mon.left,
                        mon.top,
                        mw,
                        mh,
                        None,
                        None,
                        hinstance,
                        None,
                    ) {
                        let rgn = CreateRectRgn(0, 0, 0, 0);
                        let _ = SetWindowRgn(hwnd, rgn, false);
                        self.ambilight_renderer = self
                            .notch_renderer
                            .new_shared(hwnd, mw as u32, mh as u32, self.dpi)
                            .ok();
                        self.ambilight_hwnd = hwnd;
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    }
                }
            } else if !self.ambilight_hwnd.0.is_null() {
                self.ambilight_renderer = None;
                let _ = DestroyWindow(self.ambilight_hwnd);
                self.ambilight_hwnd = HWND::default();
            }
        }
    }

    fn render_ambilight(&mut self) {
        let Some(ref ar) = self.ambilight_renderer else { return };
        let mon = self.active_monitor;
        let w = ((mon.right - mon.left) as f32) / self.dpi_scale;
        let h = self.app.config.appearance.ambilight_height.clamp(10.0, 64.0);
        let op = self.app.config.appearance.ambilight_opacity.clamp(0.08, 0.80);
        let pal = Palette::for_theme(self.app.config.theme, self.app.config.accent, self.app.wallpaper_accent);
        let [c0, c1, c2] = self.app.album_mesh.unwrap_or([pal.accent, pal.accent, pal.accent]);
        ar.begin_frame();
        ar.draw_ambient_glow(w * 0.25, 0.0, w * 0.34, h, c0, op);
        ar.draw_ambient_glow(w * 0.50, 0.0, w * 0.30, h * 0.92, c1, op * 0.85);
        ar.draw_ambient_glow(w * 0.75, 0.0, w * 0.34, h, c2, op);
        ar.end_frame();
    }

    /// `#27` Ultra-slim click-through Notch Teleprompter floating directly underneath the top camera/notch.
    fn sync_teleprompter_window(&mut self) {
        let want = self.app.teleprompter_open && !self.app.hidden_fullscreen;
        unsafe {
            if want {
                if self.teleprompter_hwnd.0.is_null() {
                    let hinstance = GetModuleHandleW(None).unwrap_or_default();
                    let cls = wide(TELEPROMPTER_CLASS);
                    let mon = self.active_monitor;
                    let tw = ((TELEPROMPTER_W as f32) * self.dpi_scale).round() as i32;
                    let th = ((TELEPROMPTER_H as f32) * self.dpi_scale).round() as i32;
                    let tx = mon.left + ((mon.right - mon.left) - tw) / 2;
                    let ty = mon.top + (44.0 * self.dpi_scale).round() as i32;
                    if let Ok(hwnd) = CreateWindowExW(
                        WS_EX_TOPMOST
                            | WS_EX_TOOLWINDOW
                            | WS_EX_NOREDIRECTIONBITMAP
                            | WS_EX_NOACTIVATE,
                        PCWSTR(cls.as_ptr()),
                        PCWSTR(wide("XureTeleprompter").as_ptr()),
                        WS_POPUP,
                        tx,
                        ty,
                        tw,
                        th,
                        None,
                        None,
                        hinstance,
                        None,
                    ) {
                        let rgn = CreateRectRgn(0, 0, 0, 0);
                        let _ = SetWindowRgn(hwnd, rgn, false);
                        self.teleprompter_renderer = self
                            .notch_renderer
                            .new_shared(hwnd, tw as u32, th as u32, self.dpi)
                            .ok();
                        self.teleprompter_hwnd = hwnd;
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    }
                }
            } else if !self.teleprompter_hwnd.0.is_null() {
                self.teleprompter_renderer = None;
                let _ = DestroyWindow(self.teleprompter_hwnd);
                self.teleprompter_hwnd = HWND::default();
            }
        }
    }

    fn render_teleprompter(&mut self) {
        let Some(ref tr) = self.teleprompter_renderer else { return };
        let w = TELEPROMPTER_W as f32;
        let h = TELEPROMPTER_H as f32;
        let op = self.app.config.live.teleprompter_opacity.clamp(0.35, 0.98);
        let fsz = self.app.config.live.teleprompter_font_size.clamp(12.0, 26.0);
        let script = self.app.current_teleprompter_script();
        tr.begin_frame();
        tr.fill_rounded_rect(4.0, 4.0, w - 8.0, h - 8.0, 14.0, rgba(8, 10, 16, op));
        tr.stroke_rounded_rect(4.5, 4.5, w - 9.0, h - 9.0, 14.0, 1.0, rgba(255, 255, 255, 0.22));
        tr.push_clip(14.0, 10.0, w - 28.0, h - 20.0);
        if self.app.config.live.teleprompter_mirror {
            tr.set_transform_scale_offset(w * 0.5, h * 0.5, -1.0, 1.0, 0.0, 0.0);
        }
        let max_scroll = (script.len() as f32 * (fsz * 0.48)).max(120.0);
        let y_off = 32.0 - (self.app.teleprompter_scroll % max_scroll);
        tr.draw_text(
            &script,
            18.0,
            y_off,
            w - 36.0,
            max_scroll + h,
            fsz,
            crate::render::FontWeight::SemiBold,
            crate::render::TextAlign::Center,
            true,
            rgba(250, 252, 255, 0.98),
        );
        tr.reset_transform();
        tr.pop_clip();
        // Subtle eye-line focus marker dot at top center closest to webcam lens
        tr.fill_circle(w * 0.5, 10.0, 2.5, rgba(52, 224, 148, 0.90));
        tr.end_frame();
    }

    /// `#31` Opt-in floating Keystroke Presenter HUD capsule (click-through, destroyed when idle/OFF).
    fn sync_keystroke_osd_window(&mut self) {
        let want = self.app.config.tools.keystroke_osd_enabled
            && self.app.last_osd_token.is_some()
            && !self.app.privacy_masked;
        unsafe {
            if want {
                let mon = self.active_monitor;
                let ow = ((OSD_W as f32) * self.dpi_scale).round() as i32;
                let oh = ((OSD_H as f32) * self.dpi_scale).round() as i32;
                let ox = mon.left + ((mon.right - mon.left) - ow) / 2;
                let oy = match self.app.config.tools.keystroke_osd_pos {
                    crate::theme::OsdPosition::UnderNotch => mon.top + (50.0 * self.dpi_scale).round() as i32,
                    crate::theme::OsdPosition::Bottom => mon.bottom - oh - (72.0 * self.dpi_scale).round() as i32,
                };
                if self.osd_hwnd.0.is_null() {
                    let hinstance = GetModuleHandleW(None).unwrap_or_default();
                    let cls = wide(OSD_CLASS);
                    if let Ok(hwnd) = CreateWindowExW(
                        WS_EX_TOPMOST
                            | WS_EX_TOOLWINDOW
                            | WS_EX_NOREDIRECTIONBITMAP
                            | WS_EX_NOACTIVATE,
                        PCWSTR(cls.as_ptr()),
                        PCWSTR(wide("XureOSD").as_ptr()),
                        WS_POPUP,
                        ox,
                        oy,
                        ow,
                        oh,
                        None,
                        None,
                        hinstance,
                        None,
                    ) {
                        let rgn = CreateRectRgn(0, 0, 0, 0);
                        let _ = SetWindowRgn(hwnd, rgn, false);
                        self.osd_renderer = self
                            .notch_renderer
                            .new_shared(hwnd, ow as u32, oh as u32, self.dpi)
                            .ok();
                        self.osd_hwnd = hwnd;
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    }
                } else {
                    let _ = SetWindowPos(self.osd_hwnd, HWND_TOPMOST, ox, oy, ow, oh, SWP_NOACTIVATE);
                }
            } else if !self.osd_hwnd.0.is_null() {
                self.osd_renderer = None;
                let _ = DestroyWindow(self.osd_hwnd);
                self.osd_hwnd = HWND::default();
            }
        }
    }

    fn render_keystroke_osd(&mut self) {
        let Some(ref or) = self.osd_renderer else { return };
        let Some(ref tok) = self.app.last_osd_token else { return };
        let w = OSD_W as f32;
        let h = OSD_H as f32;
        let fsz = self.app.config.tools.keystroke_osd_font.clamp(11.0, 22.0);
        or.begin_frame();
        or.fill_rounded_rect(4.0, 4.0, w - 8.0, h - 8.0, 14.0, rgba(10, 14, 22, 0.88));
        or.stroke_rounded_rect(4.5, 4.5, w - 9.0, h - 9.0, 14.0, 1.1, rgba(64, 156, 255, 0.72));
        or.draw_text(
            tok,
            12.0,
            4.0,
            w - 24.0,
            h - 8.0,
            fsz,
            crate::render::FontWeight::Bold,
            crate::render::TextAlign::Center,
            false,
            rgba(250, 252, 255, 0.98),
        );
        or.end_frame();
    }

    /// `#7` Updates opt-in Live Refraction backdrop (excludes Xure from capture + DRM fallback).
    fn refresh_live_lensing_if_needed(&mut self) {
        let want = self.app.config.appearance.backdrop_mode == crate::theme::BackdropMode::LiveRefraction
            && !self.app.hidden_fullscreen
            && !self.app.perf_throttled;
        unsafe {
            if want != self.wda_excluded {
                self.wda_excluded = want;
                let aff = if want {
                    windows::Win32::UI::WindowsAndMessaging::WDA_EXCLUDEFROMCAPTURE
                } else {
                    windows::Win32::UI::WindowsAndMessaging::WDA_NONE
                };
                let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowDisplayAffinity(self.notch_hwnd, aff);
            }
        }
        if !want {
            self.live_lens_bmp = None;
            self.app.live_lensing_fallback = false;
            return;
        }
        let fps = self.app.config.appearance.refraction_fps.clamp(15, 60);
        let min_ms = (1000 / fps) as u128;
        if self.last_lens_capture.elapsed().as_millis() < min_ms {
            return;
        }
        self.last_lens_capture = Instant::now();
        let mon = self.active_monitor;
        let wx = self.notch_win_left();
        let pw = ((WINDOW_CANVAS_W as f32) * self.dpi_scale).round() as i32;
        let ph = ((WINDOW_CANVAS_H as f32) * self.dpi_scale).round() as i32;
        if let Some((cw, ch, buf)) = crate::system::backdrop::capture_screen_region_pbgra(wx, mon.top, pw, ph) {
            if let Some(raw_bmp) = self.notch_renderer.create_bitmap_from_pbgra(cw, ch, &buf) {
                if let Some(lensed) = self.notch_renderer.build_lensing_backdrop_bitmap(
                    &raw_bmp,
                    cw,
                    ch,
                    self.app.config.appearance.refraction_strength,
                    self.app.config.appearance.chromatic_dispersion,
                ) {
                    self.live_lens_bmp = Some(lensed);
                    self.app.live_lensing_fallback = false;
                    return;
                }
            }
        }
        self.live_lens_bmp = None;
        self.app.live_lensing_fallback = true;
    }

    fn render_notch_synced(&mut self, vsync: bool) {
        self.refresh_live_lensing_if_needed();
        let bg = if self.app.config.appearance.backdrop_mode == crate::theme::BackdropMode::Solid
            || !self.app.config.theme.uses_wallpaper_blur()
        {
            None
        } else if self.app.config.appearance.backdrop_mode == crate::theme::BackdropMode::LiveRefraction {
            self.live_lens_bmp.as_ref().or(self.notch_backdrop.as_ref())
        } else {
            self.notch_backdrop.as_ref()
        };
        if self.app.render(&self.notch_renderer, bg, vsync) {
            self.recreate_renderers();
            let _ = self.app.render(&self.notch_renderer, self.notch_backdrop.as_ref(), false);
        }
    }

    fn render_settings(&mut self) {
        if let Some(ref sr) = self.settings_renderer {
            self.settings.render(sr, &self.app, self.settings_backdrop.as_ref());
        }
    }

    fn open_settings_window(&mut self) {
        self.app.pending_open_settings = false;
        unsafe {
            if !self.settings_hwnd.0.is_null() {
                let _ = ShowWindow(self.settings_hwnd, SW_SHOW);
                let _ = SetForegroundWindow(self.settings_hwnd);
                self.render_settings();
                return;
            }
            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            let cls = wide(SETTINGS_CLASS);
            let mon = primary_monitor_rect();
            let sw = ((SETTINGS_W as f32) * self.dpi_scale).round() as i32;
            let sh = ((SETTINGS_H as f32) * self.dpi_scale).round() as i32;
            let sx = mon.left + ((mon.right - mon.left) - sw) / 2;
            let sy = mon.top + ((mon.bottom - mon.top) - sh) / 2;

            if let Ok(hwnd) = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP,
                PCWSTR(cls.as_ptr()),
                PCWSTR(wide(self.app.s().settings_window_title()).as_ptr()),
                WS_POPUP,
                sx,
                sy,
                sw,
                sh,
                None,
                None,
                hinstance,
                None,
            ) {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, self as *mut AppHost as isize);
                self.settings_renderer = self
                    .notch_renderer
                    .new_shared(hwnd, sw as u32, sh as u32, self.dpi)
                    .ok();
                self.settings_hwnd = hwnd;
                self.settings.close_requested = false;
                self.settings.quit_requested = false;
                self.refresh_settings_backdrop();
                self.render_settings();
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
        }
    }

    fn close_settings_window(&mut self) {
        unsafe {
            self.settings_backdrop = None;
            self.settings_renderer = None;
            if !self.settings_hwnd.0.is_null() {
                let _ = DestroyWindow(self.settings_hwnd);
                self.settings_hwnd = HWND::default();
            }
        }
        trim_working_set();
    }

    /// Target-based hit region: expands immediately BEFORE spring motion, shrinks ONLY AFTER settling!
    /// Eliminates synchronous DWM SetWindowRgn kernel stalls mid-animation for silky 60–165Hz motion.
    fn update_notch_hit_region(&mut self) {
        if self.app.hidden_fullscreen || self.click_through {
            if self.last_rgn_w != 0 || self.last_rgn_h != 0 {
                unsafe {
                    let rgn = CreateRectRgn(0, 0, 0, 0);
                    let _ = SetWindowRgn(self.notch_hwnd, rgn, false);
                }
                self.last_rgn_w = 0;
                self.last_rgn_h = 0;
            }
            return;
        }
        // Compute target envelope so the spring morphs completely inside without touching SetWindowRgn mid-flight
        let tw = self.app.width_spring.target.max(self.app.width_spring.value);
        let th = self.app.height_spring.target.max(self.app.height_spring.value);
        let split_extra = if self.app.split_bubble_spring.target > 0.01
            || self.app.split_bubble_spring.value > 0.01
        {
            88.0
        } else {
            0.0
        };
        let top_off = self.app.config.notch_style.top_offset(
            self.app.config.auto_hide_strip && !self.app.strip_revealed,
        );
        let tx = ((WINDOW_CANVAS_W as f32) - tw) * 0.5;
        let pad_x = 28.0;
        let pad_bot = 24.0 + top_off;
        let x0 = ((tx - pad_x).max(0.0) * self.dpi_scale).floor() as i32;
        let x1 = ((tx + tw + split_extra + pad_x).min(WINDOW_CANVAS_W as f32) * self.dpi_scale).ceil() as i32;
        let y1 = ((th + pad_bot).min(WINDOW_CANVAS_H as f32) * self.dpi_scale).ceil() as i32;
        let w = x1 - x0;

        // Only shrink region once morphing has completely settled; expand immediately!
        let shrinking = w < self.last_rgn_w || y1 < self.last_rgn_h;
        if shrinking && self.app.is_morphing() {
            return;
        }
        if (w - self.last_rgn_w).abs() < 4 && (y1 - self.last_rgn_h).abs() < 4 {
            return;
        }
        self.last_rgn_w = w;
        self.last_rgn_h = y1;
        unsafe {
            let rgn = CreateRectRgn(x0, 0, x1, y1);
            let _ = SetWindowRgn(self.notch_hwnd, rgn, false);
        }
    }

    fn set_timer_cadence(&mut self, _fast: bool) {
        // VSync loop handles fast frames directly; TIMER_FRAME stays low-power 120ms for idle wakeup.
        let _ = self.fast_timer;
    }

    fn needs_vsync_loop(&self) -> bool {
        self.app.needs_vsync_frames()
            || (!self.settings_hwnd.0.is_null() && self.settings.is_animating())
    }

    fn on_vsync_frame(&mut self) {
        self.step_frame(true);
    }

    fn on_tick(&mut self) {
        self.step_frame(false);
    }

    fn step_frame(&mut self, allow_vsync: bool) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = now;

        self.app.idle_secs = idle_seconds();
        let should_hide = self.app.config.fullscreen_auto_hide
            && !self.app.expanded
            && is_fullscreen_app_active(self.notch_hwnd, self.active_monitor);
        if should_hide != self.app.hidden_fullscreen {
            self.app.hidden_fullscreen = should_hide;
            self.update_notch_hit_region();
            self.render_notch();
        }

        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        if !self.app.expanded {
            if self.app.config.follow_active_monitor {
                let cur_mon = monitor_rect_at_point(pt);
                if !rects_equal(cur_mon, self.active_monitor) {
                    self.relocate_notch_to_monitor(cur_mon);
                }
            } else {
                let prim = primary_monitor_rect();
                if !rects_equal(prim, self.active_monitor) {
                    self.relocate_notch_to_monitor(prim);
                }
            }
        }
        if self.app.pending_notch_relocate {
            let mon = self.active_monitor;
            self.relocate_notch_to_monitor(mon);
        }
        let mon = self.active_monitor;
        let win_left = self.notch_win_left();
        let lx_cur = (pt.x - win_left) as f32 / self.dpi_scale;
        let ly_cur = (pt.y - mon.top) as f32 / self.dpi_scale;

        // Ghost Click-Through Mode: Hold Alt OR 5s Right-Click Dodge -> translucent & 100% click-through to Chrome tabs!
        let alt_held = unsafe { (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0 };
        let dodge_active = self.app.dodge_until.map(|u| Instant::now() < u).unwrap_or(false);
        if !dodge_active && self.app.dodge_until.is_some() {
            self.app.dodge_until = None;
        }
        let want_ghost = !self.app.expanded && (alt_held || dodge_active);
        let mut extra_dirty = false;
        if want_ghost != self.app.ghost_mode {
            self.app.ghost_mode = want_ghost;
            self.set_notch_click_through(want_ghost);
            if want_ghost {
                self.app.hover_since = None;
            } else {
                // 450ms grace period after releasing Alt/Dodge so cursor over a Chrome tab doesn't pop Notch open!
                self.app.hover_since = None;
                self.app.ghost_cooldown_until = Some(Instant::now() + std::time::Duration::from_millis(450));
            }
            extra_dirty = true;
        }

        // Idle Auto-Hide Thin Line: shrinks to a 4.5px top-edge hairline after 3.5s idle,
        // and wakes up immediately when cursor touches the top edge or live activity is running!
        if self.app.config.auto_hide_strip && !self.app.expanded {
            let pill = self.app.current_pill_rect();
            let in_strip_x = lx_cur >= (pill.x - 24.0) && lx_cur <= (pill.x + pill.w + 24.0);
            let cursor_touching = if self.app.strip_revealed {
                in_strip_x && ly_cur <= pill.y + pill.h + 12.0 && !want_ghost
            } else {
                in_strip_x && ly_cur <= 6.0 && !want_ghost
            };
            if cursor_touching || self.app.has_live_activity() {
                if cursor_touching {
                    self.app.last_active_at = Instant::now();
                }
                if !self.app.strip_revealed {
                    self.app.strip_revealed = true;
                    self.app.sync_targets();
                    extra_dirty = true;
                }
            } else if self.app.strip_revealed
                && self.app.hover_since.is_none()
                && self.app.last_active_at.elapsed().as_secs_f32() >= 3.5
            {
                self.app.strip_revealed = false;
                self.app.sync_targets();
                extra_dirty = true;
            }
        } else if self.app.strip_revealed {
            self.app.strip_revealed = false;
        }

        if self.app.expanded
            && self.app.opened_via_hover
            && !self.app.pinned
            && self.app.active_input == crate::ui::notch::ActiveInput::None
        {
            let pill = self.app.current_pill_rect();
            let margin = 38.0;
            if lx_cur < pill.x - margin || lx_cur > pill.x + pill.w + margin || ly_cur > pill.y + pill.h + margin {
                self.app.set_expanded(false);
            }
        }

        let anchor_screen = if self.app.expanded {
            let pill = self.app.current_pill_rect();
            (
                win_left as f32 + (pill.x + 32.0) * self.dpi_scale,
                mon.top as f32 + 24.0 * self.dpi_scale,
            )
        } else {
            (
                win_left as f32 + (WINDOW_CANVAS_W as f32 * 0.5) * self.dpi_scale,
                mon.top as f32 + 18.0 * self.dpi_scale,
            )
        };

        let notch_dirty = self.app.update(dt, self.notch_hwnd, (pt.x, pt.y), anchor_screen) || extra_dirty;

        let lang = self.app.config.language;
        if self.app.pending_launch_ocr {
            self.app.pending_launch_ocr = false;
            spawn_overlay(OverlayMode::Ocr, lang, self.notch_hwnd, self.app.bg_tx.clone());
        }
        if self.app.pending_launch_snip {
            self.app.pending_launch_snip = false;
            spawn_overlay(OverlayMode::Snip, lang, self.notch_hwnd, self.app.bg_tx.clone());
        }
        if self.app.pending_launch_color {
            self.app.pending_launch_color = false;
            crate::ui::overlay::set_loupe_prefs(
                self.app.config.tools.loupe_wcag_enabled,
                self.app.config.tools.loupe_harmony_mode,
            );
            spawn_overlay(OverlayMode::ColorPicker, lang, self.notch_hwnd, self.app.bg_tx.clone());
        }
        if self.app.pending_open_settings {
            self.open_settings_window();
        }
        self.sync_extra_dimmer_window(self.app.extra_dimmer);
        self.sync_floating_lyrics_window(self.app.floating_lyrics);
        if self.app.floating_lyrics && (notch_dirty || self.app.media_snap.is_playing) {
            self.render_floating_lyrics();
        }
        self.sync_ambilight_window();
        if !self.ambilight_hwnd.0.is_null() && (notch_dirty || self.app.media_snap.is_playing) {
            self.render_ambilight();
        }
        self.sync_teleprompter_window();
        if !self.teleprompter_hwnd.0.is_null() && (notch_dirty || self.app.teleprompter_playing) {
            self.render_teleprompter();
        }
        self.sync_keystroke_osd_window();
        if !self.osd_hwnd.0.is_null() && notch_dirty {
            self.render_keystroke_osd();
        }
        // `#30` Shake-Cursor-to-Summon File Shelf
        if self.app.config.tools.shake_summon_enabled && !self.app.expanded && !self.app.hidden_fullscreen {
            let dx = pt.x - self.shake_last_x;
            if dx.abs() > 38 {
                let dir = dx.signum();
                if self.shake_last_dir != 0 && dir != self.shake_last_dir {
                    self.shake_score += (dx.abs() as f32).min(110.0);
                    let threshold = (540.0 - self.app.config.tools.shake_sensitivity * 290.0).clamp(220.0, 480.0);
                    if self.shake_score >= threshold {
                        self.shake_score = 0.0;
                        self.app.open_tab(NotchTab::Shelf, false);
                        self.app.flash_iridescent(1400);
                    }
                }
                self.shake_last_dir = dir;
            }
            self.shake_last_x = pt.x;
            self.shake_score = (self.shake_score - 220.0 * dt).max(0.0);
        }

        let mut vsynced = false;
        if notch_dirty {
            self.update_notch_hit_region();
            self.render_notch_synced(allow_vsync);
            vsynced = allow_vsync;
        }
        let settings_anim = !self.settings_hwnd.0.is_null() && self.settings.is_animating();
        if settings_anim {
            self.render_settings();
        }
        // Safety cap so VSync loop never spins if no surface needed a redraw
        if allow_vsync && !vsynced {
            std::thread::sleep(std::time::Duration::from_millis(if settings_anim { 16 } else { 8 }));
        }

        let animating = self.app.needs_vsync_frames();
        if !animating {
            self.update_notch_hit_region();
        }
        if self.was_expanded && !self.app.expanded && !animating {
            self.was_expanded = false;
            trim_working_set();
        } else if self.app.expanded {
            self.was_expanded = true;
        }
    }
}

unsafe extern "system" fn notch_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppHost;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let host = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_FRAME {
                host.on_tick();
            } else if wparam.0 == TIMER_STARTUP_TRIM {
                let _ = KillTimer(hwnd, TIMER_STARTUP_TRIM);
                if !host.app.expanded {
                    trim_working_set();
                }
            }
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            let new_dpi = ((wparam.0 & 0xFFFF) as u32).max(96) as f32;
            if (new_dpi - host.dpi).abs() > 0.5 {
                host.dpi = new_dpi;
                host.dpi_scale = new_dpi / 96.0;
                let mon = host.active_monitor;
                host.relocate_notch_to_monitor(mon);
                host.recreate_renderers();
                host.render_notch();
                if !host.settings_hwnd.0.is_null() {
                    host.render_settings();
                }
            }
            return LRESULT(0);
        }
        WM_SETTINGCHANGE => {
            host.rebuild_backdrops();
            host.render_notch();
            return LRESULT(0);
        }
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            let delta = ((wparam.0 >> 16) as u16) as i16;
            let shift_held = (wparam.0 & 0x0004) != 0; // MK_SHIFT
            let ctrl_held = (wparam.0 & 0x0008) != 0; // MK_CONTROL
            if !host.app.expanded {
                if ctrl_held {
                    let cmd = if delta > 0 { MediaCommand::Previous } else { MediaCommand::Next };
                    host.app.media.send(cmd);
                    host.app.iridescent_until = Some(Instant::now() + std::time::Duration::from_millis(1200));
                } else if shift_held {
                    let step = if delta > 0 { 5 } else { -5 };
                    host.app.adjust_brightness_step(step);
                } else {
                    let step = if delta > 0 { 0.04 } else { -0.04 };
                    host.app.adjust_volume_step(step);
                }
                host.update_notch_hit_region();
                host.render_notch();
                return LRESULT(0);
            } else if msg == WM_MOUSEHWHEEL || shift_held {
                let dir = if delta > 0 { -1 } else { 1 };
                host.app.cycle_primary_tab(dir);
                host.update_notch_hit_region();
                host.render_notch();
                return LRESULT(0);
            } else if host.app.active_tab == NotchTab::Widgets {
                let next_page = if delta > 0 {
                    (host.app.config.widget_page + 2) % 3
                } else {
                    (host.app.config.widget_page + 1) % 3
                };
                if next_page != host.app.config.widget_page {
                    let dir = if delta > 0 { -1.0 } else { 1.0 };
                    host.app.config.widget_page = next_page;
                    host.app.config.save();
                    host.app.widget_slide_x.value = dir * 22.0;
                    host.app.widget_slide_x.target = 0.0;
                    host.app.substate_fade.value = 0.52;
                    host.app.substate_fade.target = 1.0;
                    host.render_notch();
                }
                return LRESULT(0);
            } else if host.app.active_tab == NotchTab::Media && host.app.show_lyrics {
                if host.app.lyrics_track.is_synced() {
                    let step_ms = if delta > 0 { 250 } else { -250 };
                    host.app.lyrics_offset_ms = (host.app.lyrics_offset_ms + step_ms).clamp(-45_000, 45_000);
                    if !host.app.last_lyrics_key.is_empty() {
                        host.app.lyrics_offsets.insert(host.app.last_lyrics_key.clone(), host.app.lyrics_offset_ms);
                    }
                } else if !host.app.lyrics_track.plain.is_empty() {
                    let max_s = host.app.lyrics_track.plain.len().saturating_sub(5) as i32;
                    let step = if delta > 0 { -2 } else { 2 };
                    host.app.plain_lyrics_scroll = (host.app.plain_lyrics_scroll as i32 + step).clamp(0, max_s) as usize;
                }
                host.render_notch();
                return LRESULT(0);
            }
        }
        WM_MBUTTONUP => {
            if !host.app.expanded {
                host.app.media.send(MediaCommand::PlayPause);
                host.app.media_snap.is_playing = !host.app.media_snap.is_playing;
                host.app.media_snap.captured_at = Instant::now();
                host.app.iridescent_until = Some(Instant::now() + std::time::Duration::from_millis(1200));
                host.app.press_pulse.value = 0.85;
                host.app.press_pulse.target = 0.0;
                host.app.sync_targets();
                host.update_notch_hit_region();
                host.render_notch();
                return LRESULT(0);
            }
        }
        WM_MOUSEMOVE => {
            // Instant <1ms Alt detection before user can even press mouse button on a Chrome tab underneath!
            if !host.app.expanded && ((GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0) {
                host.app.ghost_mode = true;
                host.app.hover_since = None;
                host.set_notch_click_through(true);
                host.render_notch();
                return LRESULT(0);
            }
            if !host.tracking_mouse {
                host.tracking_mouse = true;
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
            }
            let x = ((lparam.0 & 0xFFFF) as i16 as f32) / host.dpi_scale;
            let y = (((lparam.0 >> 16) & 0xFFFF) as i16 as f32) / host.dpi_scale;
            if host.app.handle_mouse_move(x, y) {
                host.set_timer_cadence(true);
                host.update_notch_hit_region();
                host.render_notch();
            }
            return LRESULT(0);
        }
        WM_MOUSELEAVE => {
            host.tracking_mouse = false;
            host.app.mouse_x = -1.0;
            host.app.mouse_y = -1.0;
            host.app.hover_since = None;
            host.app.mascot.reset_rub();
            host.app.handle_mouse_up();
            return LRESULT(0);
        }
        WM_RBUTTONUP => {
            // Right-clicking collapsed Notch activates 5-second Ghost Quick-Dodge so you can click browser tabs underneath!
            if !host.app.expanded {
                host.app.dodge_until = Some(Instant::now() + std::time::Duration::from_secs(5));
                host.app.ghost_mode = true;
                host.app.hover_since = None;
                host.set_notch_click_through(true);
                host.render_notch();
                return LRESULT(0);
            }
        }
        WM_LBUTTONDOWN => {
            let x = ((lparam.0 & 0xFFFF) as i16 as f32) / host.dpi_scale;
            let y = (((lparam.0 >> 16) & 0xFFFF) as i16 as f32) / host.dpi_scale;
            let _ = SetForegroundWindow(hwnd);
            let _ = SetFocus(hwnd);
            if !host.app.expanded
                && host.app.config.motion.drag_to_move
                && !host.app.config.motion.lock_position
            {
                let mut cur = POINT::default();
                let _ = GetCursorPos(&mut cur);
                host.app.drag_move_start_x = Some(cur.x as f32);
            }
            if host.app.handle_click(x, y, hwnd) {
                host.set_timer_cadence(true);
                if host.app.pending_notch_relocate {
                    let mon = host.active_monitor;
                    host.relocate_notch_to_monitor(mon);
                }
                host.sync_extra_dimmer_window(host.app.extra_dimmer);
                host.sync_floating_lyrics_window(host.app.floating_lyrics);
                host.update_notch_hit_region();
                host.render_notch();
                if !host.settings_hwnd.0.is_null() {
                    host.render_settings();
                }
            }
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            if let Some(sx) = host.app.drag_move_start_x.take() {
                let mut cur = POINT::default();
                let _ = GetCursorPos(&mut cur);
                let dx = cur.x as f32 - sx;
                if dx.abs() > 36.0 && host.app.config.motion.drag_to_move && !host.app.config.motion.lock_position {
                    let mon = host.active_monitor;
                    let rel = (cur.x - mon.left) as f32 / (mon.right - mon.left).max(1) as f32;
                    let target = if rel < 0.34 {
                        crate::config::NotchPosition::Left
                    } else if rel > 0.66 {
                        crate::config::NotchPosition::Right
                    } else {
                        crate::config::NotchPosition::Center
                    };
                    host.app.config.notch_position = target;
                    host.app.config.save();
                    host.app.set_expanded(false);
                    host.relocate_notch_to_monitor(mon);
                    host.render_notch();
                }
            }
            host.app.handle_mouse_up();
            return LRESULT(0);
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam.0 as u32) {
                if ch == '\x7f' {
                    host.app.delete_word_active_input();
                    host.render_notch();
                    return LRESULT(0);
                }
                if host.app.handle_char(ch, hwnd) {
                    host.set_timer_cadence(true);
                    host.render_notch();
                }
            }
            return LRESULT(0);
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == 0x1B && host.app.expanded {
                if host.app.active_input != crate::ui::notch::ActiveInput::None {
                    host.app.active_input = crate::ui::notch::ActiveInput::None;
                } else {
                    host.app.pinned = false;
                    host.app.set_expanded(false);
                }
                host.set_timer_cadence(true);
                host.render_notch();
                return LRESULT(0);
            }
            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            if ctrl && vk == 0x08 && host.app.active_input != crate::ui::notch::ActiveInput::None {
                host.app.delete_word_active_input();
                host.render_notch();
                return LRESULT(0);
            }
            if ctrl && vk == b'A' as u16 && host.app.active_input != crate::ui::notch::ActiveInput::None {
                host.app.clear_active_input();
                host.render_notch();
                return LRESULT(0);
            }
            if vk == VK_DELETE.0 && host.app.active_input != crate::ui::notch::ActiveInput::None {
                host.app.clear_active_input();
                host.render_notch();
                return LRESULT(0);
            }
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) == 0 && host.app.expanded && !host.app.pinned {
                host.app.set_expanded(false);
                host.set_timer_cadence(true);
                host.render_notch();
            }
            return LRESULT(0);
        }
        WM_CLIPBOARDUPDATE => {
            if let Some(txt) = read_clipboard_text(hwnd) {
                host.app.on_clipboard_text(txt);
                if host.app.expanded && host.app.active_tab == NotchTab::Shelf {
                    host.render_notch();
                }
            } else if let Some((w, h, px)) = read_clipboard_image(hwnd) {
                host.app.on_clipboard_image(w, h, px);
                if host.app.expanded && host.app.active_tab == NotchTab::Shelf {
                    host.render_notch();
                }
            }
            return LRESULT(0);
        }
        WM_OLE_DRAG_STATE => {
            let hovering = wparam.0 != 0;
            if host.app.drag_hovering != hovering {
                host.app.drag_hovering = hovering;
                if hovering {
                    host.app.iridescent_until = Some(Instant::now() + std::time::Duration::from_secs(3));
                }
                host.app.sync_targets();
                host.update_notch_hit_region();
                host.render_notch();
            }
            return LRESULT(0);
        }
        WM_OLE_FILES_DROPPED => {
            host.app.drag_hovering = false;
            let paths = take_ole_dropped_files();
            if !paths.is_empty() {
                host.app.add_shelf_files(paths);
                host.app.iridescent_until = Some(Instant::now() + std::time::Duration::from_millis(1600));
            }
            host.app.sync_targets();
            host.update_notch_hit_region();
            host.render_notch();
            return LRESULT(0);
        }
        WM_DROPFILES => {
            let paths = extract_dropped_files(HDROP(wparam.0 as *mut _));
            if !paths.is_empty() {
                host.app.add_shelf_files(paths);
                host.set_timer_cadence(true);
                host.update_notch_hit_region();
                host.render_notch();
            }
            return LRESULT(0);
        }
        WM_HOTKEY => {
            let lang = host.app.config.language;
            match wparam.0 as i32 {
                HK_TOGGLE_NOTCH => {
                    let next = !host.app.expanded;
                    host.app.opened_via_hover = false;
                    host.app.set_expanded(next);
                    if next {
                        let _ = SetForegroundWindow(hwnd);
                    }
                }
                HK_QUICK_TOOLS => {
                    host.app.open_tab(NotchTab::Quick, true);
                    let _ = SetForegroundWindow(hwnd);
                    let _ = SetFocus(hwnd);
                }
                HK_SMART_OCR => {
                    host.app.set_expanded(false);
                    spawn_overlay(OverlayMode::Ocr, lang, hwnd, host.app.bg_tx.clone());
                }
                HK_SCREEN_SNIP => {
                    host.app.set_expanded(false);
                    spawn_overlay(OverlayMode::Snip, lang, hwnd, host.app.bg_tx.clone());
                }
                HK_COLOR_PICKER => {
                    host.app.set_expanded(false);
                    crate::ui::overlay::set_loupe_prefs(
                        host.app.config.tools.loupe_wcag_enabled,
                        host.app.config.tools.loupe_harmony_mode,
                    );
                    spawn_overlay(OverlayMode::ColorPicker, lang, hwnd, host.app.bg_tx.clone());
                }
                HK_BOSS_KEY => {
                    host.app.toggle_privacy_mask();
                }
                _ => {}
            }
            host.set_timer_cadence(true);
            host.update_notch_hit_region();
            host.render_notch();
            return LRESULT(0);
        }
        WM_WAKE_EXISTING => {
            host.app.set_expanded(true);
            let _ = SetForegroundWindow(hwnd);
            host.set_timer_cadence(true);
            host.update_notch_hit_region();
            host.render_notch();
            return LRESULT(0);
        }
        0x0219 => {
            // WM_DEVICECHANGE: DBT_DEVICEARRIVAL (0x8000) / DBT_DEVICEREMOVECOMPLETE (0x8004)
            if wparam.0 == 0x8000 || wparam.0 == 0x8004 {
                host.app.on_usb_device_change(wparam.0 == 0x8000);
                host.set_timer_cadence(true);
                host.update_notch_hit_region();
                host.render_notch();
            }
            return LRESULT(0);
        }
        WM_VOLUME_CHANGED => {
            if host.app.sync_external_volume() {
                host.update_notch_hit_region();
                host.render_notch();
            }
            return LRESULT(0);
        }
        WM_TRAY_ICON => {
            let event = (lparam.0 & 0xFFFF) as u32;
            if event == WM_LBUTTONUP {
                let next = !host.app.expanded;
                host.app.set_expanded(next);
                if next {
                    let _ = SetForegroundWindow(hwnd);
                }
                host.set_timer_cadence(true);
                host.render_notch();
            } else if event == WM_RBUTTONUP {
                if let Some(ref tray) = host.tray {
                    let cmd = tray.show_menu(
                        host.app.pinned,
                        host.app.s().id,
                    );
                    let lang = host.app.config.language;
                    match cmd {
                        TRAY_CMD_TOGGLE => {
                            let next = !host.app.expanded;
                            host.app.set_expanded(next);
                            if next {
                                let _ = SetForegroundWindow(hwnd);
                            }
                        }
                        TRAY_CMD_PIN => {
                            host.app.pinned = !host.app.pinned;
                            if host.app.pinned {
                                host.app.set_expanded(true);
                            }
                        }
                        TRAY_CMD_QUICK => {
                            host.app.open_tab(NotchTab::Quick, true);
                            let _ = SetForegroundWindow(hwnd);
                        }
                        TRAY_CMD_OCR => {
                            host.app.set_expanded(false);
                            spawn_overlay(OverlayMode::Ocr, lang, hwnd, host.app.bg_tx.clone());
                        }
                        TRAY_CMD_SNIP => {
                            host.app.set_expanded(false);
                            spawn_overlay(OverlayMode::Snip, lang, hwnd, host.app.bg_tx.clone());
                        }
                        TRAY_CMD_COLOR => {
                            host.app.set_expanded(false);
                            spawn_overlay(OverlayMode::ColorPicker, lang, hwnd, host.app.bg_tx.clone());
                        }
                        TRAY_CMD_POMODORO => {
                            host.app.open_tab(NotchTab::Today, false);
                            let _ = SetForegroundWindow(hwnd);
                        }
                        TRAY_CMD_SETTINGS => {
                            host.app.pending_open_settings = true;
                        }
                        TRAY_CMD_QUIT => {
                            PostQuitMessage(0);
                        }
                        _ => {}
                    }
                    host.set_timer_cadence(true);
                    host.update_notch_hit_region();
                    host.render_notch();
                }
            }
            return LRESULT(0);
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn passthrough_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn settings_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppHost;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let host = &mut *ptr;

    match msg {
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) as u16) as i16;
            if host.settings.handle_wheel(delta) {
                host.render_settings();
            }
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            let x = ((lparam.0 & 0xFFFF) as i16 as f32) / host.dpi_scale;
            let y = (((lparam.0 >> 16) & 0xFFFF) as i16 as f32) / host.dpi_scale;
            if host.settings.handle_mouse_move(x, y, &mut host.app) {
                host.update_notch_hit_region();
                host.render_notch();
            }
            host.render_settings();
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            host.settings.handle_mouse_up(&mut host.app);
            return LRESULT(0);
        }
        WM_LBUTTONDOWN => {
            let x = ((lparam.0 & 0xFFFF) as i16 as f32) / host.dpi_scale;
            let y = (((lparam.0 >> 16) & 0xFFFF) as i16 as f32) / host.dpi_scale;
            if host.settings.is_titlebar_drag_zone(x, y) {
                let _ = ReleaseCapture();
                let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
                host.refresh_settings_backdrop();
                host.render_settings();
                return LRESULT(0);
            }
            if host.settings.handle_click(x, y, &mut host.app, hwnd) {
                if host.settings.quit_requested {
                    host.settings.quit_requested = false;
                    host.close_settings_window();
                    PostQuitMessage(0);
                    return LRESULT(0);
                }
                if host.settings.close_requested {
                    host.close_settings_window();
                    return LRESULT(0);
                }
                if host.app.pending_notch_relocate {
                    let mon = host.active_monitor;
                    host.relocate_notch_to_monitor(mon);
                }
                host.update_notch_hit_region();
                host.render_notch();
                host.render_settings();
            }
            return LRESULT(0);
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam.0 as u32) {
                if host.settings.handle_char(ch) {
                    host.render_settings();
                }
            }
            return LRESULT(0);
        }
        WM_CLOSE => {
            host.close_settings_window();
            return LRESULT(0);
        }
        WM_KEYDOWN => {
            let ctrl = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            if ctrl && wparam.0 == b'F' as usize {
                host.settings.focus_search();
                host.render_settings();
                return LRESULT(0);
            }
            if wparam.0 == 0x1B {
                if host.settings.clear_search_or_blur() {
                    host.render_settings();
                } else {
                    host.close_settings_window();
                }
                return LRESULT(0);
            }
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[cfg(debug_assertions)]
fn render_visual_qa_previews(host: &mut AppHost, out_dir: &str) {
    use std::path::Path;
    let dir = Path::new(out_dir);
    let _ = std::fs::create_dir_all(dir);

    let mon = primary_monitor_rect();
    let mon_w = (mon.right - mon.left).max(1) as u32;
    let mon_h = (mon.bottom - mon.top).max(1) as u32;

    // Load sharp desktop wallpaper to composite behind our premultiplied-alpha GPU readbacks
    let wall = crate::system::backdrop::current_wallpaper_path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| crate::render::decode_image_to_pbgra(&b));

    let save_composited = |r: &D2DRenderer, rx: i32, ry: i32, filename: &str| {
        if let Some((w, h, mut fg)) = r.readback_pbgra() {
            if let Some((iw, ih, ref wpx)) = wall {
                let scale = (mon_w as f32 / iw as f32).max(mon_h as f32 / ih as f32);
                let off_x = (iw as f32 * scale - mon_w as f32) * 0.5;
                let off_y = (ih as f32 * scale - mon_h as f32) * 0.5;
                for y in 0..h {
                    let sy = (((ry as f32 + y as f32 + off_y) / scale) as i32).clamp(0, ih as i32 - 1) as usize;
                    for x in 0..w {
                        let sx = (((rx as f32 + x as f32 + off_x) / scale) as i32).clamp(0, iw as i32 - 1) as usize;
                        let bi = (sy * iw as usize + sx) * 4;
                        let fi = (y as usize * w as usize + x as usize) * 4;
                        let a = fg[fi + 3] as f32 / 255.0;
                        let inv = 1.0 - a;
                        fg[fi] = (fg[fi] as f32 + wpx[bi] as f32 * inv).clamp(0.0, 255.0) as u8;
                        fg[fi + 1] = (fg[fi + 1] as f32 + wpx[bi + 1] as f32 * inv).clamp(0.0, 255.0) as u8;
                        fg[fi + 2] = (fg[fi + 2] as f32 + wpx[bi + 2] as f32 * inv).clamp(0.0, 255.0) as u8;
                        fg[fi + 3] = 255;
                    }
                }
            }
            let _ = crate::render::save_bgra_to_png(&dir.join(filename), w, h, &fg);
        }
    };

    // Snap springs straight to states for clean screenshots
    let nx = (mon_w as i32 - ((WINDOW_CANVAS_W as f32) * host.dpi_scale).round() as i32) / 2;

    // Helper: DXGI FLIP_SEQUENTIAL uses 2 buffers, so render twice before reading buffer 0
    macro_rules! snap_notch {
        ($name:expr) => {
            host.app.tab_pill_init = false;
            host.render_notch();
            host.render_notch();
            save_composited(&host.notch_renderer, nx, 0, $name);
        };
    }

    // 0. Collapsed Notch with Xure Eyes (Normal gazing down-right, Happy ^ ^, and Sleeping u u)
    host.app.expanded = false;
    host.app.width_spring.value = 248.0;
    host.app.width_spring.target = 248.0;
    host.app.height_spring.value = 36.0;
    host.app.height_spring.target = 36.0;
    host.app.content_alpha.value = 0.0;
    host.app.content_alpha.target = 0.0;

    host.app.mascot.mood = crate::ui::mascot::MascotMood::Normal;
    host.app.mascot.active_blend = 0.82;
    host.app.mascot.gaze_x = 0.45;
    host.app.mascot.gaze_y = 0.30;
    snap_notch!("qa_mascot_normal.png");

    host.app.mascot.pet();
    snap_notch!("qa_mascot_happy.png");

    host.app.mascot.happy_until = None;
    host.app.mascot.mood = crate::ui::mascot::MascotMood::Thinking;
    host.app.mascot.active_blend = 1.0;
    host.app.mascot.gaze_x = -0.35;
    host.app.mascot.gaze_y = -0.25;
    snap_notch!("qa_mascot_thinking.png");

    host.app.mascot.mood = crate::ui::mascot::MascotMood::Sleeping;
    host.app.mascot.active_blend = 0.25;
    snap_notch!("qa_mascot_sleep.png");

    // Reset to vibrant active orb for expanded header views
    host.app.mascot.mood = crate::ui::mascot::MascotMood::Normal;
    host.app.mascot.active_blend = 1.0;
    host.app.mascot.gaze_x = 0.35;
    host.app.mascot.gaze_y = 0.20;

    // Snap expanded
    host.app.expanded = true;
    host.app.width_spring.value = 648.0;
    host.app.width_spring.target = 648.0;
    host.app.height_spring.value = 296.0;
    host.app.height_spring.target = 296.0;
    host.app.content_alpha.value = 1.0;
    host.app.content_alpha.target = 1.0;

    // 1. Collapsed Live Karaoke pill (adaptive snug width!) + Expanded Spotify-style Karaoke Lyrics
    host.app.config.vinyl_mode = true;
    host.app.config.auto_lyrics = true;
    host.app.show_lyrics = true;
    host.app.media_snap.has_session = true;
    host.app.media_snap.title = "INDAHKUS - bentar lagi sayang [prod. dia]".into();
    host.app.media_snap.artist = "INDAHKUS".into();
    host.app.media_snap.is_playing = true;
    // Halfway through the active line so we visually verify word-by-word karaoke illumination!
    host.app.media_snap.position_ms = 165_200;
    host.app.media_snap.duration_ms = 206_000;
    host.app.media_snap.captured_at = Instant::now();
    host.app.spectrum_bands = [0.42, 0.78, 0.92, 0.65, 0.84, 0.56, 0.72, 0.48, 0.62, 0.38, 0.44, 0.28];
    host.app.lyrics_track = crate::services::lyrics::LyricsTrack {
        track_key: "INDAHKUS||bentar lagi sayang".into(),
        synced: vec![
            crate::services::lyrics::LyricLine { time_ms: 161_000, end_ms: Some(164_000), text: "Aku tahu kamu masih malu-malu".into() },
            crate::services::lyrics::LyricLine { time_ms: 164_000, end_ms: Some(167_200), text: "Nanti lama-lama kamu juga candu".into() },
            crate::services::lyrics::LyricLine { time_ms: 167_200, end_ms: Some(170_400), text: "Kalau hari ini belum suka aku".into() },
            crate::services::lyrics::LyricLine { time_ms: 170_400, end_ms: Some(174_200), text: "Lihat aja, bentar lagi pasti sayang".into() },
        ],
        plain: Vec::new(),
        status: "YouTube Music Synced".into(),
        song_duration_ms: Some(197_000),
    };

    // Collapsed Live Karaoke Preview (Small + Long Lyric Marquee + Auto-Hide Slim Strip!)
    host.app.expanded = false;
    host.app.config.notch_size = crate::config::NotchSize::Small;
    host.app.lyrics_track.synced[1].text = "We been here before, and I won't be your victim".into();
    host.app.sync_targets();
    host.app.width_spring.value = host.app.width_spring.target;
    host.app.height_spring.value = host.app.height_spring.target;
    host.app.content_alpha.value = 0.0;
    host.app.content_alpha.target = 0.0;
    snap_notch!("qa_collapsed_small_marquee.png");

    host.app.config.auto_hide_strip = true;
    host.app.strip_revealed = false;
    host.app.sync_targets();
    host.app.width_spring.value = host.app.width_spring.target;
    host.app.height_spring.value = host.app.height_spring.target;
    snap_notch!("qa_collapsed_strip.png");
    host.app.config.auto_hide_strip = false;
    host.app.config.notch_size = crate::config::NotchSize::Medium;
    host.app.lyrics_track.synced[1].text = "Nanti lama-lama kamu juga candu".into();
    host.app.sync_targets();
    host.app.width_spring.value = host.app.width_spring.target;
    host.app.height_spring.value = host.app.height_spring.target;
    snap_notch!("qa_collapsed_lyrics.png");

    // Expanded Media + Spotify-style Word-by-Word Karaoke Lyrics Preview
    host.app.expanded = true;
    host.app.width_spring.value = 648.0;
    host.app.width_spring.target = 648.0;
    host.app.height_spring.value = 296.0;
    host.app.height_spring.target = 296.0;
    host.app.content_alpha.value = 1.0;
    host.app.content_alpha.target = 1.0;
    host.app.active_tab = NotchTab::Media;
    snap_notch!("qa_notch_media.png");
    host.app.config.media.player_skin = crate::theme::PlayerSkin::Cassette;
    host.app.config.media.viz_expanded = crate::theme::VisualizerMode::SoundJelly;
    host.app.spectrum_bands = [0.30, 0.55, 0.88, 0.72, 0.94, 0.61, 0.80, 0.52, 0.76, 0.44, 0.38, 0.25];
    snap_notch!("qa_notch_cassette_jelly.png");
    host.app.config.media.player_skin = crate::theme::PlayerSkin::HoloCd;
    host.app.config.media.viz_expanded = crate::theme::VisualizerMode::RadialHalo;
    snap_notch!("qa_notch_holocd_halo.png");
    host.app.config.theme = crate::theme::ThemeMode::CrtPhosphor;
    host.app.config.notch_style = crate::theme::NotchStyle::DotMatrix;
    snap_notch!("qa_notch_crt_dotmatrix.png");
    host.app.config.theme = crate::theme::ThemeMode::MattePaper;
    host.app.config.notch_style = crate::theme::NotchStyle::CassetteFrame;
    snap_notch!("qa_notch_matte_paper.png");
    host.app.config.theme = crate::theme::ThemeMode::FrostedGlass;
    host.app.config.notch_style = crate::theme::NotchStyle::Notch;
    host.app.config.media.player_skin = crate::theme::PlayerSkin::Vinyl;
    host.app.config.media.viz_expanded = crate::theme::VisualizerMode::Bars;

    // 2. Widgets Page 0 (Hourly Weather Curve), Page 1 (Quick Timers), Page 2 (System + Network Sparkline)
    host.app.active_tab = NotchTab::Widgets;
    host.app.config.widget_page = 0;
    host.app.weather = crate::services::weather::WeatherData {
        city: "Jakarta".into(),
        temp_c: 31.0,
        high_c: 33.0,
        low_c: 26.0,
        symbol_code: "partlycloudy_day".into(),
        humidity: 68,
        hourly: vec![
            crate::services::weather::HourlyPoint { hour: "14".into(), temp_c: 31.0 },
            crate::services::weather::HourlyPoint { hour: "15".into(), temp_c: 32.0 },
            crate::services::weather::HourlyPoint { hour: "16".into(), temp_c: 30.0 },
            crate::services::weather::HourlyPoint { hour: "17".into(), temp_c: 29.0 },
            crate::services::weather::HourlyPoint { hour: "18".into(), temp_c: 27.0 },
            crate::services::weather::HourlyPoint { hour: "19".into(), temp_c: 26.0 },
        ],
    };
    host.app.weather_show_hourly = true;
    snap_notch!("qa_notch_widgets_hourly.png");
    host.app.weather_show_hourly = false;
    snap_notch!("qa_notch_widgets.png");

    host.app.config.widget_page = 1;
    snap_notch!("qa_notch_widgets_p1.png");

    host.app.config.widget_page = 2;
    host.app.sys_metrics.net_down_bps = 14_800_000;
    host.app.sys_metrics.net_up_bps = 2_400_000;
    host.app.sys_metrics.net_history = [
        0.12, 0.22, 0.34, 0.28, 0.48, 0.64, 0.82, 0.74, 0.92, 0.80, 0.96, 0.88,
        0.65, 0.54, 0.72, 0.84, 0.88, 0.98, 0.91, 0.79, 0.85, 0.94, 0.87, 0.92,
    ];
    snap_notch!("qa_notch_widgets_sys.png");

    // 3. Focus (with Ambient Rain wave), Tray + QR Overlay, Spotlight AI, Control Center
    host.app.active_tab = NotchTab::Today;
    host.app.ambient.set_preview_mode(crate::system::ambient::AmbientSound::Rain);
    snap_notch!("qa_notch_focus.png");
    host.app.ambient.set_preview_mode(crate::system::ambient::AmbientSound::Off);

    host.app.active_tab = NotchTab::Shelf;
    snap_notch!("qa_notch_tray.png");
    host.app.active_qr = crate::services::qr::encode_qr("https://xure.app/share")
        .map(|m| (m, "https://xure.app/share".to_string()));
    snap_notch!("qa_notch_qr.png");
    host.app.active_qr = None;

    host.app.active_tab = NotchTab::Quick;
    host.app.quick_mode = crate::ui::QuickMode::Search;
    host.app.active_input = crate::ui::notch::ActiveInput::QuickPrompt;
    host.app.quick_input.clear();
    host.app.quick_output.clear();
    host.app.spotlight_results.clear();
    snap_notch!("qa_notch_quick.png");

    host.app.quick_mode = crate::ui::QuickMode::Currency;
    host.app.currency_input = "100".into();
    host.app.rates.per_usd.insert("IDR".into(), 18364.043348);
    snap_notch!("qa_notch_currency.png");

    host.app.quick_mode = crate::ui::QuickMode::Search;
    host.app.quick_input = ">".into();
    host.app.spotlight_results = crate::services::launcher::search_spotlight(">", &host.app.installed_apps, host.app.s().id);
    snap_notch!("qa_notch_spotlight.png");
    host.app.quick_input.clear();
    host.app.spotlight_results.clear();

    host.app.active_tab = NotchTab::Control;
    snap_notch!("qa_notch_control.png");

    // 4. Crystal Light Glass preview on Widgets
    host.app.config.theme = crate::theme::ThemeMode::LightGlass;
    host.app.active_tab = NotchTab::Widgets;
    host.app.config.widget_page = 0;
    snap_notch!("qa_notch_light.png");
    host.app.config.theme = crate::theme::ThemeMode::FrostedGlass;

    // 5. Dedicated Settings Window (Appearance + Behavior + Shortcuts)
    host.open_settings_window();
    let sw = ((SETTINGS_W as f32) * host.dpi_scale).round() as i32;
    let sh = ((SETTINGS_H as f32) * host.dpi_scale).round() as i32;
    let sx = (mon_w as i32 - sw) / 2;
    let sy = (mon_h as i32 - sh) / 2;
    host.settings.section = crate::ui::settings::SettingsSection::Appearance;
    host.settings.set_demo_elapsed(0.65);
    host.render_settings();
    host.render_settings();
    if let Some(ref sr) = host.settings_renderer {
        save_composited(sr, sx, sy, "qa_settings_appearance.png");
    }
    host.settings.section = crate::ui::settings::SettingsSection::Motion;
    host.settings.set_demo_elapsed(0.75);
    host.render_settings();
    host.render_settings();
    if let Some(ref sr) = host.settings_renderer {
        save_composited(sr, sx, sy, "qa_settings_motion.png");
    }
    host.settings.section = crate::ui::settings::SettingsSection::Media;
    host.settings.set_demo_elapsed(0.80);
    host.render_settings();
    host.render_settings();
    if let Some(ref sr) = host.settings_renderer {
        save_composited(sr, sx, sy, "qa_settings_media.png");
    }
    host.settings.section = crate::ui::settings::SettingsSection::Mascot;
    host.settings.set_demo_elapsed(0.70);
    host.render_settings();
    host.render_settings();
    if let Some(ref sr) = host.settings_renderer {
        save_composited(sr, sx, sy, "qa_settings_mascot.png");
    }
    host.settings.section = crate::ui::settings::SettingsSection::Live;
    host.settings.set_demo_elapsed(0.75);
    host.render_settings();
    host.render_settings();
    if let Some(ref sr) = host.settings_renderer {
        save_composited(sr, sx, sy, "qa_settings_live.png");
    }
    host.settings.section = crate::ui::settings::SettingsSection::Tools;
    host.settings.set_demo_elapsed(0.75);
    host.render_settings();
    host.render_settings();
    if let Some(ref sr) = host.settings_renderer {
        save_composited(sr, sx, sy, "qa_settings_tools.png");
    }
    host.settings.section = crate::ui::settings::SettingsSection::Profiles;
    host.settings.set_demo_elapsed(0.70);
    host.render_settings();
    host.render_settings();
    if let Some(ref sr) = host.settings_renderer {
        save_composited(sr, sx, sy, "qa_settings_profiles.png");
    }
    host.settings.section = crate::ui::settings::SettingsSection::Shortcuts;
    host.settings.set_demo_elapsed(0.95);
    host.render_settings();
    host.render_settings();
    if let Some(ref sr) = host.settings_renderer {
        save_composited(sr, sx, sy, "qa_settings_shortcuts.png");
    }
}

