use mazufa_autoincome::{scheduler::{self, TelemetrySource}, Estimate, Module, RuntimeConfig};
use axum::{extract::State, routing::get, Json, Router};
use serde::Serialize;
use std::{error::Error, time::Duration};
use tokio::sync::watch;
use sqlx::postgres::PgPoolOptions;

struct Empty;
impl TelemetrySource for Empty {
    fn estimate(&self, _: Module) -> Option<Estimate> { None }
}
type Snapshot = Vec<(Module, mazufa_autoincome::Decision)>;
#[derive(Serialize)]
struct Status { dry_run: bool, modules: Vec<Row> }
#[derive(Serialize)]
struct Row { module: String, decision: String }
async fn status(State(rx): State<watch::Receiver<Snapshot>>) -> Json<Status> {
    let modules = rx.borrow().iter().map(|(m,d)| Row { module: format!("{m:?}"), decision: format!("{d:?}") }).collect();
    Json(Status { dry_run: true, modules })
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();
    let config = RuntimeConfig::default();
    let pool = match std::env::var("DATABASE_URL") {
        Ok(url) => {
            let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
            mazufa_autoincome::database::migrate(&pool).await?;
            Some(pool)
        }
        Err(std::env::VarError::NotPresent) => None,
        Err(e) => return Err(e.into()),
    };
    let (stop_tx, stop_rx) = watch::channel(false);
    let (out_tx, out_rx) = watch::channel(scheduler::cycle(&Empty, config));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    let task = tokio::spawn(async move {
        scheduler::run(&Empty, config, Duration::from_secs(60), stop_rx, out_tx).await
    });
    let mut db_rx = out_rx.clone();
    let writer = tokio::spawn(async move {
        if let Some(pool) = pool {
            while db_rx.changed().await.is_ok() {
                let rows = db_rx.borrow_and_update().clone();
                if let Err(e) = mazufa_autoincome::database::record_cycle(&pool, &rows).await {
                    tracing::warn!(error = %e, "observation write failed");
                }
            }
        }
    });
    let app = Router::new().route("/health", get(|| async { "ok" })).route("/status", get(status)).with_state(out_rx);
    tracing::info!("Dry-run controller listening on loopback; no provider telemetry configured");
    let result = axum::serve(listener, app).with_graceful_shutdown(async { let _ = tokio::signal::ctrl_c().await; }).await;
    let _ = stop_tx.send(true);
    let _ = task.await;
    let _ = writer.await;
    result?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn status_reports_all_six_modules_without_telemetry() {
        let (_tx, rx) = watch::channel(scheduler::cycle(&Empty, RuntimeConfig::default()));
        let Json(s) = status(State(rx)).await;
        assert!(s.dry_run);
        assert_eq!(s.modules.len(), 6);
        assert!(s.modules.iter().all(|r| r.decision == "Unavailable"));
    }
}
