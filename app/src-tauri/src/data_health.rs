//! On-demand data management for Settings › 数据: quick database health check and `VACUUM`.
//! Both run off the UI thread so a large database or a waiting backup never freezes the window.

use std::time::Instant;

use chrono::{Local, NaiveDateTime};
use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, Manager};

use crate::err::coded;
use crate::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataHealth {
    ok: bool,
    /// SQLite's text result, or the error when the check itself could not run.
    detail: String,
    checked_at: NaiveDateTime,
    elapsed_ms: u64,
    db_bytes: u64,
    apps: i64,
    days: i64,
    hours: i64,
    sites: i64,
    pages: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompactResult {
    before_bytes: u64,
    after_bytes: u64,
    saved_bytes: u64,
    elapsed_ms: u64,
}

#[tauri::command]
pub async fn data_health(app: AppHandle) -> Result<DataHealth, String> {
    let db = {
        let st = app.state::<AppState>();
        st.shared.db.clone()
    };
    let job = tauri::async_runtime::spawn_blocking(move || {
        let started = Instant::now();
        let h = db.health();
        DataHealth {
            ok: h.ok,
            detail: h.detail,
            checked_at: Local::now().naive_local(),
            elapsed_ms: started.elapsed().as_millis() as u64,
            db_bytes: std::fs::metadata(db.path()).map(|m| m.len()).unwrap_or(0),
            apps: h.counts.apps,
            days: h.counts.days,
            hours: h.counts.hours,
            sites: h.counts.sites,
            pages: h.counts.pages,
        }
    });
    job.await.map_err(crate::diagnostics::ipc_err("data_health (task)"))
}

#[tauri::command]
pub async fn compact_database(app: AppHandle) -> Result<CompactResult, String> {
    const CMD: &str = "compact_database";
    let job = tauri::async_runtime::spawn_blocking(move || {
        let st = app.state::<AppState>();
        // A backup holds a SQLite backup handle on the same connection between slices; VACUUM must not run
        // beside it. Wait for a running backup or import to finish, and keep new backups away meanwhile.
        let _hold = st.backup.wait_idle();
        let started = Instant::now();
        let r = st.shared.db.compact().map_err(|err| {
            log::warn!("{CMD} failed: {err:#}");
            coded(CMD, "compact", json!({}))
        })?;
        let saved_bytes = r.before_bytes.saturating_sub(r.after_bytes);
        Ok::<_, String>(CompactResult {
            before_bytes: r.before_bytes,
            after_bytes: r.after_bytes,
            saved_bytes,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    });
    let r = job.await.map_err(crate::diagnostics::ipc_err("compact_database (task)"))?;
    r
}
