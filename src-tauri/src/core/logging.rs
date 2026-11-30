use chrono::Utc;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Privacy-safe operational logger.
///
/// Records timestamps, log levels, and operational event codes only.
/// Callers MUST NOT pass personal information (names, emails, phones,
/// document contents, or user-authored profile values) into `detail`.
#[derive(Debug, Clone)]
pub struct AppLogger {
    log_file: PathBuf,
}

impl AppLogger {
    pub fn new(data_dir: &Path) -> Self {
        let log_dir = data_dir.join("logs");
        let _ = fs::create_dir_all(&log_dir);
        Self {
            log_file: log_dir.join("praxis.log"),
        }
    }

    pub fn info(&self, event: &str, detail: &str) {
        self.write_line("INFO", event, detail);
    }

    pub fn warn(&self, event: &str, detail: &str) {
        self.write_line("WARN", event, detail);
    }

    pub fn error(&self, event: &str, detail: &str) {
        self.write_line("ERROR", event, detail);
    }

    pub fn log_path(&self) -> &Path {
        &self.log_file
    }

    fn write_line(&self, level: &str, event: &str, detail: &str) {
        if let Some(parent) = self.log_file.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file)
        {
            let ts = Utc::now().to_rfc3339();
            let sanitized_detail = detail.replace(['\r', '\n'], " ");
            let _ = writeln!(file, "[{ts}] [{level}] event={event} detail={sanitized_detail}");
        }
    }
}
