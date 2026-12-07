use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};

const API_BASE_URL: &str = "https://tiyamusic-api.tiya.workers.dev";
const HEARTBEAT_SECS: u64 = 30;

#[derive(Clone, Debug, Default)]
pub struct LiveOverview {
    pub online: u64,
    pub windows: u64,
    pub android: u64,
    pub web: u64,
    pub total_sessions: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LiveApiResponse {
    online: u64,
    windows: u64,
    android: u64,
    web: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OverviewApiResponse {
    total_sessions: u64,
}

enum Command {
    Event(&'static str),
    Shutdown,
}

/// Non-blocking anonymous analytics client for TiyaMusic Desktop.
/// Runs on its own lightweight background thread so it never blocks UI or audio.
pub struct TiyaAnalytics {
    tx: Sender<Command>,
    stats: Arc<Mutex<Option<LiveOverview>>>,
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
    /// Starts anonymous session tracking in a background thread.
    pub fn start(app_version: String) -> Self {
        let (tx, rx) = mpsc::channel::<Command>();
        let stats = Arc::new(Mutex::new(None));
        let bg_stats = Arc::clone(&stats);
        let session_id = uuid::Uuid::new_v4().to_string();

        let _ = std::thread::Builder::new()
            .name("tiya-analytics".into())
            .spawn(move || {
                let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    return;
                };

                rt.block_on(async move {
                    let client = Client::builder()
                        .timeout(Duration::from_secs(5))
                        .build()
                        .unwrap_or_else(|_| Client::new());

                    let reg = RegisterPayload {
                        session_id: &session_id,
                        platform: "windows",
                        app_version: &app_version,
                    };
                    for attempt in 0..3 {
                        if client
                            .post(format!("{API_BASE_URL}/api/v1/session/register"))
                            .json(&reg)
                            .send()
                            .await
                            .is_ok_and(|r| r.status().is_success())
                        {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(500 * (1 << attempt))).await;
                    }

                    // Send initial app_open event
                    let _ = client
                        .post(format!("{API_BASE_URL}/api/v1/events"))
                        .json(&EventPayload {
                            session_id: &session_id,
                            event_type: "app_open",
                            platform: "windows",
                            app_version: &app_version,
                        })
                        .send()
                        .await;

                    // Fetch initial public live stats
                    Self::refresh_stats(&client, &bg_stats).await;

                    let mut last_hb = std::time::Instant::now();
                    loop {
                        match rx.recv_timeout(Duration::from_secs(1)) {
                            Ok(Command::Event(event_type)) => {
                                let _ = client
                                    .post(format!("{API_BASE_URL}/api/v1/events"))
                                    .json(&EventPayload {
                                        session_id: &session_id,
                                        event_type,
                                        platform: "windows",
                                        app_version: &app_version,
                                    })
                                    .send()
                                    .await;
                            }
                            Ok(Command::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                                let _ = client
                                    .post(format!("{API_BASE_URL}/api/v1/events"))
                                    .json(&EventPayload {
                                        session_id: &session_id,
                                        event_type: "app_close",
                                        platform: "windows",
                                        app_version: &app_version,
                                    })
                                    .send()
                                    .await;
                                let _ = client
                                    .post(format!("{API_BASE_URL}/api/v1/session/end"))
                                    .json(&EndPayload {
                                        session_id: &session_id,
                                    })
                                    .send()
                                    .await;
                                break;
                            }
                            Err(mpsc::RecvTimeoutError::Timeout) => {}
                        }

                        if last_hb.elapsed() >= Duration::from_secs(HEARTBEAT_SECS) {
                            last_hb = std::time::Instant::now();
                            let _ = client
                                .post(format!("{API_BASE_URL}/api/v1/session/heartbeat"))
                                .json(&HeartbeatPayload {
                                    session_id: &session_id,
                                    platform: "windows",
                                    app_version: &app_version,
                                })
                                .send()
                                .await;
                            Self::refresh_stats(&client, &bg_stats).await;
                        }
                    }
                });
            });

        Self { tx, stats }
    }

    async fn refresh_stats(client: &Client, target: &Arc<Mutex<Option<LiveOverview>>>) {
        let live = client
            .get(format!("{API_BASE_URL}/api/stats/live"))
            .send()
            .await
            .ok()
            .filter(|r| r.status().is_success());
        let ov = client
            .get(format!("{API_BASE_URL}/api/stats/overview"))
            .send()
            .await
            .ok()
            .filter(|r| r.status().is_success());

        if let (Some(live_resp), Some(ov_resp)) = (live, ov)
            && let (Ok(l), Ok(o)) = (
                live_resp.json::<LiveApiResponse>().await,
                ov_resp.json::<OverviewApiResponse>().await,
            )
            && let Ok(mut guard) = target.lock()
        {
            *guard = Some(LiveOverview {
                online: l.online,
                windows: l.windows,
                android: l.android,
                web: l.web,
                total_sessions: o.total_sessions,
            });
        }
    }

    /// Returns the latest cached public live stats without blocking.
    pub fn live_stats(&self) -> Option<LiveOverview> {
        self.stats.lock().ok().and_then(|g| g.clone())
    }

    /// Fire-and-forget an allowed anonymous event.
    #[allow(dead_code)]
    pub fn track_event(&self, event_type: &'static str) {
        let _ = self.tx.send(Command::Event(event_type));
    }

    /// Signals the background thread to end the session gracefully.
    pub fn shutdown(&self) {
        let _ = self.tx.send(Command::Shutdown);
    }
}
