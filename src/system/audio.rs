use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, OnceLock};
use std::thread;
use std::time::Duration;

use windows::core::{implement, GUID, PCWSTR};
use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness, PHYSICAL_MONITOR,
};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator, PlaySoundW,
    AUDIO_VOLUME_NOTIFICATION_DATA, SND_ALIAS, SND_ASYNC,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};
use windows::Win32::System::Power::{
    GetSystemPowerStatus, SetSuspendState, SetThreadExecutionState, ES_CONTINUOUS,
    ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SYSTEM_POWER_STATUS,
};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Posted instantaneously (<1ms) to the Notch window whenever Windows master volume/mute changes!
pub const WM_VOLUME_CHANGED: u32 = WM_APP + 43;

/// Custom COM event context GUID so we distinguish Xure's own slider/scroll writes from hardware keys.
const XURE_VOL_CTX: GUID = GUID::from_u128(0x7a5c_91b2_4e21_4d8a_9f3c_5123_90ab_cdef);

#[derive(Debug, Clone, Copy, Default)]
pub struct BatteryStatus {
    pub has_battery: bool,
    pub percent: u8,
    pub charging: bool,
    pub battery_saver: bool,
    pub remaining_minutes: Option<u32>,
}

pub fn get_battery_status() -> BatteryStatus {
    unsafe {
        let mut sps = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut sps).is_err() {
            return BatteryStatus::default();
        }
        let has_battery = (sps.BatteryFlag & 128) == 0 && sps.BatteryLifePercent <= 100;
        let charging = sps.ACLineStatus == 1;
        let battery_saver = (sps.SystemStatusFlag & 1) != 0;
        let remaining_minutes = if sps.BatteryLifeTime != u32::MAX && sps.BatteryLifeTime > 0 {
            Some(sps.BatteryLifeTime / 60)
        } else {
            None
        };
        BatteryStatus {
            has_battery,
            percent: if has_battery { sps.BatteryLifePercent } else { 100 },
            charging,
            battery_saver,
            remaining_minutes,
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Zero-Latency Event-Driven WASAPI Master Volume Monitor (IAudioEndpointVolumeCallback)
// ─────────────────────────────────────────────────────────────────────────────

struct SharedVolState {
    vol_bits: AtomicU32,
    muted: AtomicBool,
    seq: AtomicU64,
    external_seq: AtomicU64,
    notify_hwnd: AtomicIsize,
}

#[implement(IAudioEndpointVolumeCallback)]
struct EndpointVolumeCallback {
    shared: Arc<SharedVolState>,
}

impl IAudioEndpointVolumeCallback_Impl for EndpointVolumeCallback_Impl {
    fn OnNotify(&self, pnotify: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
        if pnotify.is_null() {
            return Ok(());
        }
        unsafe {
            let data = &*pnotify;
            let v = data.fMasterVolume.clamp(0.0, 1.0);
            let m = data.bMuted.as_bool();
            let is_external = data.guidEventContext != XURE_VOL_CTX;
            self.shared.vol_bits.store(v.to_bits(), Ordering::Relaxed);
            self.shared.muted.store(m, Ordering::Relaxed);
            self.shared.seq.fetch_add(1, Ordering::Release);
            if is_external {
                self.shared.external_seq.fetch_add(1, Ordering::Release);
                let raw_hwnd = self.shared.notify_hwnd.load(Ordering::Acquire);
                if raw_hwnd != 0 {
                    let _ = PostMessageW(
                        HWND(raw_hwnd as *mut _),
                        WM_VOLUME_CHANGED,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
        }
        Ok(())
    }
}

enum VolCmd {
    SetScalar(f32),
    SetMute(bool),
    ToggleMute,
}

pub struct VolumeMonitor {
    shared: Arc<SharedVolState>,
    cmd_tx: mpsc::Sender<VolCmd>,
}

impl VolumeMonitor {
    pub fn start() -> Self {
        let (init_vol, init_muted) = read_volume_once();
        let shared = Arc::new(SharedVolState {
            vol_bits: AtomicU32::new(init_vol.to_bits()),
            muted: AtomicBool::new(init_muted),
            seq: AtomicU64::new(0),
            external_seq: AtomicU64::new(0),
            notify_hwnd: AtomicIsize::new(0),
        });
        let (cmd_tx, cmd_rx) = mpsc::channel::<VolCmd>();
        let shared_bg = Arc::clone(&shared);

        thread::Builder::new()
            .name("xure-vol-monitor".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                let callback: IAudioEndpointVolumeCallback = EndpointVolumeCallback {
                    shared: Arc::clone(&shared_bg),
                }
                .into();

                let mut active_id = String::new();
                let mut active_ep: Option<IAudioEndpointVolume> = None;

                let bind_default = |active_id: &mut String,
                                    active_ep: &mut Option<IAudioEndpointVolume>,
                                    cb: &IAudioEndpointVolumeCallback,
                                    shared: &Arc<SharedVolState>| {
                    let Some((dev_id, ep)) = open_default_endpoint() else {
                        return;
                    };
                    if dev_id == *active_id && active_ep.is_some() {
                        return;
                    }
                    unsafe {
                        if let Some(old) = active_ep.take() {
                            let _ = old.UnregisterControlChangeNotify(cb);
                        }
                        if ep.RegisterControlChangeNotify(cb).is_ok() {
                            let v = ep.GetMasterVolumeLevelScalar().unwrap_or(0.5).clamp(0.0, 1.0);
                            let m = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                            shared.vol_bits.store(v.to_bits(), Ordering::Relaxed);
                            shared.muted.store(m, Ordering::Relaxed);
                            shared.seq.fetch_add(1, Ordering::Release);
                            *active_id = dev_id;
                            *active_ep = Some(ep);
                        }
                    }
                };

                bind_default(&mut active_id, &mut active_ep, &callback, &shared_bg);

                loop {
                    match cmd_rx.recv_timeout(Duration::from_secs(3)) {
                        Ok(first_cmd) => {
                            // Coalesce burst slider drags / rapid scrolls into latest scalar!
                            let mut latest_scalar: Option<f32> = None;
                            let mut latest_mute: Option<bool> = None;
                            let mut do_toggle = false;
                            let mut apply_one = |cmd: VolCmd| match cmd {
                                VolCmd::SetScalar(s) => latest_scalar = Some(s.clamp(0.0, 1.0)),
                                VolCmd::SetMute(m) => {
                                    latest_mute = Some(m);
                                    do_toggle = false;
                                }
                                VolCmd::ToggleMute => {
                                    if let Some(m) = latest_mute {
                                        latest_mute = Some(!m);
                                    } else {
                                        do_toggle = !do_toggle;
                                    }
                                }
                            };
                            apply_one(first_cmd);
                            while let Ok(more) = cmd_rx.try_recv() {
                                apply_one(more);
                            }

                            if active_ep.is_none() {
                                bind_default(&mut active_id, &mut active_ep, &callback, &shared_bg);
                            }
                            if let Some(ref ep) = active_ep {
                                unsafe {
                                    if let Some(s) = latest_scalar {
                                        let _ = ep.SetMasterVolumeLevelScalar(s, &XURE_VOL_CTX);
                                        shared_bg.vol_bits.store(s.to_bits(), Ordering::Relaxed);
                                    }
                                    if let Some(m) = latest_mute {
                                        let _ = ep.SetMute(m, &XURE_VOL_CTX);
                                        shared_bg.muted.store(m, Ordering::Relaxed);
                                    } else if do_toggle {
                                        let cur = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                                        let next = !cur;
                                        let _ = ep.SetMute(next, &XURE_VOL_CTX);
                                        shared_bg.muted.store(next, Ordering::Relaxed);
                                    }
                                    shared_bg.seq.fetch_add(1, Ordering::Release);
                                }
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            // Seamlessly follow default device changes (e.g. plugging in TWS / headset)
                            bind_default(&mut active_id, &mut active_ep, &callback, &shared_bg);
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }

                unsafe {
                    if let Some(old) = active_ep.take() {
                        let _ = old.UnregisterControlChangeNotify(&callback);
                    }
                    CoUninitialize();
                }
            })
            .ok();

        Self { shared, cmd_tx }
    }

    pub fn set_notify_hwnd(&self, hwnd: HWND) {
        self.shared
            .notify_hwnd
            .store(hwnd.0 as isize, Ordering::Release);
    }

    /// Lock-free instant read (`< 5 ns`, zero COM calls on UI thread!).
    pub fn snapshot(&self) -> (f32, bool, u64, u64) {
        let seq = self.shared.seq.load(Ordering::Acquire);
        let ext_seq = self.shared.external_seq.load(Ordering::Acquire);
        let vol = f32::from_bits(self.shared.vol_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0);
        let muted = self.shared.muted.load(Ordering::Relaxed);
        (vol, muted, seq, ext_seq)
    }

    /// Non-blocking volume write — coalesced on the background COM thread (`< 1 us` on UI thread!).
    pub fn set_volume(&self, scalar: f32) {
        let v = scalar.clamp(0.0, 1.0);
        self.shared.vol_bits.store(v.to_bits(), Ordering::Relaxed);
        let _ = self.cmd_tx.send(VolCmd::SetScalar(v));
    }

    pub fn set_mute(&self, muted: bool) {
        self.shared.muted.store(muted, Ordering::Relaxed);
        let _ = self.cmd_tx.send(VolCmd::SetMute(muted));
    }

    pub fn toggle_mute(&self) -> bool {
        let next = !self.shared.muted.load(Ordering::Relaxed);
        self.shared.muted.store(next, Ordering::Relaxed);
        let _ = self.cmd_tx.send(VolCmd::ToggleMute);
        next
    }
}

fn open_default_endpoint() -> Option<(String, IAudioEndpointVolume)> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .ok()?;
        let id_pwstr = device.GetId().ok()?;
        let dev_id = id_pwstr.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id_pwstr.0 as *const _));
        let ep = device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok()?;
        Some((dev_id, ep))
    }
}

fn read_volume_once() -> (f32, bool) {
    unsafe {
        if let Some((_, ep)) = open_default_endpoint() {
            let vol = ep.GetMasterVolumeLevelScalar().unwrap_or(0.5);
            let muted = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            return (vol.clamp(0.0, 1.0), muted);
        }
    }
    (0.5, false)
}

// ─────────────────────────────────────────────────────────────────────────────
// Coalesced Non-Blocking Brightness Control (Never Stalls UI Thread on DDC/CI!)
// ─────────────────────────────────────────────────────────────────────────────

static BRIGHTNESS_TX: OnceLock<mpsc::Sender<u32>> = OnceLock::new();

/// Reads primary monitor DDC/CI brightness in `0..=100` (call ONLY on a background thread!).
pub fn get_monitor_brightness() -> Option<u32> {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut count = 0u32;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_err() || count == 0 {
            return None;
        }
        let mut mons = vec![PHYSICAL_MONITOR::default(); count as usize];
        if GetPhysicalMonitorsFromHMONITOR(hmon, &mut mons).is_err() {
            return None;
        }
        let mut min_b = 0u32;
        let mut cur_b = 0u32;
        let mut max_b = 100u32;
        let ok = GetMonitorBrightness(mons[0].hPhysicalMonitor, &mut min_b, &mut cur_b, &mut max_b);
        let _ = DestroyPhysicalMonitors(&mons);
        if ok != 0 && max_b > min_b {
            Some(((cur_b.clamp(min_b, max_b) - min_b) * 100) / (max_b - min_b))
        } else {
            None
        }
    }
}

/// Non-blocking, coalesced monitor brightness setter (never blocks UI thread & never spawns duplicate WMI shells!).
pub fn set_monitor_brightness(percent: u32) {
    let tx = BRIGHTNESS_TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<u32>();
        thread::Builder::new()
            .name("xure-brightness".into())
            .spawn(move || {
                while let Ok(mut target) = rx.recv() {
                    // Brief 35ms coalesce window during continuous slider drag / rapid scroll
                    thread::sleep(Duration::from_millis(35));
                    while let Ok(newer) = rx.try_recv() {
                        target = newer;
                    }
                    apply_monitor_brightness_blocking(target);
                }
            })
            .ok();
        tx
    });
    let _ = tx.send(percent.min(100));
}

fn apply_monitor_brightness_blocking(percent: u32) {
    let pct = percent.min(100);
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut count = 0u32;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_ok() && count > 0 {
            let mut mons = vec![PHYSICAL_MONITOR::default(); count as usize];
            if GetPhysicalMonitorsFromHMONITOR(hmon, &mut mons).is_ok() {
                let mut min_b = 0u32;
                let mut cur_b = 0u32;
                let mut max_b = 100u32;
                let got = GetMonitorBrightness(mons[0].hPhysicalMonitor, &mut min_b, &mut cur_b, &mut max_b);
                let target = if got != 0 && max_b > min_b {
                    min_b + (pct * (max_b - min_b)) / 100
                } else {
                    pct
                };
                let ok = SetMonitorBrightness(mons[0].hPhysicalMonitor, target) != 0;
                let _ = DestroyPhysicalMonitors(&mons);
                if ok {
                    return;
                }
            }
        }
    }
    // Fallback for laptop internal panels via Windows WMI brightness method
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let script = format!(
        "(Get-WmiObject -Namespace root/WMI -Class WmiMonitorBrightnessMethods).WmiSetBrightness(1,{pct})"
    );
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RadioStatus {
    pub wifi_available: bool,
    pub wifi_on: bool,
    pub bt_available: bool,
    pub bt_on: bool,
}

pub fn query_radios() -> RadioStatus {
    let _com = ComGuard::init();
    let mut status = RadioStatus::default();
    if let Ok(op) = Radio::GetRadiosAsync() {
        if let Ok(list) = op.get() {
            if let Ok(len) = list.Size() {
                for i in 0..len {
                    if let Ok(radio) = list.GetAt(i) {
                        if let (Ok(kind), Ok(state)) = (radio.Kind(), radio.State()) {
                            let is_on = state == RadioState::On;
                            if kind == RadioKind::WiFi {
                                status.wifi_available = true;
                                status.wifi_on = is_on;
                            } else if kind == RadioKind::Bluetooth {
                                status.bt_available = true;
                                status.bt_on = is_on;
                            }
                        }
                    }
                }
            }
        }
    }
    status
}

pub fn toggle_radio(kind_wifi: bool) {
    thread::spawn(move || {
        let _com = ComGuard::init();
        let target_kind = if kind_wifi { RadioKind::WiFi } else { RadioKind::Bluetooth };
        if let Ok(op) = Radio::GetRadiosAsync() {
            if let Ok(list) = op.get() {
                if let Ok(len) = list.Size() {
                    for i in 0..len {
                        if let Ok(radio) = list.GetAt(i) {
                            if radio.Kind().ok() == Some(target_kind) {
                                let next = if radio.State().ok() == Some(RadioState::On) {
                                    RadioState::Off
                                } else {
                                    RadioState::On
                                };
                                let _ = radio.SetStateAsync(next).and_then(|o| o.get());
                                break;
                            }
                        }
                    }
                }
            }
        }
    });
}

pub fn lock_workstation() {
    unsafe {
        let _ = LockWorkStation();
    }
}

pub fn sleep_workstation() {
    unsafe {
        let _ = SetSuspendState(false, false, false);
    }
}

/// Prevents Windows screen & system sleep while enabled (Caffeine / Anti-Tidur).
pub fn set_keep_awake(enabled: bool) {
    unsafe {
        let flags = if enabled {
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
        } else {
            ES_CONTINUOUS
        };
        let _ = SetThreadExecutionState(flags);
    }
}

pub fn play_notification_chime() {
    unsafe {
        let alias: Vec<u16> = "SystemNotification\0".encode_utf16().collect();
        let _ = PlaySoundW(PCWSTR(alias.as_ptr()), None, SND_ALIAS | SND_ASYNC);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Audio Output Device Switcher (IPolicyConfig COM) & Per-App Volume Mixer
// ─────────────────────────────────────────────────────────────────────────────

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

#[derive(Debug, Clone)]
pub struct AudioOutputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone)]
pub struct AppAudioSession {
    pub pid: u32,
    pub name: String,
    pub volume: f32,
    pub muted: bool,
}

pub fn list_audio_outputs() -> Vec<AudioOutputDevice> {
    let _com = ComGuard::init();
    use windows::core::Interface;
    use windows::Win32::Media::Audio::DEVICE_STATE_ACTIVE;

    #[repr(C)]
    struct RawPropertyKey {
        fmtid: GUID,
        pid: u32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct RawPropVariant {
        vt: u16,
        r1: u16,
        r2: u16,
        r3: u16,
        pwsz: *const u16,
        pad: usize,
    }
    #[link(name = "ole32")]
    extern "system" {
        fn PropVariantClear(pvar: *mut RawPropVariant) -> i32;
    }
    #[repr(C)]
    struct IMMDeviceRawVtbl {
        qi: usize,
        add_ref: usize,
        release: usize,
        activate: usize,
        open_property_store: unsafe extern "system" fn(
            *mut std::ffi::c_void,
            u32,
            *mut *mut std::ffi::c_void,
        ) -> windows::core::HRESULT,
    }
    #[repr(C)]
    struct IPropertyStoreRawVtbl {
        qi: usize,
        add_ref: usize,
        release: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32,
        get_count: usize,
        get_at: usize,
        get_value: unsafe extern "system" fn(
            *mut std::ffi::c_void,
            *const RawPropertyKey,
            *mut RawPropVariant,
        ) -> windows::core::HRESULT,
    }
    #[repr(C)]
    struct ComObj<V> {
        vtbl: *const V,
    }

    const PKEY_FRIENDLY_NAME: RawPropertyKey = RawPropertyKey {
        fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
        pid: 14,
    };

    let mut out = Vec::new();
    unsafe {
        let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return out;
        };
        let default_id = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .ok()
            .and_then(|d| d.GetId().ok())
            .map(|pw| {
                let s = pw.to_string().unwrap_or_default();
                CoTaskMemFree(Some(pw.0 as *const _));
                s
            })
            .unwrap_or_default();

        let Ok(coll) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return out;
        };
        let count = coll.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(dev) = coll.Item(i) else { continue };
            let Ok(id_pw) = dev.GetId() else { continue };
            let id = id_pw.to_string().unwrap_or_default();
            CoTaskMemFree(Some(id_pw.0 as *const _));
            if id.is_empty() {
                continue;
            }
            let mut name = String::new();
            let dev_raw = dev.as_raw();
            let dev_vtbl = &*(*(dev_raw as *mut ComObj<IMMDeviceRawVtbl>)).vtbl;
            let mut store_raw: *mut std::ffi::c_void = std::ptr::null_mut();
            if (dev_vtbl.open_property_store)(dev_raw, 0, &mut store_raw).is_ok()
                && !store_raw.is_null()
            {
                let st_vtbl = &*(*(store_raw as *mut ComObj<IPropertyStoreRawVtbl>)).vtbl;
                let mut pv = RawPropVariant::default();
                if (st_vtbl.get_value)(store_raw, &PKEY_FRIENDLY_NAME, &mut pv).is_ok() {
                    if pv.vt == 31 && !pv.pwsz.is_null() {
                        if let Ok(s) = PCWSTR(pv.pwsz).to_string() {
                            if !s.trim().is_empty() {
                                name = s.trim().to_string();
                            }
                        }
                    }
                    let _ = PropVariantClear(&mut pv);
                }
                let _ = (st_vtbl.release)(store_raw);
            }
            if name.is_empty() {
                name = format!("Speaker {}", i + 1);
            }
            let is_default = id == default_id;
            out.push(AudioOutputDevice { id, name, is_default });
        }
    }
    out
}

/// Switches Windows default playback audio endpoint via `IPolicyConfig` COM interface (`<1ms`).
pub fn set_default_audio_output(device_id: &str) -> bool {
    let _com = ComGuard::init();
    #[repr(C)]
    struct IPolicyConfigVtbl {
        // IUnknown (3)
        query_interface: usize,
        add_ref: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32,
        release: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32,
        // IPolicyConfig slots 3..12
        pad: [usize; 10],
        set_default_endpoint:
            unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, u32) -> windows::core::HRESULT,
    }
    #[repr(C)]
    struct RawComPtr {
        vtbl: *const IPolicyConfigVtbl,
    }

    const CLSID_POLICY_CONFIG_CLIENT: GUID =
        GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const IID_IPOLICY_CONFIG: GUID =
        GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

    let wide_id: Vec<u16> = device_id.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut raw_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        let hr = windows::Win32::System::Com::CoCreateInstance(
            &CLSID_POLICY_CONFIG_CLIENT,
            None,
            CLSCTX_ALL,
        )
        .and_then(|unk: windows::core::IUnknown| {
            use windows::core::Interface;
            unk.query(&IID_IPOLICY_CONFIG, &mut raw_ptr).ok()
        });
        if hr.is_err() || raw_ptr.is_null() {
            return false;
        }
        let obj = raw_ptr as *mut RawComPtr;
        let vtbl = &*(*obj).vtbl;
        // Set for eConsole (0), eMultimedia (1), and eCommunications (2)
        let ok0 = (vtbl.set_default_endpoint)(raw_ptr, PCWSTR(wide_id.as_ptr()), 0).is_ok();
        let _ = (vtbl.set_default_endpoint)(raw_ptr, PCWSTR(wide_id.as_ptr()), 1);
        let _ = (vtbl.set_default_endpoint)(raw_ptr, PCWSTR(wide_id.as_ptr()), 2);
        let _ = (vtbl.release)(raw_ptr);
        ok0
    }
}

fn process_friendly_name(pid: u32) -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    if pid == 0 {
        return None;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 260];
        let mut sz = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut sz).is_ok();
        let _ = CloseHandle(h);
        if !ok || sz == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..sz as usize]);
        let stem = std::path::Path::new(&full)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("App");
        let mut chars = stem.chars();
        let pretty = match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => "App".to_string(),
        };
        Some(pretty)
    }
}

pub fn list_app_audio_sessions() -> Vec<AppAudioSession> {
    let _com = ComGuard::init();
    use windows::core::Interface;
    use windows::Win32::Media::Audio::{
        IAudioSessionControl2, IAudioSessionManager2, ISimpleAudioVolume,
    };
    let mut sessions = Vec::new();
    let my_pid = std::process::id();
    unsafe {
        let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return sessions;
        };
        let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) else {
            return sessions;
        };
        let Ok(mgr) = dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            return sessions;
        };
        let Ok(enum_sess) = mgr.GetSessionEnumerator() else {
            return sessions;
        };
        let count = enum_sess.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(ctrl) = enum_sess.GetSession(i) else { continue };
            let Ok(ctrl2): Result<IAudioSessionControl2, _> = ctrl.cast() else { continue };
            let pid = ctrl2.GetProcessId().unwrap_or(0);
            if pid == 0 || pid == my_pid {
                continue;
            }
            if sessions.iter().any(|s: &AppAudioSession| s.pid == pid) {
                continue;
            }
            let Ok(vol_if): Result<ISimpleAudioVolume, _> = ctrl.cast() else { continue };
            let volume = vol_if.GetMasterVolume().unwrap_or(1.0).clamp(0.0, 1.0);
            let muted = vol_if.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            let Some(name) = process_friendly_name(pid) else { continue };
            sessions.push(AppAudioSession {
                pid,
                name,
                volume,
                muted,
            });
            if sessions.len() >= 4 {
                break;
            }
        }
    }
    sessions
}

pub fn set_app_session_volume(target_pid: u32, scalar: f32) {
    let _com = ComGuard::init();
    use windows::core::Interface;
    use windows::Win32::Media::Audio::{
        IAudioSessionControl2, IAudioSessionManager2, ISimpleAudioVolume,
    };
    let v = scalar.clamp(0.0, 1.0);
    unsafe {
        let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return;
        };
        let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) else {
            return;
        };
        let Ok(mgr) = dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            return;
        };
        let Ok(enum_sess) = mgr.GetSessionEnumerator() else {
            return;
        };
        let count = enum_sess.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(ctrl) = enum_sess.GetSession(i) else { continue };
            let Ok(ctrl2): Result<IAudioSessionControl2, _> = ctrl.cast() else { continue };
            if ctrl2.GetProcessId().unwrap_or(0) == target_pid {
                if let Ok(vol_if) = ctrl.cast::<ISimpleAudioVolume>() {
                    let _ = vol_if.SetMasterVolume(v, std::ptr::null());
                    if v > 0.01 {
                        let _ = vol_if.SetMute(false, std::ptr::null());
                    }
                }
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Windows Power Plan Switcher (Power Saver / Balanced / High Performance)
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerPlanMode {
    Saver,
    Balanced,
    Performance,
}

const GUID_PLAN_SAVER: GUID = GUID::from_u128(0xa1841308_3541_4fab_bc81_f71556f20b4a);
const GUID_PLAN_BALANCED: GUID = GUID::from_u128(0x381b4222_f694_41f0_9685_ff5bb260df2e);
const GUID_PLAN_PERF: GUID = GUID::from_u128(0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c);

impl PowerPlanMode {
    pub fn next(self) -> Self {
        match self {
            Self::Saver => Self::Balanced,
            Self::Balanced => Self::Performance,
            Self::Performance => Self::Saver,
        }
    }

    pub fn label(self, id: bool) -> &'static str {
        match (self, id) {
            (Self::Saver, true) => "Hemat Daya",
            (Self::Saver, false) => "Power Saver",
            (Self::Balanced, true) => "Seimbang",
            (Self::Balanced, false) => "Balanced",
            (Self::Performance, true) => "Performa",
            (Self::Performance, false) => "Performance",
        }
    }

    fn guid(self) -> GUID {
        match self {
            Self::Saver => GUID_PLAN_SAVER,
            Self::Balanced => GUID_PLAN_BALANCED,
            Self::Performance => GUID_PLAN_PERF,
        }
    }
}

pub fn get_active_power_plan() -> PowerPlanMode {
    use windows::Win32::Foundation::LocalFree;
    use windows::Win32::Foundation::HLOCAL;
    use windows::Win32::System::Power::PowerGetActiveScheme;
    unsafe {
        let mut pguid: *mut GUID = std::ptr::null_mut();
        if PowerGetActiveScheme(None, &mut pguid).is_ok() && !pguid.is_null() {
            let g = *pguid;
            let _ = LocalFree(HLOCAL(pguid as *mut _));
            if g == GUID_PLAN_SAVER {
                return PowerPlanMode::Saver;
            } else if g == GUID_PLAN_PERF {
                return PowerPlanMode::Performance;
            }
        }
    }
    PowerPlanMode::Balanced
}

pub fn set_active_power_plan(mode: PowerPlanMode) -> bool {
    use windows::Win32::System::Power::PowerSetActiveScheme;
    let g = mode.guid();
    unsafe { PowerSetActiveScheme(None, Some(&g)).is_ok() }
}
