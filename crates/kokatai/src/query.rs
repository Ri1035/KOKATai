//! Read-only statistics queries for the KOKATai desktop UI.
//! The daemon owns the database writer; this module opens a separate
//! read-only connection so viewing never blocks or competes with tracking.

use anyhow::{Context, Result};
use chrono::{Datelike, Duration, Local, NaiveDate};
use rusqlite::{params, Connection, OpenFlags};
use std::path::Path;
use std::time::Duration as StdDuration;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppUsageRow {
    pub name: String,
    pub seconds: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SiteUsageRow {
    pub name: String,
    pub seconds: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DayUsage {
    pub date: String,
    pub seconds: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Overview {
    /// Local date this overview describes, `YYYY-MM-DD`.
    pub date: String,
    /// Sum of today's app usage (seconds).
    pub total_seconds: i64,
    /// Sum of today's website usage (seconds).
    pub site_total_seconds: i64,
    /// Distinct apps with positive usage today.
    pub app_count: usize,
    /// Distinct websites with positive usage today.
    pub site_count: usize,
    /// Top apps today, sorted by seconds descending.
    pub apps: Vec<AppUsageRow>,
    /// Top websites today, sorted by seconds descending.
    pub sites: Vec<SiteUsageRow>,
    /// Seven days ending today, oldest first; missing days have 0 seconds.
    pub days: Vec<DayUsage>,
    pub generated_at: String,
}

impl Overview {
    pub fn empty(date: NaiveDate) -> Self {
        Self {
            date: date.format("%Y-%m-%d").to_string(),
            generated_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            ..Default::default()
        }
    }
}

/// Load the overview for the local current day. Returns an empty overview when
/// the database does not exist yet, so the UI can show a first-run state.
pub fn load_overview(db_path: &Path) -> Result<Overview> {
    let today = Local::now().date_naive();
    if !db_path.exists() {
        return Ok(Overview::empty(today));
    }
    load_overview_at(db_path, today)
}

/// Deterministic variant used by tests.
pub fn load_overview_at(db_path: &Path, today: NaiveDate) -> Result<Overview> {
    let conn = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .with_context(|| format!("open database for reading: {}", db_path.display()))?;
    conn.busy_timeout(StdDuration::from_millis(1500))?;

    let (day_start, day_end) = day_bounds(today);
    let mut overview = Overview::empty(today);
    overview.generated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    overview.total_seconds = query_total_app_seconds(&conn, &day_start, &day_end)?;
    overview.site_total_seconds = query_total_site_seconds(&conn, &day_start, &day_end)?;
    overview.app_count = query_distinct_count(&conn, "DailyLogModels", "AppModelID", &day_start, &day_end)?;
    overview.site_count = query_distinct_site_count(&conn, &day_start, &day_end)?;
    overview.apps = query_top_apps(&conn, &day_start, &day_end, 30)?;
    overview.sites = query_top_sites(&conn, &day_start, &day_end, 30)?;
    overview.days = query_last_seven_days(&conn, today, 7)?;
    Ok(overview)
}

fn day_bounds(day: NaiveDate) -> (String, String) {
    let next = day.succ_opt().unwrap_or(day);
    (
        format!("{} 00:00:00", day.format("%Y-%m-%d")),
        format!("{} 00:00:00", next.format("%Y-%m-%d")),
    )
}

fn query_total_app_seconds(conn: &Connection, start: &str, end: &str) -> Result<i64> {
    let value: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(Time), 0) FROM DailyLogModels WHERE Date >= ?1 AND Date < ?2",
            params![start, end],
            |row| row.get(0),
        )
        .context("query total daily app seconds")?;
    Ok(value.max(0))
}

fn query_total_site_seconds(conn: &Connection, start: &str, end: &str) -> Result<i64> {
    let value: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(Duration), 0) FROM WebBrowseLogModels WHERE LogTime >= ?1 AND LogTime < ?2",
            params![start, end],
            |row| row.get(0),
        )
        .context("query total daily website seconds")?;
    Ok(value.max(0))
}

fn query_distinct_count(conn: &Connection, table: &str, column: &str, start: &str, end: &str) -> Result<usize> {
    let sql = format!(
        "SELECT COUNT(DISTINCT {column}) FROM {table} WHERE Date >= ?1 AND Date < ?2 AND Time > 0"
    );
    let value: i64 = conn
        .query_row(&sql, params![start, end], |row| row.get(0))
        .with_context(|| format!("query distinct {column}"))?;
    Ok(value.max(0) as usize)
}

fn query_distinct_site_count(conn: &Connection, start: &str, end: &str) -> Result<usize> {
    let value: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT SiteId) FROM WebBrowseLogModels WHERE LogTime >= ?1 AND LogTime < ?2 AND Duration > 0",
            params![start, end],
            |row| row.get(0),
        )
        .context("query distinct websites")?;
    Ok(value.max(0) as usize)
}

fn query_top_apps(conn: &Connection, start: &str, end: &str, limit: usize) -> Result<Vec<AppUsageRow>> {
    let mut stmt = conn
        .prepare(
            "SELECT COALESCE(NULLIF(TRIM(a.Alias), ''), a.Name) AS Label, SUM(d.Time) AS Seconds
             FROM DailyLogModels d
             JOIN AppModels a ON a.ID = d.AppModelID
             WHERE d.Date >= ?1 AND d.Date < ?2
             GROUP BY a.ID
             HAVING SUM(d.Time) > 0
             ORDER BY SUM(d.Time) DESC, Label COLLATE NOCASE ASC
             LIMIT ?3",
        )
        .context("prepare top apps query")?;
    let rows = stmt
        .query_map(params![start, end, limit as i64], |row| {
            Ok(AppUsageRow { name: row.get::<_, String>(0)?, seconds: row.get::<_, i64>(1)?.max(0) })
        })
        .context("run top apps query")?
        .collect::<rusqlite::Result<Vec<_>>>()
        .context("read top apps rows")?;
    Ok(rows)
}

fn query_top_sites(conn: &Connection, start: &str, end: &str, limit: usize) -> Result<Vec<SiteUsageRow>> {
    let mut stmt = conn
        .prepare(
            "SELECT COALESCE(NULLIF(TRIM(s.Alias), ''), NULLIF(TRIM(s.Domain), ''), s.Title) AS Label,
                    SUM(w.Duration) AS Seconds
             FROM WebBrowseLogModels w
             JOIN WebSiteModels s ON s.ID = w.SiteId
             WHERE w.LogTime >= ?1 AND w.LogTime < ?2
             GROUP BY s.ID
             HAVING SUM(w.Duration) > 0
             ORDER BY SUM(w.Duration) DESC, Label COLLATE NOCASE ASC
             LIMIT ?3",
        )
        .context("prepare top websites query")?;
    let rows = stmt
        .query_map(params![start, end, limit as i64], |row| {
            Ok(SiteUsageRow { name: row.get::<_, String>(0)?, seconds: row.get::<_, i64>(1)?.max(0) })
        })
        .context("run top websites query")?
        .collect::<rusqlite::Result<Vec<_>>>()
        .context("read top websites rows")?;
    Ok(rows)
}

fn query_last_seven_days(conn: &Connection, today: NaiveDate, count: usize) -> Result<Vec<DayUsage>> {
    let first = today - Duration::days((count as i64) - 1);
    let first_start = format!("{} 00:00:00", first.format("%Y-%m-%d"));
    let (_, end) = day_bounds(today);

    let mut stmt = conn
        .prepare(
            "SELECT substr(Date, 1, 10) AS DayKey, SUM(Time) AS Seconds
             FROM DailyLogModels
             WHERE Date >= ?1 AND Date < ?2
             GROUP BY DayKey",
        )
        .context("prepare seven-day trend query")?;
    let mut by_day = std::collections::HashMap::new();
    let rows = stmt
        .query_map(params![first_start, end], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?.max(0)))
        })
        .context("run seven-day trend query")?;
    for row in rows {
        let (day, seconds) = row.context("read seven-day trend row")?;
        by_day.insert(day, seconds);
    }

    let mut out = Vec::with_capacity(count);
    for offset in (0..count as i64).rev() {
        let day = today - Duration::days(offset);
        let key = day.format("%Y-%m-%d").to_string();
        out.push(DayUsage { seconds: by_day.remove(&key).unwrap_or(0), date: key });
    }
    Ok(out)
}

/// Compact human-readable duration for cards and rows.
pub fn format_duration(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    if hours > 0 {
        format!("{hours} 小时 {minutes} 分")
    } else if minutes > 0 {
        format!("{minutes} 分钟")
    } else {
        format!("{secs} 秒")
    }
}

/// Short duration for chart labels.
pub fn format_duration_short(seconds: i64) -> String {
    let seconds = seconds.max(0);
    if seconds >= 3600 {
        format!("{:.1}h", seconds as f64 / 3600.0)
    } else if seconds >= 60 {
        format!("{}m", seconds / 60)
    } else {
        format!("{seconds}s")
    }
}

/// Translates `YYYY-MM-DD` into `MM-DD`.
pub fn short_date(date: &str) -> &str {
    date.get(5..).unwrap_or(date)
}

/// Local weekday label used in the title bar.
pub fn weekday_label(date: NaiveDate) -> &'static str {
    match date.weekday() {
        chrono::Weekday::Mon => "周一",
        chrono::Weekday::Tue => "周二",
        chrono::Weekday::Wed => "周三",
        chrono::Weekday::Thu => "周四",
        chrono::Weekday::Fri => "周五",
        chrono::Weekday::Sat => "周六",
        chrono::Weekday::Sun => "周日",
    }
}

/// Truncate a display label by character count, appending an ellipsis.
pub fn truncate_label(label: &str, max_chars: usize) -> String {
    if label.chars().count() <= max_chars {
        return label.to_string();
    }
    let mut out: String = label.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations() {
        assert_eq!(format_duration(0), "0 秒");
        assert_eq!(format_duration(59), "59 秒");
        assert_eq!(format_duration(60), "1 分钟");
        assert_eq!(format_duration(3600), "1 小时 0 分");
        assert_eq!(format_duration(3725), "1 小时 2 分");
        assert_eq!(format_duration_short(59), "59s");
        assert_eq!(format_duration_short(90), "1m");
        assert_eq!(format_duration_short(7200), "2.0h");
    }

    #[test]
    fn short_date_and_truncation() {
        assert_eq!(short_date("2026-12-23"), "12-23");
        assert_eq!(truncate_label("KOKATai", 10), "KOKATai");
        assert_eq!(truncate_label("一个非常非常长的应用名称", 6), "一个非常非…");
    }
}
