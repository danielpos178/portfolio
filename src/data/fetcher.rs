use gloo_net::http::Request;
use crate::data::cache::{get_cached_data, save_cache};
use crate::data::models::{Platform, PortfolioData, Repository};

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

pub async fn fetch_live_readme(repo: &Repository) -> Result<String, String> {
    match repo.platform {
        Platform::GitHub => {
            let main_url = format!(
                "https://raw.githubusercontent.com/danielpos178/{}/main/README.md",
                repo.name
            );
            if let Ok(resp) = Request::get(&main_url).send().await {
                if resp.ok() {
                    if let Ok(text) = resp.text().await {
                        if !text.trim().is_empty() {
                            return Ok(text);
                        }
                    }
                }
            }

            let master_url = format!(
                "https://raw.githubusercontent.com/danielpos178/{}/master/README.md",
                repo.name
            );
            if let Ok(resp) = Request::get(&master_url).send().await {
                if resp.ok() {
                    if let Ok(text) = resp.text().await {
                        if !text.trim().is_empty() {
                            return Ok(text);
                        }
                    }
                }
            }
        }
        Platform::Codeberg => {
            let cb_url = format!(
                "https://codeberg.org/danielpos178/{}/raw/branch/main/README.md",
                repo.name
            );
            if let Ok(resp) = Request::get(&cb_url).send().await {
                if resp.ok() {
                    if let Ok(text) = resp.text().await {
                        if !text.trim().is_empty() {
                            return Ok(text);
                        }
                    }
                }
            }
        }
    }

    Err(format!(
        "ERROR: No README.md found for repository '{}'.",
        repo.name
    ))
}
