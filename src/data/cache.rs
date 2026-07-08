use web_sys::Storage;
use crate::data::models::PortfolioData;

const CACHE_KEY: &str = "danielpos178_portfolio_cache";
const TTL_SECONDS: u64 = 3600; // 1 hour expiration

pub fn get_storage() -> Result<Storage, String> {
    let window = web_sys::window().ok_or("No global window object found")?;
    window
        .local_storage()
        .map_err(|e| format!("{:?}", e))?
        .ok_or("localStorage is disabled or unavailable".into())
}

pub fn get_cached_data() -> Option<PortfolioData> {
    let storage = get_storage().ok()?;
    let cached_str = storage.get_item(CACHE_KEY).ok()??;
    let data: PortfolioData = serde_json::from_str(&cached_str).ok()?;

    let current_time = (js_sys::Date::now() / 1000.0) as u64;
    if current_time > data.fetched_at + TTL_SECONDS {
        // Cache expired
        None
    } else {
        Some(data)
    }
}

pub fn save_cache(data: &PortfolioData) -> Result<(), String> {
    let storage = get_storage()?;
    let serialized = serde_json::to_string(data).map_err(|e| e.to_string())?;
    storage
        .set_item(CACHE_KEY, &serialized)
        .map_err(|e| format!("{:?}", e))
}
