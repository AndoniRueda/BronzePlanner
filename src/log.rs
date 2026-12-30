//! Log mínimo a fichero (y a consola si hay una adjunta).

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

static FILE: Mutex<Option<File>> = Mutex::new(None);
const MAX_SIZE: u64 = 512 * 1024;

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("bronzePlanner")
}

fn log_path() -> PathBuf {
    data_dir().join("bronzeplanner.log")
}

pub fn init() {
    let _ = std::fs::create_dir_all(data_dir());
    let too_big = std::fs::metadata(log_path()).map(|m| m.len() > MAX_SIZE).unwrap_or(false);
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(!too_big)
        .truncate(too_big)
        .open(log_path())
        .ok();
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = file;
}

pub fn write(msg: std::fmt::Arguments) {
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    let line = format!(
        "[{:04}-{:02}-{:02} {:02}:{:02}:{:02}] {}\n",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, msg
    );
    eprint!("{line}");
    let mut guard = FILE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(f) = guard.as_mut() {
        // El proceso de fondo puede pasar semanas sin reiniciarse: recortar también aquí.
        if f.metadata().is_ok_and(|m| m.len() > MAX_SIZE) {
            let _ = f.set_len(0);
        }
        let _ = f.write_all(line.as_bytes());
    }
}

#[macro_export]
macro_rules! log {
    ($($t:tt)*) => { $crate::log::write(format_args!($($t)*)) };
}
