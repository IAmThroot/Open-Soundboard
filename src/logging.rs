use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 1024 * 1024;
const LOG_FILE_NAME: &str = "open-soundboard.log";
const MAX_ROTATED: usize = 2;

struct RotatingFile {
    dir: PathBuf,
    file: Option<File>,
    size: u64,
}

impl RotatingFile {
    fn open(dir: PathBuf) -> Option<Self> {
        fs::create_dir_all(&dir).ok()?;
        let path = dir.join(LOG_FILE_NAME);
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .ok()?;
        Some(Self {
            dir,
            file: Some(file),
            size,
        })
    }

    fn rotate_if_needed(&mut self, incoming: usize) {
        if self.size.saturating_add(incoming as u64) <= MAX_LOG_BYTES {
            return;
        }
        self.file = None;
        rotate_files(&self.dir, LOG_FILE_NAME, MAX_ROTATED);
        let path = self.dir.join(LOG_FILE_NAME);
        if let Ok(file) = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&path)
        {
            self.file = Some(file);
            self.size = 0;
        }
    }

    fn write_line(&mut self, line: &str) {
        self.rotate_if_needed(line.len());
        if self.file.is_none() {
            let path = self.dir.join(LOG_FILE_NAME);
            if let Ok(file) = OpenOptions::new().create(true).append(true).open(&path) {
                self.size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                self.file = Some(file);
            }
        }
        if let Some(file) = self.file.as_mut() {
            if file.write_all(line.as_bytes()).is_ok() {
                self.size = self.size.saturating_add(line.len() as u64);
            }
        }
    }
}

fn rotate_files(dir: &Path, base_name: &str, max_rotated: usize) {
    for idx in (1..=max_rotated).rev() {
        let src = if idx == 1 {
            dir.join(base_name)
        } else {
            dir.join(format!("{base_name}.{}", idx - 1))
        };
        let dst = dir.join(format!("{base_name}.{idx}"));
        if src.exists() {
            let _ = fs::rename(&src, &dst);
        }
    }
}

struct AppLogger {
    inner: env_logger::Logger,
    file: Option<Mutex<RotatingFile>>,
}

impl log::Log for AppLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        self.inner.enabled(metadata)
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        self.inner.log(record);
        if let Some(mutex) = &self.file {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let stamp = format_utc(ts);
            let line = format!(
                "[{stamp}] [{}] [{}] {}\n",
                record.level(),
                record.target(),
                record.args()
            );
            if let Ok(mut guard) = mutex.lock() {
                guard.write_line(&line);
            }
        }
    }

    fn flush(&self) {
        self.inner.flush();
        if let Some(mutex) = &self.file {
            if let Ok(mut guard) = mutex.lock() {
                if let Some(file) = guard.file.as_mut() {
                    let _ = file.flush();
                }
            }
        }
    }
}

fn format_utc(unix_secs: u64) -> String {
    let secs_of_day = unix_secs % 86_400;
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's civil-from-days algorithm (UTC, proleptic Gregorian).
    let z = (unix_secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}Z")
}

pub fn init() {
    let inner =
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).build();
    let max_level = inner.filter();
    let file = crate::paths::logs_dir()
        .and_then(RotatingFile::open)
        .map(Mutex::new);
    let logger = AppLogger { inner, file };
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(max_level);
    }
}

pub fn open_logs_folder() -> Result<(), String> {
    let dir = crate::paths::logs_dir().ok_or("Could not locate the logs folder.")?;
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create logs folder: {e}"))?;
    #[cfg(target_os = "windows")]
    let status = std::process::Command::new("explorer").arg(&dir).spawn();
    #[cfg(target_os = "macos")]
    let status = std::process::Command::new("open").arg(&dir).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let status = std::process::Command::new("xdg-open").arg(&dir).spawn();
    status
        .map(|_| ())
        .map_err(|e| format!("Could not open logs folder: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_files_shifts_existing_logs() {
        let dir = std::env::temp_dir().join(format!("osb-log-rotate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(LOG_FILE_NAME), b"current").unwrap();
        fs::write(dir.join(format!("{LOG_FILE_NAME}.1")), b"older").unwrap();

        rotate_files(&dir, LOG_FILE_NAME, MAX_ROTATED);

        assert!(!dir.join(LOG_FILE_NAME).exists());
        assert_eq!(
            fs::read_to_string(dir.join(format!("{LOG_FILE_NAME}.1"))).unwrap(),
            "current"
        );
        assert_eq!(
            fs::read_to_string(dir.join(format!("{LOG_FILE_NAME}.2"))).unwrap(),
            "older"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
