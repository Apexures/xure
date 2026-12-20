use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

/// `#21` Foreground application category for Context-Aware App Mood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCategory {
    General,
    Coding,
    Call,
}

pub fn classify_process_name(exe_name: &str) -> AppCategory {
    let low = exe_name.to_ascii_lowercase();
    if [
        "code.exe",
        "code - insiders.exe",
        "cursor.exe",
        "windowsterminal.exe",
        "pwsh.exe",
        "powershell.exe",
        "cmd.exe",
        "idea64.exe",
        "pycharm64.exe",
        "clion64.exe",
        "rustrover64.exe",
        "zed.exe",
        "nvim.exe",
        "devenv.exe",
        "antigravity.exe",
    ]
    .iter()
    .any(|p| low == *p)
    {
        AppCategory::Coding
    } else if [
        "zoom.exe",
        "teams.exe",
        "ms-teams.exe",
        "discord.exe",
        "slack.exe",
        "obs64.exe",
    ]
    .iter()
    .any(|p| low == *p)
    {
        AppCategory::Call
    } else {
        AppCategory::General
    }
}

pub fn foreground_app_category(ignore_hwnd: HWND) -> AppCategory {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || fg == ignore_hwnd {
            return AppCategory::General;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == 0 {
            return AppCategory::General;
        }
        let Ok(proc_h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return AppCategory::General;
        };
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            proc_h,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(proc_h);
        if !ok || len == 0 {
            return AppCategory::General;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        let base = full.rsplit(['\\', '/']).next().unwrap_or(&full);
        classify_process_name(base)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_coding_and_call_apps() {
        assert_eq!(classify_process_name("Code.exe"), AppCategory::Coding);
        assert_eq!(classify_process_name("WindowsTerminal.exe"), AppCategory::Coding);
        assert_eq!(classify_process_name("Discord.exe"), AppCategory::Call);
        assert_eq!(classify_process_name("chrome.exe"), AppCategory::General);
    }
}
