use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Platform {
    GitHub,
    Codeberg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repository {
    pub name: String,
    pub description: Option<String>,
    pub html_url: String,
    pub stars: u32,
    pub forks: u32,
    pub language: Option<String>,
    pub platform: Platform,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserStats {
    pub username: String,
    pub total_repos: u32,
    pub total_stars: u32,
    pub github_repos: u32,
    pub codeberg_repos: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioData {
    pub stats: UserStats,
    pub repos: Vec<Repository>,
    pub fetched_at: u64,
}
