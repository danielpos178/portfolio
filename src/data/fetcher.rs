use gloo_net::http::Request;
use crate::data::cache::{get_cached_data, save_cache};
use crate::data::models::PortfolioData;

pub async fn fetch_portfolio_data() -> Result<PortfolioData, String> {
    // 1. Check client-side localStorage cache first
    if let Some(cached_data) = get_cached_data() {
        web_sys::console::log_1(&"Loaded portfolio data from local cache.".into());
        return Ok(cached_data);
    }

    // 2. Fetch bundled static/data.json fallback snapshot
    web_sys::console::log_1(&"Fetching static data snapshot from ./static/data.json...".into());
    let resp = Request::get("./static/data.json")
        .send()
        .await
        .map_err(|e| format!("Network request failed: {:?}", e))?;

    if !resp.ok() {
        return Err(format!("Server returned HTTP status {}", resp.status()));
    }

    let json_text = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read text payload: {:?}", e))?;

    let data: PortfolioData = serde_json::from_str(&json_text)
        .map_err(|e| format!("JSON deserialization error: {:?}", e))?;

    // Save to localStorage for instant subsequent loads
    let _ = save_cache(&data);

    Ok(data)
}
