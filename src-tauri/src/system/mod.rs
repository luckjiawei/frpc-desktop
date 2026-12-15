pub mod app_lock;
pub mod detector;
pub mod logger;
mod usage;
pub use detector::{DetectFrpcResult, FrpcDetector};

use crate::models::ApiResponse;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use usage::AppUsageSampler;

/// Upper bound on how much of a log file a tail read scans. Log views only
/// need the newest lines, so huge files stay cheap to open.
const MAX_TAIL_BYTES: u64 = 512 * 1024;

pub struct SystemService;

impl SystemService {
    pub fn start_usage_poller(app: AppHandle) {
        tauri::async_runtime::spawn_blocking(move || {
            let mut sampler = AppUsageSampler::new();
            loop {
                std::thread::sleep(Duration::from_secs(3));
                let usage = sampler.sample();
                let _ = app.emit("system:watchSystemUsage", ApiResponse::success(usage));
            }
        });
    }

    pub fn open_url(url: &str) -> anyhow::Result<()> {
        open::that(url)?;
        Ok(())
    }

    pub fn open_path<P: AsRef<Path>>(path: P) -> anyhow::Result<()> {
        open::that(path.as_ref())?;
        Ok(())
    }

    pub fn read_log_tail<P: AsRef<Path>>(path: P, max_lines: usize) -> Vec<String> {
        Self::read_log_tail_with_offset(path, max_lines).0
    }

    /// Reads the last complete lines of a file and reports the byte offset just
    /// past them. When the file ends with a partially written line, that line
    /// is excluded and the offset points at its start so a tailer can read it
    /// once it is complete.
    pub fn read_log_tail_with_offset<P: AsRef<Path>>(
        path: P,
        max_lines: usize,
    ) -> (Vec<String>, u64) {
        let path = path.as_ref();
        let end = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        Self::read_log_tail_through(path, end, max_lines)
    }

    /// Like [`Self::read_log_tail`], but only considers bytes before `end`.
    pub fn read_log_tail_until<P: AsRef<Path>>(path: P, end: u64, max_lines: usize) -> Vec<String> {
        Self::read_log_tail_through(path, end, max_lines).0
    }

    /// Reads at most the last `max_lines` lines that existed before `end`.
    /// Scanning is bounded to the final [`MAX_TAIL_BYTES`] so reading a large
    /// log does not grow with the file size.
    fn read_log_tail_through<P: AsRef<Path>>(
        path: P,
        end: u64,
        max_lines: usize,
    ) -> (Vec<String>, u64) {
        let path = path.as_ref();
        let Ok(mut file) = File::open(path) else {
            return (Vec::new(), 0);
        };
        let len = file.metadata().map(|m| m.len()).unwrap_or(0).min(end);
        let start = len.saturating_sub(MAX_TAIL_BYTES);
        if file.seek(SeekFrom::Start(start)).is_err() {
            return (Vec::new(), len);
        }

        let mut bytes = Vec::new();
        if file.take(len - start).read_to_end(&mut bytes).is_err() {
            return (Vec::new(), len);
        }

        // A file being appended to may end with an incomplete line; leave it
        // for the tailer by reporting the offset where it starts.
        let complete_len = bytes
            .iter()
            .rposition(|&byte| byte == b'\n')
            .map_or(0, |pos| pos + 1);
        let offset = len - (bytes.len() - complete_len) as u64;

        let complete = &bytes[..complete_len];
        let mut lines: Vec<String> = complete
            .split(|&byte| byte == b'\n')
            .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
            .map(|line| String::from_utf8_lossy(line).into_owned())
            .collect();
        // Splitting content that ends with '\n' leaves one trailing empty item.
        if complete_len > 0 {
            lines.pop();
        }
        // A tail read that starts mid-file begins with a partial line.
        if start > 0 && !lines.is_empty() {
            lines.remove(0);
        }
        if lines.len() > max_lines {
            lines = lines.split_off(lines.len() - max_lines);
        }
        (lines, offset)
    }

    pub async fn check_latest_release() -> Option<serde_json::Value> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("frpc-desktop/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(5))
            .build()
            .ok()?;

        let urls = [
            "https://gh.jwinks.com/api/repos/luckjiawei/frpc-desktop/releases/latest",
            "https://api.github.com/repos/luckjiawei/frpc-desktop/releases/latest",
        ];

        for url in urls {
            if let Ok(resp) = client.get(url).send().await {
                if resp.status().is_success() {
                    if let Ok(val) = resp.json::<serde_json::Value>().await {
                        return Some(val);
                    }
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn log_tail_reads_only_the_end_of_large_files() {
        let path =
            std::env::temp_dir().join(format!("frpc-desktop-tail-test-{}.log", std::process::id()));
        let mut file = File::create(&path).unwrap();
        for index in 0..60000 {
            writeln!(file, "line {:05}", index).unwrap();
        }
        file.flush().unwrap();
        let len = std::fs::metadata(&path).unwrap().len();
        assert!(len > MAX_TAIL_BYTES);

        let lines = SystemService::read_log_tail(&path, 500);
        assert_eq!(lines.len(), 500);
        assert_eq!(lines.first().unwrap(), "line 59500");
        assert_eq!(lines.last().unwrap(), "line 59999");

        // Bounding the read at an earlier offset excludes newer lines.
        let older = SystemService::read_log_tail_until(&path, len / 2, 500);
        assert_eq!(older.len(), 500);
        assert_eq!(older.last().unwrap(), "line 29999");

        let _ = std::fs::remove_file(&path);
    }
}
