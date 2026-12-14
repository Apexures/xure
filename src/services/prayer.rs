use serde::{Deserialize, Serialize};

use crate::services::astro::LocalDateTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrayerMethod {
    Kemenag,
    Mwl,
    Isna,
    UmmAlQura,
    Egypt,
}

impl Default for PrayerMethod {
    fn default() -> Self {
        Self::Kemenag
    }
}

impl PrayerMethod {
    pub fn label(self) -> &'static str {
        match self {
            Self::Kemenag => "Kemenag RI",
            Self::Mwl => "MWL",
            Self::Isna => "ISNA",
            Self::UmmAlQura => "Umm al-Qura",
            Self::Egypt => "Egypt",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Kemenag => Self::Mwl,
            Self::Mwl => Self::Isna,
            Self::Isna => Self::UmmAlQura,
            Self::UmmAlQura => Self::Egypt,
            Self::Egypt => Self::Kemenag,
        }
    }

    fn angles(self) -> (f64, f64, Option<f64>, f64) {
        // (fajr_deg, isha_deg, isha_fixed_mins_after_maghrib, ihtiyati_mins)
        match self {
            Self::Kemenag => (20.0, 18.0, None, 2.0),
            Self::Mwl => (18.0, 17.0, None, 0.0),
            Self::Isna => (15.0, 15.0, None, 0.0),
            Self::UmmAlQura => (18.5, 0.0, Some(90.0), 0.0),
            Self::Egypt => (19.5, 17.5, None, 0.0),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PrayerTimes {
    pub fajr_min: i32,
    pub dhuhr_min: i32,
    pub asr_min: i32,
    pub maghrib_min: i32,
    pub isha_min: i32,
}

impl PrayerTimes {
    pub fn entries(&self) -> [(&'static str, i32); 5] {
        [
            ("Subuh", self.fajr_min),
            ("Dzuhur", self.dhuhr_min),
            ("Ashar", self.asr_min),
            ("Maghrib", self.maghrib_min),
            ("Isya", self.isha_min),
        ]
    }

    pub fn entries_en(&self) -> [(&'static str, i32); 5] {
        [
            ("Fajr", self.fajr_min),
            ("Dhuhr", self.dhuhr_min),
            ("Asr", self.asr_min),
            ("Maghrib", self.maghrib_min),
            ("Isha", self.isha_min),
        ]
    }

    /// Returns `(name, time_hhmm, minutes_remaining)` for the upcoming prayer.
    pub fn next_prayer(&self, now: LocalDateTime, id: bool) -> (&'static str, String, i32) {
        let cur = now.minutes_since_midnight();
        let list = if id { self.entries() } else { self.entries_en() };
        for (name, mins) in list {
            if mins > cur {
                return (name, format_mins(mins), mins - cur);
            }
        }
        // Tomorrow's Fajr
        let (name, mins) = list[0];
        let rem = (1440 - cur) + mins;
        (name, format_mins(mins), rem)
    }
}

pub fn format_mins(total_min: i32) -> String {
    let m = total_min.rem_euclid(1440);
    format!("{:02}:{:02}", m / 60, m % 60)
}

pub fn format_countdown_localized(mins_rem: i32, id: bool) -> String {
    let m = mins_rem.max(0);
    let h = m / 60;
    let r = m % 60;
    let hu = if id { 'j' } else { 'h' };
    if h > 0 {
        format!("{h}{hu} {r}m")
    } else {
        format!("{r}m")
    }
}

fn julian_day(year: i32, month: u32, day: u32) -> f64 {
    let (y, m) = if month <= 2 {
        (year - 1, month + 12)
    } else {
        (year, month)
    };
    let a = (y as f64 / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y as f64 + 4716.0)).floor() + (30.6001 * (m as f64 + 1.0)).floor() + day as f64 + b - 1524.5
}

fn sun_position(jd: f64) -> (f64, f64) {
    let d = jd - 2451545.0;
    let g = (357.529 + 0.98560028 * d).rem_euclid(360.0);
    let q = (280.459 + 0.98564736 * d).rem_euclid(360.0);
    let l = (q + 1.915 * g.to_radians().sin() + 0.020 * (2.0 * g).to_radians().sin()).rem_euclid(360.0);
    let e = 23.439 - 0.00000036 * d;

    let ra = (e.to_radians().cos() * l.to_radians().sin())
        .atan2(l.to_radians().cos())
        .to_degrees()
        .rem_euclid(360.0)
        / 15.0;
    let decl = (e.to_radians().sin() * l.to_radians().sin()).asin().to_degrees();
    let mut eqt = q / 15.0 - ra;
    if eqt > 12.0 {
        eqt -= 24.0;
    } else if eqt < -12.0 {
        eqt += 24.0;
    }
    (decl, eqt)
}

fn hour_angle_hours(lat_deg: f64, decl_deg: f64, angle_deg: f64) -> Option<f64> {
    let lat = lat_deg.clamp(-89.9, 89.9).to_radians();
    let decl = decl_deg.to_radians();
    let num = -angle_deg.to_radians().sin() - lat.sin() * decl.sin();
    let den = lat.cos() * decl.cos();
    if den.abs() < 1e-9 {
        return None;
    }
    let ratio = num / den;
    if !ratio.is_finite() || !(-1.0..=1.0).contains(&ratio) {
        return None;
    }
    Some(ratio.acos().to_degrees() / 15.0)
}

fn asr_hour_angle_hours(lat_deg: f64, decl_deg: f64, shadow_factor: f64) -> f64 {
    let lat_clamped = lat_deg.clamp(-89.9, 89.9);
    let diff = (lat_clamped - decl_deg).abs().to_radians();
    let alt = (1.0 / (shadow_factor + diff.tan())).atan();
    let lat = lat_clamped.to_radians();
    let decl = decl_deg.to_radians();
    let den = lat.cos() * decl.cos();
    if den.abs() < 1e-9 {
        return 3.5;
    }
    let ratio = (alt.sin() - lat.sin() * decl.sin()) / den;
    if !ratio.is_finite() {
        return 3.5;
    }
    ratio.clamp(-1.0, 1.0).acos().to_degrees() / 15.0
}

/// Computes offline astronomical prayer times for any latitude, longitude, and timezone offset.
pub fn compute_prayer_times(
    year: i32,
    month: u32,
    day: u32,
    lat: f64,
    lon: f64,
    tz_offset_hours: f64,
    method: PrayerMethod,
) -> PrayerTimes {
    let lat = if lat.is_finite() { lat.clamp(-89.9, 89.9) } else { 0.0 };
    let lon = if lon.is_finite() { lon.clamp(-180.0, 180.0) } else { 0.0 };
    let tz = if tz_offset_hours.is_finite() { tz_offset_hours.clamp(-14.0, 14.0) } else { 0.0 };
    let jd = julian_day(year, month, day) - lon / 360.0;
    let (decl, eqt) = sun_position(jd + 0.5);
    let (fajr_ang, isha_ang, isha_fixed_min, ihtiyati) = method.angles();

    let dhuhr_h = 12.0 + tz - lon / 15.0 - eqt;
    let sun_ha = hour_angle_hours(lat, decl, 0.833).unwrap_or(6.0);
    let sunrise_h = dhuhr_h - sun_ha;
    let sunset_h = dhuhr_h + sun_ha;
    let night_h = (24.0 - (sunset_h - sunrise_h)).clamp(1.0, 23.0);

    // High-latitude fallback (1/7th of night) when sun never drops below twilight angle (e.g., London summer solstice)
    let fajr_h = hour_angle_hours(lat, decl, fajr_ang)
        .map(|ha| dhuhr_h - ha)
        .unwrap_or_else(|| sunrise_h - night_h / 7.0);
    let asr_h = dhuhr_h + asr_hour_angle_hours(lat, decl, 1.0);
    let isha_h = if let Some(fix_m) = isha_fixed_min {
        sunset_h + fix_m / 60.0
    } else {
        hour_angle_hours(lat, decl, isha_ang)
            .map(|ha| dhuhr_h + ha)
            .unwrap_or_else(|| sunset_h + night_h / 7.0)
    };

    let to_min = |h: f64, add_m: f64| -> i32 {
        if !h.is_finite() {
            return 0;
        }
        (((h * 60.0) + add_m).round() as i32).rem_euclid(1440)
    };

    PrayerTimes {
        fajr_min: to_min(fajr_h, ihtiyati),
        dhuhr_min: to_min(dhuhr_h, ihtiyati),
        asr_min: to_min(asr_h, ihtiyati),
        maghrib_min: to_min(sunset_h, ihtiyati),
        isha_min: to_min(isha_h, ihtiyati),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jakarta_prayer_times_are_sane() {
        let pt = compute_prayer_times(2026, 12, 10, -6.2088, 106.8456, 7.0, PrayerMethod::Kemenag);
        // Jakarta Subuh ~04:05-04:20, Dzuhur ~11:45-12:00, Maghrib ~17:55-18:10
        assert!(pt.fajr_min >= 230 && pt.fajr_min <= 280, "fajr={}", format_mins(pt.fajr_min));
        assert!(pt.dhuhr_min >= 690 && pt.dhuhr_min <= 740, "dhuhr={}", format_mins(pt.dhuhr_min));
        assert!(pt.maghrib_min >= 1060 && pt.maghrib_min <= 1110, "maghrib={}", format_mins(pt.maghrib_min));
        assert!(pt.isha_min > pt.maghrib_min);
    }

    #[test]
    fn high_latitude_london_summer_and_polar_are_valid() {
        let london = compute_prayer_times(2026, 6, 21, 51.5074, -0.1278, 1.0, PrayerMethod::Kemenag);
        assert!(london.fajr_min > 0 && london.fajr_min < london.dhuhr_min);
        assert!(london.isha_min > london.maghrib_min && london.isha_min < 1440);
        let polar = compute_prayer_times(2026, 6, 21, 90.0, 0.0, 0.0, PrayerMethod::Mwl);
        assert!((0..1440).contains(&polar.fajr_min));
        assert!((0..1440).contains(&polar.isha_min));
    }

    #[test]
    fn countdown_localization_works() {
        assert_eq!(format_countdown_localized(176, true), "2j 56m");
        assert_eq!(format_countdown_localized(176, false), "2h 56m");
        assert_eq!(format_countdown_localized(42, true), "42m");
    }
}
