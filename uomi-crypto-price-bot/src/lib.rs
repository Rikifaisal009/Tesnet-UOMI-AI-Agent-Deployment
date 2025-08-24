
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

// ---------- Types for IO ----------
#[derive(Deserialize)]
struct PriceRequest {
    /// Asset symbol, e.g., "BTC", "ETH"
    symbol: String,
}

#[derive(Serialize)]
struct PriceResponse {
    symbol: String,
    price: f64,
    currency: String,
    timestamp: String,
    note: String,
}

/// Process function exported to WASM.
/// Input: JSON string matching `PriceRequest`
/// Output: JSON string of `PriceResponse`
#[wasm_bindgen]
pub fn process(input: &str) -> String {
    // Parse input JSON
    let req: PriceRequest = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(_) => {
            return serde_json::json!({
                "error": "Invalid JSON input. Expect: {\"symbol\":\"BTC\"}"
            }).to_string();
        }
    };

    // Static lookup table (no external HTTP, deterministic for chain contexts)
    let price = match req.symbol.to_uppercase().as_str() {
        "BTC" => 68000.0,
        "ETH" => 3500.0,
        "SOL" => 150.0,
        "BNB" => 600.0,
        "ARB" => 0.9,
        "OP"  => 1.9,
        _ => 0.0,
    };

    // Timestamp in RFC3339
    let now = OffsetDateTime::now_utc().format(&Rfc3339).unwrap_or_else(|_| "1970-01-01T00:00:00Z".into());

    // Compose response
    let resp = PriceResponse {
        symbol: req.symbol.to_uppercase(),
        price,
        currency: "USD".into(),
        timestamp: now,
        note: "Static demo price (no HTTP). Replace with oracle/API in production.".into(),
    };

    serde_json::to_string(&resp).unwrap_or_else(|_| "{\"error\":\"serialization\"}".into())
}
