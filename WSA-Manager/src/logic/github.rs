use anyhow::{Result, Context};
use reqwest::header::USER_AGENT;
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Release {
    pub tag_name: String,
    pub name: String,
    pub html_url: String,
    pub assets: Vec<Asset>,
    pub body: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

pub async fn get_latest_release() -> Result<Release> {
    let client = reqwest::Client::new();
    let url = "https://api.github.com/repos/Transwarpcom/WSABuilds/releases/latest";
    
    let response = client.get(url)
        .header(USER_AGENT, "WSA-Manager")
        .send()
        .await
        .context("Failed to send request to GitHub API")?;

    if !response.status().is_success() {
         return Err(anyhow::anyhow!("GitHub API returned status: {}", response.status()));
    }

    let release = response.json::<Release>().await
        .context("Failed to parse GitHub Release JSON")?;
        
    Ok(release)
}
