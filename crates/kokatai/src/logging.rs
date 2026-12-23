//! Small append-only daily file logger shared by the UI and daemon.
//! Rotation is by date; each process writes its own prefix so two processes
//! never interleave writes to the same file.

use chrono::Local;
use log::{LevelFilter, Log, Metadata, Record};
use parking_lot::Mutex;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

struct DailyLogger {
    dir: PathBuf,
    prefix: &'static str,
    state: Mutex<State>,
}

struct State {
    date: String,
    file: Option<File>,
}

impl DailyLogger {
    fn new(dir: PathBuf, prefix: &'static str) -> Self {
        Self { dir, prefix, state: Mutex::new(State { date: String::new(), file: None }) }
    }
}

impl Log for DailyLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let now = Local::now();
        let date = now.format("%Y-%m-%d").to_string();
        let mut state = self.state.lock();
        if state.date != date || state.file.is_none() {
            let _ = fs::create_dir_all(&self.dir);
            let path = self.dir.join(format!("{}-{}.log", self.prefix, date));
            state.file = OpenOptions::new().create(true).append(true).open(path).ok();
            state.date = date;
        }
        if let Some(file) = state.file.as_mut() {
            let _ = writeln!(
                file,
                "[{}] [{:<5}] {}: {}",
                now.format("%H:%M:%S"),
                record.level(),
                record.target(),
                record.args()
            );
            let _ = file.flush();
        }
    }

    fn flush(&self) {
        let mut state = self.state.lock();
        if let Some(file) = state.file.as_mut() {
            let _ = file.flush();
        }
    }
}

/// Initialise the process-wide logger writing into `<root>/logs/<prefix>-YYYY-MM-DD.log`.
pub fn init(root: &Path, prefix: &'static str) {
    let dir = root.join("logs");
    let _ = fs::create_dir_all(&dir);
    let logger = DailyLogger::new(dir, prefix);
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
}
