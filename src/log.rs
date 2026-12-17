//! Log mínimo a fichero (y a consola si hay una adjunta).

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

static FILE: Mutex<Option<File>> = Mutex::new(None);
const MAX_SIZE: u64 = 512 * 1024;

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("bronzePlanner")
}

pub fn init() {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("bronzeplanner.log");
    let too_big = std::fs::metadata(&path).map(|m| m.len() > MAX_SIZE).unwrap_or(false);
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(!too_big)
        .truncate(too_big)
        .open(path)
        .ok();
    *FILE.lock().unwrap() = file;
}

pub fn write(msg: std::fmt::Arguments) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    // Hora UTC hh:mm:ss: suficiente para depurar sin arrastrar una crate de fechas.
    let line = format!("[{:02}:{:02}:{:02}] {}\n", (secs / 3600) % 24, (secs / 60) % 60, secs % 60, msg);
    eprint!("{line}");
    if let Some(f) = FILE.lock().unwrap().as_mut() {
        let _ = f.write_all(line.as_bytes());
    }
}

#[macro_export]
macro_rules! log {
    ($($t:tt)*) => { $crate::log::write(format_args!($($t)*)) };
}
