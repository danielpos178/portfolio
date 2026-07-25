use gloo_net::http::Request;
use crate::data::cache::{get_cached_data, save_cache};
use crate::data::models::PortfolioData;

pub async fn fetch_portfolio_data() -> Result<PortfolioData, String> {
    if let Some(cached_data) = get_cached_data() {
        return Ok(cached_data);
    }

    let resp = Request::get("./static/data.json")
        .send()
        .await
        .map_err(|e| format!("network request failed: {:?}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error status {}", resp.status()));
    }

    let json_text = resp
        .text()
        .await
        .map_err(|e| format!("read text payload error: {:?}", e))?;

    let data: PortfolioData = serde_json::from_str(&json_text)
        .map_err(|e| format!("JSON parse error: {:?}", e))?;

    let _ = save_cache(&data);

    Ok(data)
}
