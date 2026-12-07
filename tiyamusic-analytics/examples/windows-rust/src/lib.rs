use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use serde::Serialize;
use tokio::sync::watch;

/// Non-blocking anonymous analytics client for TiyaMusic Windows Desktop.
/// Failures are silently ignored so music playback is never blocked.
#[derive(Clone)]
pub struct TiyaAnalytics {
    client: Client,
    base_url: String,
    session_id: String,
    app_version: String,
    stop_tx: Arc<watch::Sender<bool>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RegisterPayload<'a> {
    session_id: &'a str,
    platform: &'a str,
    app_version: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HeartbeatPayload<'a> {
    session_id: &'a str,
    platform: &'a str,
    app_version: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EventPayload<'a> {
    session_id: &'a str,
    event_type: &'a str,
    platform: &'a str,
    app_version: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EndPayload<'a> {
    session_id: &'a str,
}

impl TiyaAnalytics {
    /// Starts anonymous session tracking in a background Tokio task.
    pub fn start(base_url: impl Into<String>, app_version: impl Into<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap_or_else(|_| Client::new());

        let base_url = base_url.into().trim_end_matches('/').to_owned();
        let app_version = app_version.into();
        let session_id = uuid::Uuid::new_v4().to_string();
        let (stop_tx, mut stop_rx) = watch::channel(false);

        let bg_client = client.clone();
        let bg_url = base_url.clone();
        let bg_id = session_id.clone();
        let bg_ver = app_version.clone();

        tokio::spawn(async move {
            // Register session with short exponential backoff
            let reg_payload = RegisterPayload {
                session_id: &bg_id,
                platform: "windows",
                app_version: &bg_ver,
            };
            for attempt in 0..3 {
                if bg_client
                    .post(format!("{bg_url}/api/v1/session/register"))
                    .json(&reg_payload)
                    .send()
                    .await
                    .is_ok_and(|r| r.status().is_success())
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(500 * (1 << attempt))).await;
            }

            // Heartbeat loop every 30 seconds
            let mut interval = tokio::time::interval(Duration::from_secs(30));
            interval.tick().await; // skip immediate tick
            loop {
                tokio::select! {
                    _ = stop_rx.changed() => {
                        if *stop_rx.borrow() {
                            break;
                        }
                    }
                    _ = interval.tick() => {
                        let hb = HeartbeatPayload {
                            session_id: &bg_id,
                            platform: "windows",
                            app_version: &bg_ver,
                        };
                        let _ = bg_client
                            .post(format!("{bg_url}/api/v1/session/heartbeat"))
                            .json(&hb)
                            .send()
                            .await;
                    }
                }
            }
        });

        Self {
            client,
            base_url,
            session_id,
            app_version,
            stop_tx: Arc::new(stop_tx),
        }
    }

    /// Fire-and-forget allowed anonymous event (e.g. "app_open", "search_used").
    pub fn track_event(&self, event_type: &'static str) {
        let client = self.client.clone();
        let url = format!("{}/api/v1/events", self.base_url);
        let session_id = self.session_id.clone();
        let app_version = self.app_version.clone();

        tokio::spawn(async move {
            let _ = client
                .post(url)
                .json(&EventPayload {
                    session_id: &session_id,
                    event_type,
                    platform: "windows",
                    app_version: &app_version,
                })
                .send()
                .await;
        });
    }

    /// Gracefully terminates the session on app exit.
    pub async fn shutdown(&self) {
        let _ = self.stop_tx.send(true);
        let _ = self
            .client
            .post(format!("{}/api/v1/session/end", self.base_url))
            .json(&EndPayload {
                session_id: &self.session_id,
            })
            .send()
            .await;
    }
}
