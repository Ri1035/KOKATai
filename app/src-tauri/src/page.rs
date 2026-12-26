//! The page of the main window lives in processes of WebView2. When one of them ends on its own, the window stays white
//! and nothing says why: it is logged here, and the page is loaded again. Without the browser process the window needs a
//! new webview, so it is made again. Recording does not depend on any of this and goes on.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::{Condvar, Mutex};
use tai_core::diag::{self, Throttle};
use tai_core::i18n::{tr, trf};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewWindow, WebviewWindowBuilder};

use crate::AppState;

/// The page ended too often to be loaded again at once: it waits until the window is opened.
static GIVEN_UP: AtomicBool = AtomicBool::new(false);
/// The window is being made again.
static BUILDING: AtomicBool = AtomicBool::new(false);
/// Monotonic counter bumped on every show/hide/exit transition so pending background suspend/reclaim work cancels cleanly.
static HIDE_GEN: AtomicU64 = AtomicU64::new(0);
static IDLE_WAIT: (Mutex<u64>, Condvar) = (Mutex::new(0), Condvar::new());

/// Short delay after hiding before suspending the renderer, so the page finishes handling `tai://visible = false`.
const SUSPEND_DELAY: Duration = Duration::from_millis(1500);
/// Release the hidden WebView2 window (and all its child processes) after staying in the tray this long.
const IDLE_DESTROY_DELAY: Duration = Duration::from_secs(180);

/// Trim unused pages from the Rust host process working set (Windows).
#[cfg(windows)]
pub fn trim_working_set() {
    use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(not(windows))]
pub fn trim_working_set() {}

#[cfg(windows)]
fn set_memory_low(w: &WebviewWindow, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, ICoreWebView2_3, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows_core::Interface;
    let _ = w.with_webview(move |page| {
        if let Ok(core) = unsafe { page.controller().CoreWebView2() } {
            if !low {
                if let Ok(v3) = core.cast::<ICoreWebView2_3>() {
                    let _ = unsafe { v3.Resume() };
                }
            }
            if let Ok(v19) = core.cast::<ICoreWebView2_19>() {
                let level = if low {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                };
                let _ = unsafe { v19.SetMemoryUsageTargetLevel(level) };
            }
        }
    });
}

#[cfg(not(windows))]
fn set_memory_low(_: &WebviewWindow, _: bool) {}

#[cfg(windows)]
fn try_suspend(w: &WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use windows_core::Interface;
    let _ = w.with_webview(move |page| {
        if let Ok(core) = unsafe { page.controller().CoreWebView2() } {
            if let Ok(v3) = core.cast::<ICoreWebView2_3>() {
                let handler = webview2_com::TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
                let _ = unsafe { v3.TrySuspend(&handler) };
            }
        }
    });
}

#[cfg(not(windows))]
fn try_suspend(_: &WebviewWindow) {}

fn bump_hide_gen() -> u64 {
    let gen = HIDE_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let mut g = IDLE_WAIT.0.lock();
    *g = gen;
    IDLE_WAIT.1.notify_all();
    gen
}

fn wait_idle_gen(gen: u64, dur: Duration) -> bool {
    let deadline = Instant::now() + dur;
    let mut g = IDLE_WAIT.0.lock();
    while *g == gen {
        let now = Instant::now();
        if now >= deadline {
            return true;
        }
        IDLE_WAIT.1.wait_until(&mut g, deadline);
    }
    false
}

/// Cancel any pending suspend / idle-destroy timers (called on show and on exit).
pub fn cancel_idle() {
    bump_hide_gen();
}

/// Window is becoming visible: cancel idle timers and restore normal WebView2 memory / resume suspended renderer.
pub fn on_shown(app: &AppHandle) {
    bump_hide_gen();
    if let Some(w) = app.get_webview_window("main") {
        set_memory_low(&w, false);
    }
}

/// Window became hidden or minimized: immediately lower WebView2 memory target and trim host/DB memory,
/// then suspend the hidden renderer shortly after, and release the hidden WebView2 window after prolonged tray idle.
pub fn on_hidden(app: &AppHandle) {
    let gen = bump_hide_gen();
    if let Some(w) = app.get_webview_window("main") {
        set_memory_low(&w, true);
    }
    let h = app.clone();
    std::thread::spawn(move || {
        let shared = h.state::<AppState>().shared.clone();
        shared.db.release_memory();
        trim_working_set();

        if !wait_idle_gen(gen, SUSPEND_DELAY) {
            return;
        }
        if let Some(w) = h.get_webview_window("main") {
            let visible = w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false);
            if !visible {
                try_suspend(&w);
                trim_working_set();
            } else {
                return;
            }
        } else {
            return;
        }

        // Keep WebView2 alive under CDP debugging/benchmarking or when tray icon is hidden.
        if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_some()
            || !shared.config.read().general.show_tray_icon
        {
            return;
        }
        if !wait_idle_gen(gen, IDLE_DESTROY_DELAY) {
            return;
        }
        if let Some(w) = h.get_webview_window("main") {
            let visible = w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false);
            if !visible {
                match w.destroy() {
                    Ok(()) => {
                        log::info!("idle window released to save memory");
                        shared.db.release_memory();
                        trim_working_set();
                    }
                    Err(e) => log::debug!("idle window release skipped: {e}"),
                }
            }
        }
    });
}

/// Create the main window synchronously during Tauri setup (normal launch / CDP mode).
pub fn create_main_window(app: &AppHandle) -> anyhow::Result<WebviewWindow> {
    build(app, None)
}

/// The window is about to be shown: load the page again if it was given up.
pub fn revive(w: &WebviewWindow) {
    if GIVEN_UP.swap(false, Ordering::Relaxed) {
        log::info!("loading the page again for the window");
        if let Err(e) = w.reload() {
            log::warn!("page not loaded: {e}");
        }
    }
}

/// Look after the processes behind the page of the main window. Once for every window that is made.
#[cfg(windows)]
pub fn watch(app: &AppHandle) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED, COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE,
    };
    let Some(w) = app.get_webview_window("main") else { return };
    let h = app.clone();
    // A page that dies again and again is left alone after a few times.
    let reloads = Mutex::new(Throttle::new(Duration::from_secs(600), 3));
    let slow = Mutex::new(Throttle::new(Duration::from_secs(600), 1));
    let r = w.with_webview(move |page| {
        let mut count = 0;
        let failed = webview2_com::ProcessFailedEventHandler::create(Box::new(move |core, args| {
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            if let Some(a) = &args {
                unsafe { a.ProcessFailedKind(&mut kind)? };
            }
            match kind {
                COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => {
                    count += 1;
                    if reloads.lock().check(&count.to_string(), Instant::now()).is_none() {
                        log::error!("the page process ended again; not loading it before the window is opened");
                        GIVEN_UP.store(true, Ordering::Relaxed);
                        return Ok(());
                    }
                    log::error!("the page process ended on its own; loading the page again");
                    match core {
                        Some(c) => unsafe { c.Reload() },
                        None => Ok(()),
                    }
                }
                // the end of the session, not a crash
                COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED if tai_core::win::shutting_down() => Ok(()),
                COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => {
                    let h = h.clone();
                    std::thread::spawn(move || lost(&h));
                    Ok(())
                }
                COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE => {
                    if slow.lock().check("", Instant::now()).is_some() {
                        log::warn!("the page does not respond");
                    }
                    Ok(())
                }
                // the GPU process and helpers: WebView2 starts them again itself
                k => {
                    log::warn!("a WebView2 process ended (kind {})", k.0);
                    Ok(())
                }
            }
        }));
        let mut token = 0;
        let added = unsafe { page.controller().CoreWebView2().and_then(|c| c.add_ProcessFailed(&failed, &mut token)) };
        if let Err(e) = added {
            log::warn!("page process not watched: {e}");
        }
    });
    if let Err(e) = r {
        log::warn!("page process not watched: {e}");
    }
}

#[cfg(not(windows))]
pub fn watch(_: &AppHandle) {}

/// WebView2 is gone, and with it the page. The window goes too: it could only stay white, and every message to its page
/// would fail. An open one comes back at once, a hidden one when it is opened. Not on the main thread.
fn lost(app: &AppHandle) {
    static TIMES: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
    let Some(w) = app.get_webview_window("main") else { return };
    let open = w.is_visible().unwrap_or(false);
    let minimized = w.is_minimized().unwrap_or(false);
    let at = w.outer_position().ok().filter(|_| open && !minimized);
    log::error!("WebView2 ended on its own; the window {}", if open { "is made again" } else { "waits until it is opened" });
    if let Err(e) = w.destroy() {
        log::error!("the window without a page stays: {e}");
        return;
    }
    if !open {
        return;
    }
    let often = {
        let mut t = TIMES.lock();
        let now = Instant::now();
        t.retain(|x| now.duration_since(*x) < Duration::from_secs(600));
        t.push(now);
        t.len() > 3
    };
    if often {
        log::error!("WebView2 ended four times within ten minutes");
        return failed(app, tr("rs.window.often"));
    }
    make(app, at, minimized);
}

/// Open the window although there is none, see [`lost`].
pub fn open_again(app: &AppHandle) {
    let h = app.clone();
    // Never on the main thread: making a webview there waits for itself.
    std::thread::spawn(move || make(&h, None, false));
}

fn make(app: &AppHandle, at: Option<PhysicalPosition<i32>>, minimized: bool) {
    if BUILDING.swap(true, Ordering::SeqCst) {
        return;
    }
    let r = build(app, at);
    BUILDING.store(false, Ordering::SeqCst);
    match r {
        Ok(w) => {
            log::info!("the window is there again");
            if minimized {
                let _ = w.minimize();
            } else {
                crate::show_main_window(app);
            }
        }
        Err(e) => failed(app, &format!("{e:#}")),
    }
}

fn build(app: &AppHandle, at: Option<PhysicalPosition<i32>>) -> anyhow::Result<WebviewWindow> {
    // Its name is free once the old one is really gone.
    for _ in 0..100 {
        if app.get_webview_window("main").is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let conf = app.config().app.windows.iter().find(|w| w.label == "main").cloned();
    let conf = conf.ok_or_else(|| anyhow::anyhow!("no main window in the configuration"))?;
    let w = WebviewWindowBuilder::from_config(app, &conf)?.build()?;
    watch(app);
    GIVEN_UP.store(false, Ordering::Relaxed);
    crate::PAGE_SHOWN.store(true, Ordering::Relaxed);
    let st = app.state::<AppState>();
    if st.shared.config.read().general.zoom_percent() != 100 {
        crate::zoom::apply(app);
    }
    let g = *st.geometry.lock();
    if let Some((width, height)) = g.size {
        let _ = w.set_size(LogicalSize::new(width, height));
        let _ = w.center();
    }
    // Before it is maximized: that happens on the screen it is on.
    if let Some(p) = at {
        let _ = w.set_position(p);
    }
    if g.maximized {
        let _ = w.maximize();
    }
    Ok(w)
}

fn failed(app: &AppHandle, err: &str) {
    static ASKING: AtomicBool = AtomicBool::new(false);
    log::error!("the window cannot be opened: {err}");
    // One message at a time, however often the icon is clicked.
    if ASKING.swap(true, Ordering::SeqCst) {
        return;
    }
    #[cfg(windows)]
    tai_core::win::error_box(tr("rs.window.title"), &trf("rs.window.text", &[("err", &err), ("log", &diag::log_dir(&app.state::<AppState>().shared.data_dir).display())]));
    ASKING.store(false, Ordering::SeqCst);
}
