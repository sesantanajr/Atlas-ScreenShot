//! Small local log with a size limit. Never receives personal data, file names or typed keys.

use std::io::Write;
use std::sync::Mutex;

const MAX_BYTES: u64 = 256 * 1024;
static GATE: Mutex<()> = Mutex::new(());

pub fn write(source: &str, message: &str) {
    let _gate = GATE.lock();
    let dir = crate::paths::logs_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("atlas.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, dir.join("atlas.log.1"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{} [{source}] {message}", crate::time::utc_now().iso());
    }
}
