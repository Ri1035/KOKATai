#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! KOKATai 后台采集服务：启动 Tai 核心窗口跟踪器、本机网站统计 WebSocket
//! 服务，并持有单实例锁。

use anyhow::Context;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

fn main() {
    let Some(guard) = instance::acquire() else {
        // 已有实例（或单实例对象创建失败）。此时日志尚未初始化，直接退出。
        return;
    };

    let root = kokatai::data_root(std::env::args().skip(1));
    kokatai::logging::init(&root, "kokataid");
    log::info!("KOKATai {} 后台服务启动，数据目录：{}", kokatai::version(), root.display());

    if let Err(err) = run(root) {
        log::error!("后台服务退出：{err:#}");
    }
    drop(guard);
}

fn run(root: PathBuf) -> anyhow::Result<()> {
    use tai_core::tracker::{Shared, Tracker};
    use tai_core::webserver::WebServer;
    use tai_core::{Config, Db};

    let data_dir = root.join("Data");
    std::fs::create_dir_all(&data_dir).with_context(|| format!("创建数据目录：{}", data_dir.display()))?;

    let db_path = kokatai::paths::data_db(&root);
    let db = Arc::new(Db::open(&db_path).with_context(|| format!("打开数据库：{}", db_path.display()))?);
    let config_path = kokatai::paths::config_file(&root);
    let config = Config::load(&config_path).with_context(|| format!("读取配置：{}", config_path.display()))?;
    let shared = Shared::new(db, root.clone(), config);

    // 把追踪器的 sleep/wake 通知转发给已连接的浏览器扩展。
    let web_holder: Arc<parking_lot::Mutex<Option<WebServer>>> = Arc::new(parking_lot::Mutex::new(None));
    {
        let holder = Arc::clone(&web_holder);
        *shared.on_web.lock() = Some(Box::new(move |msg: &'static str| {
            if let Some(web) = holder.lock().as_ref() {
                web.broadcast(msg);
            }
        }));
    }

    // 在后台服务接受连接之前初始化本地数据与当天记录，避免首个网页消息
    // 到达时数据库尚未准备好。
    shared.db.set_host(&tai_core::ledger::host_id(&shared.data_dir));
    tai_core::legacy::clean_tmp(&shared.data_dir);
    if let Err(err) = shared.db.ensure_segment(chrono::Local::now().date_naive(), false) {
        log::error!("初始化今日记录失败：{err:#}");
    }

    let web = WebServer::start(shared.clone()).context("启动网站统计服务 127.0.0.1:8908")?;
    log::info!("网站统计服务已监听 ws://127.0.0.1:{}/TaiWebSentry", web.port());
    *web_holder.lock() = Some(web);

    let mut tracker = Tracker::start(shared.clone());
    log::info!("应用跟踪器已启动");

    loop {
        std::thread::sleep(Duration::from_secs(1));
        if !tracker.is_alive() {
            log::error!("应用跟踪器线程已退出");
            break;
        }
    }

    tracker.stop();
    if let Some(web) = web_holder.lock().as_mut() {
        web.stop();
    }
    log::info!("后台服务已停止");
    Ok(())
}

#[cfg(windows)]
mod instance {
    use windows::core::w;
    use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
    use windows::Win32::System::Threading::CreateMutexW;

    /// Keeps the named mutex alive for the lifetime of the process.
    pub struct Guard(HANDLE);

    impl Drop for Guard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    pub fn acquire() -> Option<Guard> {
        unsafe {
            let handle = CreateMutexW(None, false, w!("Local\\KOKATaiDaemon")).ok()?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                return None;
            }
            Some(Guard(handle))
        }
    }
}

#[cfg(not(windows))]
mod instance {
    pub struct Guard;

    pub fn acquire() -> Option<Guard> {
        Some(Guard)
    }
}
