use chrono::NaiveDate;
use kokatai::query::{format_duration, load_overview, load_overview_at};
use rusqlite::Connection;
use std::path::Path;

fn fixture_db(path: &Path) {
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(
        "CREATE TABLE AppModels (ID INTEGER PRIMARY KEY, Name TEXT, Alias TEXT);
         CREATE TABLE DailyLogModels (AppModelID INTEGER, Date TEXT, Time INTEGER);
         CREATE TABLE WebSiteModels (ID INTEGER PRIMARY KEY, Title TEXT, Domain TEXT, Alias TEXT);
         CREATE TABLE WebBrowseLogModels (SiteId INTEGER, LogTime TEXT, Duration INTEGER);",
    )
    .unwrap();
    conn.execute_batch(
        "INSERT INTO AppModels VALUES (1, 'msedge.exe', '浏览器'), (2, 'code.exe', NULL), (3, 'old.exe', '');
         INSERT INTO DailyLogModels VALUES
           (1, '2026-12-23 00:00:00', 600),
           (2, '2026-12-23 10:30:00', 900),
           (2, '2026-12-23 11:00:00', 100),
           (1, '2026-12-22 23:59:59', 5000),
           (2, '2026-12-18 12:00:00', 300),
           (3, '2026-12-24 00:00:00', 700);
         INSERT INTO WebSiteModels VALUES (1, 'GitHub', 'github.com', '代码托管'), (2, 'Example', 'example.com', NULL);
         INSERT INTO WebBrowseLogModels VALUES
           (1, '2026-12-23 09:00:00', 120),
           (2, '2026-12-23 10:00:00', 45),
           (1, '2026-12-22 22:00:00', 999);",
    )
    .unwrap();
}

#[test]
fn overview_queries_today_and_seven_days() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("data.db");
    fixture_db(&db);
    let today = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
    let overview = load_overview_at(&db, today).unwrap();

    assert_eq!(overview.date, "2026-12-23");
    assert_eq!(overview.total_seconds, 1600);
    assert_eq!(overview.site_total_seconds, 165);
    assert_eq!(overview.app_count, 2);
    assert_eq!(overview.site_count, 2);

    assert_eq!(overview.apps.len(), 2);
    assert_eq!(overview.apps[0].name, "code.exe");
    assert_eq!(overview.apps[0].seconds, 1000);
    assert_eq!(overview.apps[1].name, "浏览器");
    assert_eq!(overview.apps[1].seconds, 600);

    assert_eq!(overview.sites[0].name, "代码托管");
    assert_eq!(overview.sites[0].seconds, 120);
    assert_eq!(overview.sites[1].name, "example.com");
    assert_eq!(overview.sites[1].seconds, 45);

    assert_eq!(overview.days.len(), 7);
    assert_eq!(overview.days[0].date, "2026-12-17");
    assert_eq!(overview.days[0].seconds, 0);
    assert_eq!(overview.days[1].date, "2026-12-18");
    assert_eq!(overview.days[1].seconds, 300);
    assert_eq!(overview.days[5].date, "2026-12-22");
    assert_eq!(overview.days[5].seconds, 5000);
    assert_eq!(overview.days[6].date, "2026-12-23");
    assert_eq!(overview.days[6].seconds, 1600);
}

#[test]
fn missing_database_is_first_run_not_error() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("does-not-exist.db");
    let overview = load_overview(&db).unwrap();
    assert_eq!(overview.total_seconds, 0);
    assert!(overview.apps.is_empty());
}

#[test]
fn duration_formatting_is_compact() {
    assert_eq!(format_duration(59), "59 秒");
    assert_eq!(format_duration(61), "1 分钟");
    assert_eq!(format_duration(3661), "1 小时 1 分");
}
