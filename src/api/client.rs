use anyhow::{Context, Result};
use reqwest::Client as HttpClient;
use serde_json::json;

use super::endpoints::Endpoints;
use super::types::{Session, TimelineResponse};

pub struct BlueskyClient {
    http_client: HttpClient,
    endpoints: Endpoints,
    session: Option<Session>,
}

impl BlueskyClient {
    pub fn new() -> Self {
        Self {
            http_client: HttpClient::new(),
            endpoints: Endpoints::default(),
            session: None,
        }
    }

    pub async fn login(&mut self, handle: &str, app_password: &str) -> Result<()> {
        let url = self.endpoints.create_session();

        let response = self
            .http_client
            .post(&url)
            .json(&json!({
                "identifier": handle,
                "password": app_password,
            }))
            .send()
            .await
            .context("Failed to send login request")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Login failed with status {}: {}", status, error_text);
        }

        let session: Session = response
            .json()
            .await
            .context("Failed to parse session response")?;

        self.session = Some(session);
        Ok(())
    }

    pub async fn get_timeline(&self, limit: usize) -> Result<TimelineResponse> {
        let session = self
            .session
            .as_ref()
            .context("Not authenticated. Please login first")?;

        let url = self.endpoints.get_timeline(limit);

        let response = self
            .http_client
            .get(&url)
            .header("Authorization", format!("Bearer {}", session.access_jwt))
            .send()
            .await
            .context("Failed to fetch timeline")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!(
                "Timeline fetch failed with status {}: {}",
                status,
                error_text
            );
        }

        let timeline: TimelineResponse = response
            .json()
            .await
            .context("Failed to parse timeline response")?;

        Ok(timeline)
    }
}
