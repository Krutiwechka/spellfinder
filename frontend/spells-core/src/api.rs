use crate::models;
use reqwest::{Client, Error};
#[derive(Debug, Clone)]
pub struct ApiClient {
    http: reqwest::Client,
    base_url: String,
}

impl ApiClient {
    pub fn build(base_url: impl Into<String>) -> Self {
        Self {
            http: Client::new(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    //for better error handling in future
    fn check(resp: reqwest::Response) -> Result<reqwest::Response, Error> {
        if resp.status().is_success() {
            Ok(resp)
        } else {
            resp.error_for_status()
        }
    }
    async fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, Error> {
        Self::check(self.http.get(self.url(path)).send().await?)?
            .json()
            .await
    }
    pub async fn health(&self) -> Result<models::Health, Error> {
        self.get("/api/v1/health").await
    }
    pub async fn list_spells(&self) -> Result<Vec<models::SpellSummary>, Error> {
        Ok(self.get::<models::Spells>("/api/v1/spells").await?.items)
    }
    pub async fn list_traits(&self) -> Result<Vec<String>, Error> {
        Ok(self.get::<models::Traits>("/api/v1/traits").await?.items)
    }
}
