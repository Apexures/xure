use serde_json::Value;
use std::collections::HashMap;

use crate::http;

#[derive(Debug, Clone)]
pub struct ExchangeRates {
    /// Rate per 1 USD (e.g. IDR => 16200.0).
    pub per_usd: HashMap<String, f64>,
}

impl Default for ExchangeRates {
    fn default() -> Self {
        let mut m = HashMap::new();
        m.insert("USD".into(), 1.0);
        m.insert("IDR".into(), 16200.0);
        m.insert("EUR".into(), 0.92);
        m.insert("GBP".into(), 0.79);
        m.insert("JPY".into(), 153.0);
        m.insert("SGD".into(), 1.34);
        m.insert("MYR".into(), 4.45);
        m.insert("AUD".into(), 1.54);
        m.insert("KRW".into(), 1390.0);
        m.insert("SAR".into(), 3.75);
        Self { per_usd: m }
    }
}

impl ExchangeRates {
    pub fn convert(&self, amount: f64, from: &str, to: &str) -> Option<f64> {
        if !amount.is_finite() {
            return None;
        }
        let r_from = *self.per_usd.get(&from.to_ascii_uppercase())?;
        let r_to = *self.per_usd.get(&to.to_ascii_uppercase())?;
        if !r_from.is_finite() || !r_to.is_finite() || r_from <= 0.0 || r_to <= 0.0 {
            return None;
        }
        let res = amount * (r_to / r_from);
        res.is_finite().then_some(res)
    }
}

/// Fetches live USD-based rates from open.er-api.com with api.frankfurter.app fallback (both free, no API key).
pub fn fetch_exchange_rates() -> Result<ExchangeRates, String> {
    if let Ok(rates) = fetch_from_er_api() {
        return Ok(rates);
    }
    fetch_from_frankfurter()
}

fn fetch_from_er_api() -> Result<ExchangeRates, String> {
    let resp = http::get("https://open.er-api.com/v6/latest/USD", &[("Accept", "application/json")], 8000)?;
    if resp.status != 200 {
        return Err(format!("er-api HTTP {}", resp.status));
    }
    let root: Value = serde_json::from_slice(&resp.body).map_err(|e| format!("JSON err: {e}"))?;
    let obj = root.get("rates").and_then(|v| v.as_object()).ok_or("Missing rates")?;
    let mut map = HashMap::new();
    map.insert("USD".into(), 1.0);
    for (k, v) in obj {
        if let Some(f) = v.as_f64() {
            if f.is_finite() && f > 0.0 {
                map.insert(k.to_ascii_uppercase(), f);
            }
        }
    }
    if map.len() < 2 {
        return Err("Empty exchange rates".into());
    }
    Ok(ExchangeRates { per_usd: map })
}

fn fetch_from_frankfurter() -> Result<ExchangeRates, String> {
    let resp = http::get(
        "https://api.frankfurter.app/latest?from=USD",
        &[("Accept", "application/json")],
        8000,
    )?;
    if resp.status != 200 {
        return Err(format!("frankfurter HTTP {}", resp.status));
    }
    let root: Value = serde_json::from_slice(&resp.body).map_err(|e| format!("JSON err: {e}"))?;
    let obj = root.get("rates").and_then(|v| v.as_object()).ok_or("Missing rates")?;
    let mut map = HashMap::new();
    map.insert("USD".into(), 1.0);
    for (k, v) in obj {
        if let Some(f) = v.as_f64() {
            if f.is_finite() && f > 0.0 {
                map.insert(k.to_ascii_uppercase(), f);
            }
        }
    }
    if map.len() < 2 {
        return Err("Empty exchange rates".into());
    }
    Ok(ExchangeRates { per_usd: map })
}
