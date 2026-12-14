use std::time::Instant;

use windows::core::{GUID, PCWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
    SetupDiGetDevicePropertyW, DIGCF_ALLCLASSES, DIGCF_PRESENT, SP_DEVINFO_DATA,
};
use windows::Win32::Devices::Properties::{
    DEVPKEY_Device_FriendlyName, DEVPROPTYPE, DEVPROPKEY,
};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CAPITAL, VK_NUMLOCK};

pub const NET_HISTORY_LEN: usize = 24;

#[derive(Debug, Clone, Copy)]
pub struct SystemMetrics {
    pub cpu_pct: u32,
    pub ram_pct: u32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub mic_active: bool,
    pub cam_active: bool,
    pub net_down_bps: u64,
    pub net_up_bps: u64,
    pub net_history: [f32; NET_HISTORY_LEN],
}

impl Default for SystemMetrics {
    fn default() -> Self {
        Self {
            cpu_pct: 0,
            ram_pct: 0,
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            mic_active: false,
            cam_active: false,
            net_down_bps: 0,
            net_up_bps: 0,
            net_history: [0.0; NET_HISTORY_LEN],
        }
    }
}

pub struct TelemetryMonitor {
    prev_idle: u64,
    prev_kernel: u64,
    prev_user: u64,
    initialized: bool,
    prev_in_bytes: u64,
    prev_out_bytes: u64,
    prev_net_time: Option<Instant>,
    net_history: [f32; NET_HISTORY_LEN],
}

impl TelemetryMonitor {
    pub fn new() -> Self {
        Self {
            prev_idle: 0,
            prev_kernel: 0,
            prev_user: 0,
            initialized: false,
            prev_in_bytes: 0,
            prev_out_bytes: 0,
            prev_net_time: None,
            net_history: [0.0; NET_HISTORY_LEN],
        }
    }

    pub fn sample(&mut self) -> SystemMetrics {
        let cpu_pct = self.sample_cpu();
        let (ram_pct, ram_used_gb, ram_total_gb) = sample_ram();
        let mic_active = is_device_in_use("microphone");
        let cam_active = is_device_in_use("webcam");
        let (net_down_bps, net_up_bps) = self.sample_network();
        SystemMetrics {
            cpu_pct,
            ram_pct,
            ram_used_gb,
            ram_total_gb,
            mic_active,
            cam_active,
            net_down_bps,
            net_up_bps,
            net_history: self.net_history,
        }
    }

    fn sample_network(&mut self) -> (u64, u64) {
        let (cur_in, cur_out) = total_network_octets();
        let now = Instant::now();
        let (down, up) = if let Some(prev_t) = self.prev_net_time {
            let secs = now.duration_since(prev_t).as_secs_f64().max(0.25);
            let d = (cur_in.saturating_sub(self.prev_in_bytes) as f64 / secs) as u64;
            let u = (cur_out.saturating_sub(self.prev_out_bytes) as f64 / secs) as u64;
            (d, u)
        } else {
            (0, 0)
        };
        self.prev_in_bytes = cur_in;
        self.prev_out_bytes = cur_out;
        self.prev_net_time = Some(now);

        // Push log-scaled normalized download speed into 24-sample sparkline ring
        self.net_history.rotate_left(1);
        let kbps = (down as f32) / 1024.0;
        let norm = ((1.0 + kbps / 18.0).ln() / 7.5).clamp(0.0, 1.0);
        self.net_history[NET_HISTORY_LEN - 1] = norm;

        (down, up)
    }

    fn sample_cpu(&mut self) -> u32 {
        unsafe {
            let mut idle = FILETIME::default();
            let mut kernel = FILETIME::default();
            let mut user = FILETIME::default();
            if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_err() {
                return 0;
            }
            let i = ft_u64(idle);
            let k = ft_u64(kernel);
            let u = ft_u64(user);
            if !self.initialized {
                self.prev_idle = i;
                self.prev_kernel = k;
                self.prev_user = u;
                self.initialized = true;
                return 0;
            }
            let di = i.saturating_sub(self.prev_idle);
            let dk = k.saturating_sub(self.prev_kernel);
            let du = u.saturating_sub(self.prev_user);
            self.prev_idle = i;
            self.prev_kernel = k;
            self.prev_user = u;

            let total = dk.saturating_add(du);
            if total == 0 {
                return 0;
            }
            let busy = total.saturating_sub(di);
            (((busy as f64 / total as f64) * 100.0).round() as u32).min(100)
        }
    }
}

fn ft_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn sample_ram() -> (u32, f32, f32) {
    unsafe {
        let mut ms = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut ms).is_ok() && ms.ullTotalPhys > 0 {
            let total_gb = ms.ullTotalPhys as f32 / (1024.0 * 1024.0 * 1024.0);
            let used_gb =
                ms.ullTotalPhys.saturating_sub(ms.ullAvailPhys) as f32 / (1024.0 * 1024.0 * 1024.0);
            return (ms.dwMemoryLoad.min(100), used_gb, total_gb);
        }
    }
    (0, 0.0, 0.0)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Checks Windows Privacy ConsentStore (`LastUsedTimeStop == 0` while `LastUsedTimeStart > 0`)
/// to detect active microphone or webcam usage across both Win32 & UWP apps (like macOS privacy dots).
fn is_device_in_use(device: &str) -> bool {
    let base = format!(
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\{device}"
    );
    check_consent_key(&base) || check_consent_key(&format!("{base}\\NonPackaged"))
}

fn check_consent_key(path: &str) -> bool {
    unsafe {
        let mut root = HKEY::default();
        let wpath = wide(path);
        if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(wpath.as_ptr()), 0, KEY_READ, &mut root).is_err() {
            return false;
        }
        let mut idx = 0u32;
        let mut active = false;
        let mut name_buf = [0u16; 260];
        loop {
            let mut name_len = name_buf.len() as u32;
            let res = RegEnumKeyExW(
                root,
                idx,
                windows::core::PWSTR(name_buf.as_mut_ptr()),
                &mut name_len,
                None,
                windows::core::PWSTR::null(),
                None,
                None,
            );
            if res.is_err() {
                break;
            }
            idx += 1;
            let sub = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            if sub == "NonPackaged" {
                continue;
            }
            let full_sub = wide(&sub);
            let mut child = HKEY::default();
            if RegOpenKeyExW(root, PCWSTR(full_sub.as_ptr()), 0, KEY_READ, &mut child).is_ok() {
                let start = query_qword(child, "LastUsedTimeStart").unwrap_or(0);
                let stop = query_qword(child, "LastUsedTimeStop").unwrap_or(1);
                let _ = RegCloseKey(child);
                if start > 0 && stop == 0 {
                    active = true;
                    break;
                }
            }
        }
        let _ = RegCloseKey(root);
        active
    }
}

unsafe fn query_qword(hkey: HKEY, name: &str) -> Option<u64> {
    let wname = wide(name);
    let mut val = 0u64;
    let mut len = std::mem::size_of::<u64>() as u32;
    let ok = RegQueryValueExW(
        hkey,
        PCWSTR(wname.as_ptr()),
        None,
        None,
        Some(&mut val as *mut u64 as *mut u8),
        Some(&mut len),
    );
    if ok.is_ok() && len == 8 {
        Some(val)
    } else {
        None
    }
}

/// Returns `(caps_lock_on, num_lock_on)` via zero-cost Win32 `GetKeyState`.
pub fn get_lock_key_states() -> (bool, bool) {
    unsafe {
        let caps = (GetKeyState(VK_CAPITAL.0 as i32) & 1) != 0;
        let num = (GetKeyState(VK_NUMLOCK.0 as i32) & 1) != 0;
        (caps, num)
    }
}

/// Formats bytes/sec into a crisp human-readable network speed string.
pub fn format_net_speed(bps: u64) -> String {
    if bps >= 1024 * 1024 {
        format!("{:.1} MB/s", bps as f64 / (1024.0 * 1024.0))
    } else if bps >= 1024 {
        format!("{} KB/s", bps / 1024)
    } else {
        format!("{bps} B/s")
    }
}

fn total_network_octets() -> (u64, u64) {
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            return (0, 0);
        }
        let num = (*table).NumEntries as usize;
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), num);
        let mut rx = 0u64;
        let mut tx = 0u64;
        for row in rows {
            // Skip software loopback (Type 24) and inactive interfaces
            if row.Type == 24 || row.OperStatus != IfOperStatusUp {
                continue;
            }
            if row.InterfaceAndOperStatusFlags._bitfield & 0x01 == 0 {
                // Non-hardware virtual adapter filter — keep Ethernet/Wi-Fi physical NICs
                continue;
            }
            rx = rx.saturating_add(row.InOctets);
            tx = tx.saturating_add(row.OutOctets);
        }
        FreeMibTable(table as *const _);
        (rx, tx)
    }
}

/// Official Windows 10/11 DEVPKEY_Bluetooth_Battery (`{104EA319-6EE2-4701-BD47-8DDBF425BBE5}`, pid 2).
const DEVPKEY_BT_BATTERY: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104EA319_6EE2_4701_BD47_8DDBF425BBE5),
    pid: 2,
};

/// Queries connected Bluetooth audio/peripheral battery percentages (TWS earbuds, headsets, mice).
pub fn query_bluetooth_batteries() -> Vec<(String, u8)> {
    let mut out = Vec::new();
    unsafe {
        let Ok(hdev) = SetupDiGetClassDevsW(None, PCWSTR::null(), None, DIGCF_PRESENT | DIGCF_ALLCLASSES)
        else {
            return out;
        };
        let mut idx = 0u32;
        let mut info = SP_DEVINFO_DATA {
            cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        while SetupDiEnumDeviceInfo(hdev, idx, &mut info).is_ok() {
            idx += 1;
            let mut prop_type = DEVPROPTYPE(0);
            let mut bat_buf = [0u8; 4];
            let mut req = 0u32;
            if SetupDiGetDevicePropertyW(
                hdev,
                &info,
                &DEVPKEY_BT_BATTERY,
                &mut prop_type,
                Some(&mut bat_buf),
                Some(&mut req),
                0,
            )
            .is_ok()
                && req >= 1
                && bat_buf[0] <= 100
            {
                let pct = bat_buf[0];
                let mut name_buf = [0u8; 256];
                let mut name_req = 0u32;
                let mut name_type = DEVPROPTYPE(0);
                let name = if SetupDiGetDevicePropertyW(
                    hdev,
                    &info,
                    &DEVPKEY_Device_FriendlyName,
                    &mut name_type,
                    Some(&mut name_buf),
                    Some(&mut name_req),
                    0,
                )
                .is_ok()
                    && name_req >= 2
                {
                    let u16s: Vec<u16> = name_buf[..(name_req as usize).min(256)]
                        .chunks_exact(2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .take_while(|&v| v != 0)
                        .collect();
                    let s = String::from_utf16_lossy(&u16s);
                    // Strip trailing " Hands-Free AG" / " Avrcp Transport" noise for clean display
                    s.split(" Hands-Free")
                        .next()
                        .unwrap_or(&s)
                        .trim()
                        .to_string()
                } else {
                    "Bluetooth".to_string()
                };
                if !name.is_empty() && !out.iter().any(|(n, _): &(String, u8)| n == &name) {
                    out.push((name, pct));
                }
            }
        }
        let _ = SetupDiDestroyDeviceInfoList(hdev);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_network_speeds_cleanly() {
        assert_eq!(format_net_speed(512), "512 B/s");
        assert_eq!(format_net_speed(256 * 1024), "256 KB/s");
        assert_eq!(format_net_speed(3 * 1024 * 1024 + 512 * 1024), "3.5 MB/s");
    }
}
