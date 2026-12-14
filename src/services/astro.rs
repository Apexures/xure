use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDateTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub weekday: u32, // 0 = Sun .. 6 = Sat
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl LocalDateTime {
    pub fn now() -> Self {
        let st: SYSTEMTIME = unsafe { GetLocalTime() };
        Self {
            year: st.wYear as i32,
            month: st.wMonth as u32,
            day: st.wDay as u32,
            weekday: st.wDayOfWeek as u32,
            hour: st.wHour as u32,
            minute: st.wMinute as u32,
            second: st.wSecond as u32,
        }
    }

    pub fn utc_now() -> Self {
        let st: SYSTEMTIME = unsafe { GetSystemTime() };
        Self {
            year: st.wYear as i32,
            month: st.wMonth as u32,
            day: st.wDay as u32,
            weekday: st.wDayOfWeek as u32,
            hour: st.wHour as u32,
            minute: st.wMinute as u32,
            second: st.wSecond as u32,
        }
    }

    pub fn date_key(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn hhmm(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    pub fn minutes_since_midnight(&self) -> i32 {
        (self.hour * 60 + self.minute) as i32
    }
}

pub fn month_full(m: u32, id: bool) -> &'static str {
    if id {
        match m {
            1 => "Januari", 2 => "Februari", 3 => "Maret", 4 => "April",
            5 => "Mei", 6 => "Juni", 7 => "Juli", 8 => "Agustus",
            9 => "September", 10 => "Oktober", 11 => "November", _ => "Desember",
        }
    } else {
        match m {
            1 => "January", 2 => "February", 3 => "March", 4 => "April",
            5 => "May", 6 => "June", 7 => "July", 8 => "August",
            9 => "September", 10 => "October", 11 => "November", _ => "December",
        }
    }
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(year) { 29 } else { 28 },
        _ => 30,
    }
}

/// Howard Hinnant's civil-to-days algorithm (days since 1970-01-01).
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let month = month.clamp(1, 12);
    let day = day.clamp(1, days_in_month(year, month));
    let y = year as i64 - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + (doe as i64) - 719468
}

pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m as u32, d as u32)
}

/// 0 = Sunday .. 6 = Saturday.
pub fn weekday_of_date(year: i32, month: u32, day: u32) -> u32 {
    let days = days_from_civil(year, month, day);
    ((days + 4).rem_euclid(7)) as u32
}

/// Returns the 7 days (Mon..Sun) of the week containing `now`, localized.
pub fn week_strip(now: LocalDateTime, id: bool) -> [(char, u32, bool); 7] {
    let today_days = days_from_civil(now.year, now.month, now.day);
    // Monday offset: Mon=0 .. Sun=6
    let mon_offset = ((now.weekday as i64) + 6) % 7;
    let labels = if id {
        ['S', 'S', 'R', 'K', 'J', 'S', 'M']
    } else {
        ['M', 'T', 'W', 'T', 'F', 'S', 'S']
    };
    let mut out = [('M', 1, false); 7];
    for i in 0..7 {
        let (_, _, d) = civil_from_days(today_days - mon_offset + i as i64);
        out[i] = (labels[i], d, i as i64 == mon_offset);
    }
    out
}

pub fn days_until(now: LocalDateTime, target_year: i32, target_month: u32, target_day: u32) -> i64 {
    let cur = days_from_civil(now.year, now.month, now.day);
    let tgt = days_from_civil(target_year, target_month, target_day);
    tgt - cur
}

/// Formats world clock time for a given UTC offset in hours (e.g., +9.0 for Tokyo, -5.0 for New York).
pub fn world_clock_hhmm(utc: LocalDateTime, offset_hours: f32) -> String {
    let safe_off = if offset_hours.is_finite() {
        offset_hours.clamp(-14.0, 14.0)
    } else {
        0.0
    };
    let utc_mins = (utc.hour as i32) * 60 + (utc.minute as i32);
    let off_mins = (safe_off * 60.0).round() as i32;
    let local_mins = (utc_mins + off_mins).rem_euclid(1440);
    format!("{:02}:{:02}", local_mins / 60, local_mins % 60)
}

#[derive(Debug, Clone)]
pub struct MoonPhaseInfo {
    pub phase_idx: u8,
    pub illumination_pct: u32,
    pub days_to_full_moon: u32,
    pub phase_fraction: f64, // 0.0 = New, 0.5 = Full
}

/// Offline lunar phase calculation using synodic period (29.53058867 days) from J2000 new moon epoch.
pub fn moon_phase(year: i32, month: u32, day: u32) -> MoonPhaseInfo {
    const SYNODIC_MONTH: f64 = 29.53058867;
    // Known new moon: 2000-01-06 18:14 UTC -> days_from_civil(2000,1,6) + 0.7597
    let ref_days = days_from_civil(2000, 1, 6) as f64 + 0.7597;
    let cur_days = days_from_civil(year, month, day) as f64 + 0.5;
    let age = (cur_days - ref_days).rem_euclid(SYNODIC_MONTH);
    let frac = age / SYNODIC_MONTH;
    let illum = ((1.0 - (frac * std::f64::consts::TAU).cos()) * 0.5 * 100.0).round() as u32;

    let full_age = SYNODIC_MONTH * 0.5;
    let days_to_full = if age <= full_age {
        (full_age - age).round() as u32
    } else {
        (SYNODIC_MONTH - age + full_age).round() as u32
    };

    let phase_idx = if frac < 0.03 || frac >= 0.97 {
        0
    } else if frac < 0.22 {
        1
    } else if frac < 0.28 {
        2
    } else if frac < 0.47 {
        3
    } else if frac < 0.53 {
        4
    } else if frac < 0.72 {
        5
    } else if frac < 0.78 {
        6
    } else {
        7
    };

    MoonPhaseInfo {
        phase_idx,
        illumination_pct: illum.min(100),
        days_to_full_moon: days_to_full,
        phase_fraction: frac,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_math_is_accurate() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(weekday_of_date(2026, 12, 10), 4); // Thursday
        assert_eq!(civil_from_days(days_from_civil(2026, 12, 10)), (2026, 12, 10));
    }

    #[test]
    fn moon_phase_bounds() {
        let mp = moon_phase(2026, 12, 10);
        assert!(mp.illumination_pct <= 100);
        assert!(mp.days_to_full_moon <= 30);
    }
}
