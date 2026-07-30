use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Platform {
    GitHub,
    Codeberg,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Repository {
    pub name: String,
    pub description: Option<String>,
    pub html_url: String,
    pub stars: u32,
    pub forks: u32,
    pub language: Option<String>,
    pub license: Option<String>,
    pub updated_at: Option<String>,
    pub platform: Platform,
}

impl Repository {
    pub fn formatted_platform(&self) -> &'static str {
        match self.platform {
            Platform::GitHub => "GitHub",
            Platform::Codeberg => "Codeberg",
        }
    }

    pub fn get_language_color(&self) -> &'static str {
        match self.language.as_deref().unwrap_or("").to_lowercase().as_str() {
            "typescript" => "#3178C6",
            "javascript" => "#F7DF1E",
            "rust" => "#DEA584",
            "c++" | "cpp" => "#F34B7D",
            "c" => "#555555",
            "shell" | "bash" => "#89E051",
            "python" => "#3572A5",
            "html" => "#E34C26",
            "css" => "#563D7C",
            "go" => "#00ADD8",
            _ => "#FF6600",
        }
    }

    pub fn formatted_license(&self) -> String {
        match self.license.as_deref() {
            Some(lic) if !lic.trim().is_empty() => format!("[{}]", lic.trim().to_uppercase()),
            _ => "[MIT]".to_string(), // Default open source license tag if unspecified
        }
    }

    pub fn formatted_updated_at(&self) -> String {
        if let Some(ref date) = self.updated_at {
            if date.len() >= 10 {
                return date[..10].to_string();
            }
        }
        "recent".to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserStats {
    pub total_repos: usize,
    pub github_repos: usize,
    pub codeberg_repos: usize,
    pub total_stars: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioData {
    pub fetched_at: u64,
    pub stats: UserStats,
    pub repos: Vec<Repository>,
}
