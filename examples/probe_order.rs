//! Fetch one order with `GET /v1/order/{id}` and print the raw response body.
//!
//! Bypasses every SDK type and prints exactly what the server sent, to be saved
//! as a test fixture. The `Order` type was designed from three such captures
//! (`tests/fixtures/order_retrieve_*.json`); rerun this when the gateway may
//! have changed the shape, and compare.
//!
//! Read-only: it places nothing. Give it the id of an order you already have,
//! ideally one that has (partially) filled, so the fill field carries a nonzero
//! value and cannot be confused with a default.
//!
//! ```sh
//! export POLYMARKET_US_KEY_ID="your-key-id"
//! export POLYMARKET_US_SECRET_KEY="your-base64-secret"
//! cargo run --example probe_order -- <order-id> > tests/fixtures/order_retrieve.json
//! ```
//!
//! The body goes to stdout untouched; the status line goes to stderr.

use polymarket_us::UsAuth;

const DEFAULT_API_BASE_URL: &str = "https://api.polymarket.us";

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let order_id = std::env::args()
        .nth(1)
        .expect("usage: probe_order <order-id>");
    let base = std::env::var("POLYMARKET_US_API_BASE_URL")
        .unwrap_or_else(|_| DEFAULT_API_BASE_URL.to_string());

    let auth = UsAuth::from_env()?;
    let path = format!("/v1/order/{order_id}");

    let mut request = reqwest::Client::new().get(format!("{base}{path}"));
    for (name, value) in auth.signed_headers("GET", &path) {
        request = request.header(name, value);
    }

    let response = request.send().await?;
    eprintln!("HTTP {}", response.status());
    print!("{}", response.text().await?);
    Ok(())
}
