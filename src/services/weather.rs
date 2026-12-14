use serde_json::Value;

use crate::http;

#[derive(Debug, Clone)]
pub struct HourlyPoint {
    pub hour: String,
    pub temp_c: f32,
}

#[derive(Debug, Clone)]
pub struct WeatherData {
    pub city: String,
    pub temp_c: f32,
    pub high_c: f32,
    pub low_c: f32,
    pub symbol_code: String,
    pub humidity: u32,
    pub hourly: Vec<HourlyPoint>,
}

impl Default for WeatherData {
    fn default() -> Self {
        Self {
            city: "Jakarta".into(),
            temp_c: 30.0,
            high_c: 33.0,
            low_c: 25.0,
            symbol_code: "partlycloudy_day".into(),
            humidity: 70,
            hourly: vec![
                HourlyPoint { hour: "+1j".into(), temp_c: 31.0 },
                HourlyPoint { hour: "+2j".into(), temp_c: 32.0 },
                HourlyPoint { hour: "+3j".into(), temp_c: 31.0 },
                HourlyPoint { hour: "+4j".into(), temp_c: 29.0 },
                HourlyPoint { hour: "+5j".into(), temp_c: 28.0 },
                HourlyPoint { hour: "+6j".into(), temp_c: 27.0 },
            ],
        }
    }
}

/// Fetches free weather data + 6-hour forecast curve from MET Norway Locationforecast 2.0.
pub fn fetch_weather(city: &str, lat: f64, lon: f64, tz_offset_hours: f64) -> Result<WeatherData, String> {
    let url = format!(
        "https://api.met.no/weatherapi/locationforecast/2.0/compact?lat={:.4}&lon={:.4}",
        lat, lon
    );
    let resp = http::get(&url, &[("Accept", "application/json")], 10_000)?;
    if resp.status != 200 {
        return Err(format!("MET Norway HTTP {}", resp.status));
    }
    let root: Value = serde_json::from_slice(&resp.body).map_err(|e| format!("JSON err: {e}"))?;
    let series = root
        .pointer("/properties/timeseries")
        .and_then(|v| v.as_array())
        .ok_or("Missing timeseries")?;
    let first = series.first().ok_or("Empty timeseries")?;

    let temp_c = first
        .pointer("/data/instant/details/air_temperature")
        .and_then(|v| v.as_f64())
        .unwrap_or(28.0) as f32;
    let humidity = first
        .pointer("/data/instant/details/relative_humidity")
        .and_then(|v| v.as_f64())
        .unwrap_or(70.0)
        .round() as u32;
    let symbol = first
        .pointer("/data/next_1_hours/summary/symbol_code")
        .or_else(|| first.pointer("/data/next_6_hours/summary/symbol_code"))
        .and_then(|v| v.as_str())
        .unwrap_or("partlycloudy_day");

    let mut high_c = temp_c;
    let mut low_c = temp_c;
    let mut hourly = Vec::with_capacity(6);
    let tz_h = tz_offset_hours.round() as i32;
    for (idx, entry) in series.iter().take(24).enumerate() {
        if let Some(t) = entry
            .pointer("/data/instant/details/air_temperature")
            .and_then(|v| v.as_f64())
        {
            let tf = t as f32;
            if tf > high_c {
                high_c = tf;
            }
            if tf < low_c {
                low_c = tf;
            }
            if idx < 6 {
                // Parse ISO UTC hour "YYYY-MM-DDTHH:MM:SSZ" and shift by city timezone
                let h_label = entry
                    .get("time")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.get(11..13))
                    .and_then(|hh| hh.parse::<i32>().ok())
                    .map(|h| format!("{:02}:00", (h + tz_h).rem_euclid(24)))
                    .unwrap_or_else(|| format!("+{idx}h"));
                hourly.push(HourlyPoint {
                    hour: h_label,
                    temp_c: tf,
                });
            }
        }
    }

    Ok(WeatherData {
        city: city.to_string(),
        temp_c,
        high_c,
        low_c,
        symbol_code: symbol.to_string(),
        humidity,
        hourly,
    })
}
