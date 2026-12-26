//! Tai core: usage tracking, storage and statistics. UI-agnostic; the Tauri app
//! (or any other front end) drives it through these modules.

pub mod autostart;
pub mod backup;
pub mod browser_ext;
mod cat_add;
pub mod cat_io;
pub mod cleared;
pub mod config;
pub mod db;
pub mod diag;
pub mod errcode;
pub mod export;
pub mod filter;
pub mod catalog;
pub mod categories;
pub mod detail;
pub mod i18n;
pub mod insights;
pub mod ledger;
pub mod legacy;
pub mod live;
pub mod live_paint;
pub mod live_panel;
pub mod live_place;
mod merge;
pub(crate) mod pending;
pub mod web_insights;
pub mod models;
pub mod reminders;
pub mod rules;
pub mod session;
pub mod site_share;
pub mod store;
pub mod timeutil;
pub mod title_store;
pub mod titles;
pub mod tracker;
pub mod update;
pub mod url;
pub mod web;
mod web_gate;
pub mod webserver;
#[cfg(windows)]
pub mod screens;
#[cfg(windows)]
pub mod win;
pub mod window_rules;

pub use config::Config;
pub use db::Db;

/// Format a version string in the project's two-part display form (`2.2` instead of `2.2.0`),
/// preserving any leading `v` and any non-zero patch number (e.g. `2.2.1`).
pub fn display_version(raw: &str) -> String {
    let trimmed = raw.trim();
    let (prefix, rest) = if let Some(s) = trimmed.strip_prefix('v') {
        ("v", s)
    } else if let Some(s) = trimmed.strip_prefix('V') {
        ("v", s)
    } else {
        ("", trimmed)
    };
    let mut parts = rest.split('.');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(maj), Some(min), Some("0"), None) if !maj.is_empty() && !min.is_empty() => {
            format!("{prefix}{maj}.{min}")
        }
        _ => format!("{prefix}{rest}"),
    }
}

#[cfg(test)]
mod version_tests {
    use super::display_version;

    #[test]
    fn formats_two_part_version() {
        assert_eq!(display_version("2.2.0"), "2.2");
        assert_eq!(display_version("v2.2.0"), "v2.2");
        assert_eq!(display_version("2.2"), "2.2");
        assert_eq!(display_version("2.2.1"), "2.2.1");
    }
}
