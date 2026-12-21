use serde_json::json;
use sp_core::H256;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use warp::{http::StatusCode, Filter, Reply};

const STALE_AFTER: Duration = Duration::from_secs(120);

struct Progress {
    number: u32,
    hash: H256,
    tracked_at: u64,
    updated: Instant,
}

#[derive(Clone, Default)]
pub struct MonitorStatus(Arc<Mutex<Option<Progress>>>);

impl MonitorStatus {
    pub fn record(&self, number: u32, hash: H256) {
        let mut last = self.0.lock().unwrap();
        if last.as_ref().is_some_and(|p| number <= p.number) {
            return;
        }
        *last = Some(Progress {
            number,
            hash,
            tracked_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            updated: Instant::now(),
        });
    }

    fn snapshot(&self) -> warp::reply::Response {
        let last = self.0.lock().unwrap();
        let (status, code, block) = match last.as_ref() {
            None => ("starting", StatusCode::SERVICE_UNAVAILABLE, json!(null)),
            Some(p) => {
                let elapsed = p.updated.elapsed();
                let (status, code) = if elapsed < STALE_AFTER {
                    ("healthy", StatusCode::OK)
                } else {
                    ("stale", StatusCode::SERVICE_UNAVAILABLE)
                };
                (
                    status,
                    code,
                    json!({
                        "number": p.number,
                        "hash": format!("{:#x}", p.hash),
                        "tracked_at_unix_seconds": p.tracked_at,
                        "seconds_since_last_block": elapsed.as_secs(),
                    }),
                )
            }
        };
        let body = json!({"status": status, "last_tracked_block": block});
        warp::reply::with_status(warp::reply::json(&body), code).into_response()
    }
}

pub fn route(
    status: Option<MonitorStatus>,
) -> impl Filter<Extract = (impl Reply,), Error = warp::Rejection> + Clone {
    warp::path!("health")
        .and(warp::get())
        .map(move || match &status {
            Some(monitor) => monitor.snapshot(),
            None => warp::reply::json(&"OK").into_response(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn finalized_progress_controls_health() {
        let status = MonitorStatus::default();
        let filter = route(Some(status.clone()));
        let probe = || warp::test::request().path("/health").reply(&filter);
        let response = probe().await;
        assert_eq!(response.status(), 503);
        let body: serde_json::Value = serde_json::from_slice(response.body()).unwrap();
        assert_eq!(
            body,
            json!({"status": "starting", "last_tracked_block": null})
        );

        status.record(42, H256::repeat_byte(1));
        let response = probe().await;
        assert_eq!(response.status(), 200);
        let body: serde_json::Value = serde_json::from_slice(response.body()).unwrap();
        assert_eq!(body["status"], "healthy");
        assert_eq!(
            body["last_tracked_block"]["hash"],
            format!("0x{}", "01".repeat(32))
        );

        status.0.lock().unwrap().as_mut().unwrap().updated = Instant::now() - STALE_AFTER;
        status.record(42, H256::zero());
        status.record(41, H256::zero());
        let response = probe().await;
        assert_eq!(response.status(), 503);
        let body: serde_json::Value = serde_json::from_slice(response.body()).unwrap();
        assert_eq!(body["status"], "stale");
        assert_eq!(body["last_tracked_block"]["number"], 42);
        assert!(
            body["last_tracked_block"]["seconds_since_last_block"]
                .as_u64()
                .unwrap()
                >= 120
        );

        status.record(43, H256::zero());
        assert_eq!(probe().await.status(), 200);
    }

    #[tokio::test]
    async fn one_shot_commands_keep_process_health() {
        let response = warp::test::request()
            .path("/health")
            .reply(&route(None))
            .await;
        assert_eq!(response.status(), 200);
        assert_eq!(response.body(), r#""OK""#);
    }
}
