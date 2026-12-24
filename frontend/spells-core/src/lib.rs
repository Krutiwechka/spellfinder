use reqwest::{Client, Error};

use crate::models::SpellSummary;

mod models;

#[derive(Debug, Clone)]
pub struct ApiClient {
    http: reqwest::Client,
    base_url: String,
}

impl ApiClient {
    pub fn build(base_url: impl Into<String>) -> Self {
        Self {
            http: Client::builder().build().expect("Valid client"),
            base_url: base_url.into(),
        }
    }
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn check(resp: reqwest::Response) -> Result<reqwest::Response, Error> {
        if resp.status().is_success() {
            Ok(resp)
        } else {
            resp.error_for_status()
        }
    }
    pub async fn health(&self) -> Result<(), Error> {
        let resp = Self::check(self.http.get("api/v1/health").send().await?).await?;

        let body: models::Health = resp.json().await?;
        assert_eq!(body.status, "ok");
        Ok(())
    }
    pub async fn list_traits(&self) -> Result<Vec<String>, Error> {
        let resp = Self::check(self.http.get("api/v1/traits").send().await?).await?;
        let traits: models::Traits = resp.json().await?;
        Ok(traits.items)
    }
    pub async fn list_spells(&self) -> Result<Vec<SpellSummary>, Error> {
        let resp = Self::check(self.http.get("api/v1/spells").send().await?).await?;
        let spells: models::Spells = resp.json().await?;
        Ok(spells.items)
    }
}

#[cfg(test)]
mod tests;
