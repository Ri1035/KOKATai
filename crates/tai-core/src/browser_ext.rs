//! Multi-browser extension installation and live connection detection.
//!
//! Combines three lightweight sources without changing SQLite schema or the WebSocket protocol:
//! 1. Live WebSocket clients currently connected to `127.0.0.1:8908` (via `WebServer::connected_browsers`).
//! 2. Historically seen browsers persisted in `<data_dir>/Data/ExtensionBrowsers.json` (covers non-standard
//!    Chromium browsers like `ego (lite)` even when they are currently closed).
//! 3. On-demand scan of standard Windows Chromium profile `Preferences` / `Secure Preferences` and installed
//!    Chromium browsers (only invoked when the user opens Settings › 网站统计 or clicks refresh).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use chrono::Local;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::filter::process_key;

/// Guards concurrent writes to `ExtensionBrowsers.json` when two browsers connect simultaneously.
static SEEN_LOCK: Mutex<()> = Mutex::new(());

/// Skip unusually huge Preferences files (> 12 MiB) so an on-demand scan never spikes memory.
const MAX_PREFS_BYTES: u64 = 12 * 1024 * 1024;
/// Bound how many profile directories are inspected per Chromium User Data folder.
const MAX_PROFILES_PER_BROWSER: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BrowserExtState {
    /// Currently connected over `ws://127.0.0.1:8908/TaiWebSentry`.
    Connected,
    /// Extension was detected (previously connected or present in Chromium profile), browser currently not connected.
    Installed,
    /// Browser is installed on this PC, but the extension has not been detected yet.
    NotInstalled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserExtInfo {
    /// Lowercase process key without `.exe` (e.g. `msedge`, `chrome`, `ego`, `brave`).
    pub process: String,
    /// Friendly display name (resolved from DB app records first, then built-in browser table).
    pub name: String,
    pub state: BrowserExtState,
    /// Active WebSocket connections from this browser right now (0 when offline).
    pub connections: usize,
    /// Last seen connected local timestamp (`yyyy-MM-dd HH:mm:ss`), if ever connected.
    pub last_seen: Option<String>,
    /// Extension version found in Chromium profile `Preferences`, if available (e.g. `"2.1"`).
    pub ext_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeenBrowser {
    pub process: String,
    pub last_seen: String,
}

fn seen_path(data_dir: &Path) -> PathBuf {
    data_dir.join("Data").join("ExtensionBrowsers.json")
}

/// Load historically connected browsers from `Data/ExtensionBrowsers.json`. Missing or malformed files yield empty.
pub fn load_seen(data_dir: &Path) -> Vec<SeenBrowser> {
    let path = seen_path(data_dir);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<SeenBrowser>>(&text).unwrap_or_default()
}

/// Record that `process` just connected to the extension WebSocket server.
pub fn record_seen(data_dir: &Path, process: &str) {
    let key = process_key(process);
    if key.is_empty() {
        return;
    }
    let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    record_seen_at(data_dir, &key, &now);
}

fn record_seen_at(data_dir: &Path, key: &str, timestamp: &str) {
    let _guard = SEEN_LOCK.lock();
    let path = seen_path(data_dir);
    let mut list = load_seen(data_dir);
    if let Some(item) = list.iter_mut().find(|s| process_key(&s.process) == key) {
        item.process = key.to_string();
        item.last_seen = timestamp.to_string();
    } else {
        list.push(SeenBrowser { process: key.to_string(), last_seen: timestamp.to_string() });
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Ok(bytes) = serde_json::to_vec_pretty(&list) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, &bytes).is_ok() {
        if std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::write(&path, &bytes);
            let _ = std::fs::remove_file(&tmp);
        }
    } else {
        let _ = std::fs::write(&path, &bytes);
    }
}

#[derive(Clone, Copy)]
enum EnvBase {
    LocalAppData,
    AppData,
}

#[derive(Clone, Copy)]
struct KnownChromium {
    process: &'static str,
    display: &'static str,
    base: EnvBase,
    rel_dir: &'static str,
    /// Opera stores `Preferences` directly inside the stable folder rather than `Default/` / `Profile N/`.
    single_profile: bool,
}

const KNOWN_CHROMIUM: &[KnownChromium] = &[
    KnownChromium { process: "msedge", display: "Microsoft Edge", base: EnvBase::LocalAppData, rel_dir: r"Microsoft\Edge\User Data", single_profile: false },
    KnownChromium { process: "chrome", display: "Google Chrome", base: EnvBase::LocalAppData, rel_dir: r"Google\Chrome\User Data", single_profile: false },
    KnownChromium { process: "brave", display: "Brave", base: EnvBase::LocalAppData, rel_dir: r"BraveSoftware\Brave-Browser\User Data", single_profile: false },
    KnownChromium { process: "vivaldi", display: "Vivaldi", base: EnvBase::LocalAppData, rel_dir: r"Vivaldi\User Data", single_profile: false },
    KnownChromium { process: "chromium", display: "Chromium", base: EnvBase::LocalAppData, rel_dir: r"Chromium\User Data", single_profile: false },
    KnownChromium { process: "opera", display: "Opera", base: EnvBase::AppData, rel_dir: r"Opera Software\Opera Stable", single_profile: true },
    KnownChromium { process: "opera", display: "Opera GX", base: EnvBase::AppData, rel_dir: r"Opera Software\Opera GX Stable", single_profile: true },
    KnownChromium { process: "arc", display: "Arc", base: EnvBase::LocalAppData, rel_dir: r"Packages\TheBrowserCompany.Arc_ttt1ap7akyb4t\LocalCache\Local\Arc\User Data", single_profile: false },
    KnownChromium { process: "360chrome", display: "360 极速浏览器", base: EnvBase::LocalAppData, rel_dir: r"360Chrome\Chrome\User Data", single_profile: false },
    KnownChromium { process: "360chromex", display: "360 极速浏览器 X", base: EnvBase::LocalAppData, rel_dir: r"360ChromeX\Chrome\User Data", single_profile: false },
    KnownChromium { process: "qqbrowser", display: "QQ 浏览器", base: EnvBase::LocalAppData, rel_dir: r"Tencent\QQBrowser\User Data", single_profile: false },
    KnownChromium { process: "quark", display: "夸克浏览器", base: EnvBase::LocalAppData, rel_dir: r"Quark\User Data", single_profile: false },
    KnownChromium { process: "whale", display: "Naver Whale", base: EnvBase::LocalAppData, rel_dir: r"Naver\Naver Whale\User Data", single_profile: false },
    KnownChromium { process: "thorium", display: "Thorium", base: EnvBase::LocalAppData, rel_dir: r"Thorium\User Data", single_profile: false },
];

/// Browsers that cannot load Chromium MV3 extensions (never suggest installing the Chrome extension into them).
const NON_CHROMIUM_BROWSERS: &[&str] = &[
    "iexplore",
    "firefox",
    "zen",
    "floorp",
    "waterfox",
    "librewolf",
    "duckduckgo",
];

/// Whether a registered Windows `StartMenuInternet` process key is a genuine Chromium-capable browser
/// (filters out non-browser desktop apps such as AI chat clients that also register URL handlers).
fn is_chromium_suggestion(key: &str) -> bool {
    if NON_CHROMIUM_BROWSERS.contains(&key) {
        return false;
    }
    key == "ego"
        || KNOWN_CHROMIUM.iter().any(|k| k.process == key)
        || crate::web_insights::is_browser_process(key)
}

fn builtin_name(process: &str) -> Option<&'static str> {
    if process == "ego" {
        return Some("ego (lite)");
    }
    KNOWN_CHROMIUM.iter().find(|k| k.process == process).map(|k| k.display)
}

fn friendly_name(process: &str, app_names: &HashMap<String, String>) -> String {
    if let Some(n) = app_names.get(process) {
        if !n.trim().is_empty() {
            return n.clone();
        }
    }
    if let Some(n) = builtin_name(process) {
        return n.to_string();
    }
    let mut chars = process.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => process.to_string(),
    }
}

/// Inspect a parsed Chromium `Preferences` / `Secure Preferences` JSON value and return the detected enabled
/// KOKATai/Tai extension version (if present).
pub fn find_extension_in_prefs(root: &Value) -> Option<String> {
    let settings = root.get("extensions")?.get("settings")?.as_object()?;
    for entry in settings.values() {
        // Chromium: state == 1 means enabled; 0 means disabled; skip disabled/removed entries.
        if let Some(state) = entry.get("state").and_then(Value::as_i64) {
            if state != 1 {
                continue;
            }
        }
        if is_kokatai_entry(entry) {
            let ver = entry
                .get("manifest")
                .and_then(|m| m.get("version"))
                .and_then(Value::as_str)
                .or_else(|| {
                    entry
                        .get("service_worker_registration_info")
                        .and_then(|sw| sw.get("version"))
                        .and_then(Value::as_str)
                })
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_default();
            return Some(ver);
        }
    }
    None
}

fn is_kokatai_entry(entry: &Value) -> bool {
    let manifest = entry.get("manifest");
    if let Some(m) = manifest {
        if let Some(name) = m.get("name").and_then(Value::as_str) {
            let low = name.trim().to_ascii_lowercase();
            if low == "kokatai" || low.contains("kokatai") || low == "tai" || low.contains("taiwebsentry") {
                return true;
            }
        }
        let sw = m
            .get("background")
            .and_then(|b| b.get("service_worker"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let icon = m
            .get("action")
            .and_then(|a| a.get("default_icon"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if sw.eq_ignore_ascii_case("service-worker.js") && icon.to_ascii_lowercase().contains("socket-inactive") {
            return true;
        }
    }
    if let Some(path) = entry.get("path").and_then(Value::as_str) {
        let low = path.to_ascii_lowercase();
        if low.contains("kokatai") && (low.contains("extension") || low.contains("chrome")) {
            return true;
        }
    }
    false
}

fn scan_prefs_file(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_PREFS_BYTES {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    // Fast substring pre-filter avoids parsing megabytes of JSON when the extension isn't there at all.
    let low = text.to_ascii_lowercase();
    if !low.contains("kokatai") && !low.contains("socket-inactive") && !low.contains("taiwebsentry") {
        return None;
    }
    let root: Value = serde_json::from_str(&text).ok()?;
    find_extension_in_prefs(&root)
}

fn scan_user_data_dir(dir: &Path, single_profile: bool) -> Option<String> {
    let mut profile_dirs: Vec<PathBuf> = Vec::new();
    if single_profile {
        profile_dirs.push(dir.to_path_buf());
    } else {
        let def = dir.join("Default");
        if def.is_dir() {
            profile_dirs.push(def);
        }
        if let Ok(rd) = std::fs::read_dir(dir) {
            for ent in rd.flatten() {
                if profile_dirs.len() >= MAX_PROFILES_PER_BROWSER {
                    break;
                }
                let p = ent.path();
                if !p.is_dir() {
                    continue;
                }
                let name = ent.file_name();
                let s = name.to_string_lossy();
                if s.starts_with("Profile ") {
                    profile_dirs.push(p);
                }
            }
        }
    }
    let mut found: Option<String> = None;
    for prof in profile_dirs {
        for fname in ["Secure Preferences", "Preferences"] {
            if let Some(ver) = scan_prefs_file(&prof.join(fname)) {
                if !ver.is_empty() {
                    return Some(ver);
                }
                if found.is_none() {
                    found = Some(ver);
                }
            }
        }
    }
    found
}

#[derive(Debug, Default)]
struct LocalScan {
    /// Chromium browsers detected as installed on this machine (process key).
    installed_browsers: HashSet<String>,
    /// Chromium browsers whose profile JSON contains an enabled KOKATai extension -> optional version string.
    with_extension: HashMap<String, Option<String>>,
}

fn scan_local_chromium() -> LocalScan {
    let mut scan = LocalScan::default();
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let app_data = std::env::var_os("APPDATA").map(PathBuf::from);

    for k in KNOWN_CHROMIUM {
        let base = match k.base {
            EnvBase::LocalAppData => local_app_data.as_deref(),
            EnvBase::AppData => app_data.as_deref(),
        };
        let Some(base) = base else { continue };
        let dir = base.join(k.rel_dir);
        if !dir.is_dir() {
            continue;
        }
        scan.installed_browsers.insert(k.process.to_string());
        if let Some(ver) = scan_user_data_dir(&dir, k.single_profile) {
            let v = (!ver.is_empty()).then_some(ver);
            scan.with_extension
                .entry(k.process.to_string())
                .and_modify(|cur| {
                    if cur.is_none() && v.is_some() {
                        *cur = v.clone();
                    }
                })
                .or_insert(v);
        }
    }

    #[cfg(windows)]
    {
        for key in crate::win::registered_browsers() {
            if is_chromium_suggestion(&key) {
                scan.installed_browsers.insert(key);
            }
        }
    }

    scan
}

/// Pure merge function for unit-testing and production use.
fn merge_statuses(
    connected: &[String],
    seen: &[SeenBrowser],
    installed_browsers: &HashSet<String>,
    scanned_ext: &HashMap<String, Option<String>>,
    app_names: &HashMap<String, String>,
) -> Vec<BrowserExtInfo> {
    let mut live_counts: HashMap<String, usize> = HashMap::new();
    for b in connected {
        let k = process_key(b);
        if !k.is_empty() {
            *live_counts.entry(k).or_insert(0) += 1;
        }
    }

    let mut seen_map: HashMap<String, String> = HashMap::new();
    for s in seen {
        let k = process_key(&s.process);
        if !k.is_empty() {
            seen_map.insert(k, s.last_seen.clone());
        }
    }

    let mut all_keys: HashSet<String> = HashSet::new();
    all_keys.extend(live_counts.keys().cloned());
    all_keys.extend(seen_map.keys().cloned());
    all_keys.extend(scanned_ext.keys().cloned());
    for k in installed_browsers {
        let pk = process_key(k);
        if !pk.is_empty() && is_chromium_suggestion(&pk) {
            all_keys.insert(pk);
        }
    }

    let mut out: Vec<BrowserExtInfo> = all_keys
        .into_iter()
        .map(|process| {
            let connections = live_counts.get(&process).copied().unwrap_or(0);
            let last_seen = seen_map.get(&process).cloned();
            let ext_version = scanned_ext.get(&process).cloned().flatten();
            let has_scanned_ext = scanned_ext.contains_key(&process);
            let state = if connections > 0 {
                BrowserExtState::Connected
            } else if last_seen.is_some() || has_scanned_ext {
                BrowserExtState::Installed
            } else {
                BrowserExtState::NotInstalled
            };
            let name = friendly_name(&process, app_names);
            BrowserExtInfo { process, name, state, connections, last_seen, ext_version }
        })
        .collect();

    out.sort_by(|a, b| {
        a.state
            .cmp(&b.state)
            .then_with(|| b.connections.cmp(&a.connections))
            .then_with(|| b.last_seen.cmp(&a.last_seen))
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    out
}

/// On-demand full browser extension status report. Run off the UI thread (`spawn_blocking`).
pub fn detect_browser_extensions(
    data_dir: &Path,
    connected: &[String],
    app_names: &HashMap<String, String>,
) -> Vec<BrowserExtInfo> {
    let seen = load_seen(data_dir);
    let scan = scan_local_chromium();
    merge_statuses(connected, &seen, &scan.installed_browsers, &scan.with_extension, app_names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detects_enabled_kokatai_in_chromium_prefs_and_skips_disabled() {
        let enabled = json!({
            "extensions": {
                "settings": {
                    "abc": {
                        "state": 1,
                        "manifest": { "name": "KOKATai", "version": "2.1" }
                    }
                }
            }
        });
        assert_eq!(find_extension_in_prefs(&enabled), Some("2.1".into()));

        let disabled = json!({
            "extensions": {
                "settings": {
                    "abc": {
                        "state": 0,
                        "manifest": { "name": "KOKATai", "version": "2.1" }
                    }
                }
            }
        });
        assert_eq!(find_extension_in_prefs(&disabled), None);

        let by_path = json!({
            "extensions": {
                "settings": {
                    "xyz": {
                        "state": 1,
                        "path": "C:\\Users\\KOKA\\AppData\\Local\\Programs\\KOKATai\\extension\\chrome",
                        "manifest": { "name": "Custom", "version": "2.0" }
                    }
                }
            }
        });
        assert_eq!(find_extension_in_prefs(&by_path), Some("2.0".into()));

        let unpacked_edge = json!({
            "extensions": {
                "settings": {
                    "cckh": {
                        "location": 4,
                        "path": "C:\\Users\\KOKA\\AppData\\Local\\Programs\\KOKATai\\extension\\chrome",
                        "service_worker_registration_info": { "version": "2.1" }
                    }
                }
            }
        });
        assert_eq!(find_extension_in_prefs(&unpacked_edge), Some("2.1".into()));
    }

    #[test]
    fn merges_live_seen_scanned_and_not_installed_in_order() {
        let connected = vec!["ego".to_string(), "ego".to_string()];
        let seen = vec![
            SeenBrowser { process: "msedge".into(), last_seen: "2026-12-26 10:10:00".into() },
            SeenBrowser { process: "ego".into(), last_seen: "2026-12-26 10:22:00".into() },
        ];
        let mut installed = HashSet::new();
        installed.insert("msedge".into());
        installed.insert("chrome".into());
        installed.insert("brave".into());
        installed.insert("firefox".into()); // non-Chromium: excluded from NotInstalled
        installed.insert("doubao".into()); // non-browser AI desktop app: excluded
        installed.insert("ima.copilot".into()); // non-browser AI desktop app: excluded

        let mut scanned_ext = HashMap::new();
        scanned_ext.insert("chrome".into(), Some("2.1".into()));
        scanned_ext.insert("msedge".into(), Some("2.0".into()));

        let mut app_names = HashMap::new();
        app_names.insert("ego".into(), "ego (lite)".into());

        let rows = merge_statuses(&connected, &seen, &installed, &scanned_ext, &app_names);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].process, "ego");
        assert_eq!(rows[0].name, "ego (lite)");
        assert_eq!(rows[0].state, BrowserExtState::Connected);
        assert_eq!(rows[0].connections, 2);

        assert_eq!(rows[1].process, "msedge");
        assert_eq!(rows[1].state, BrowserExtState::Installed);
        assert_eq!(rows[1].ext_version.as_deref(), Some("2.0"));

        assert_eq!(rows[2].process, "chrome");
        assert_eq!(rows[2].state, BrowserExtState::Installed);
        assert_eq!(rows[2].ext_version.as_deref(), Some("2.1"));

        assert_eq!(rows[3].process, "brave");
        assert_eq!(rows[3].state, BrowserExtState::NotInstalled);
    }

    #[test]
    fn seen_browser_persists_and_updates_without_duplicates() {
        let dir = std::env::temp_dir().join(format!("kokatai-browser-ext-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        record_seen_at(&dir, "ego", "2026-12-26 09:00:00");
        record_seen_at(&dir, "msedge", "2026-12-26 09:30:00");
        record_seen_at(&dir, "ego", "2026-12-26 10:00:00");
        let list = load_seen(&dir);
        assert_eq!(list.len(), 2);
        let ego = list.iter().find(|s| s.process == "ego").unwrap();
        assert_eq!(ego.last_seen, "2026-12-26 10:00:00");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
