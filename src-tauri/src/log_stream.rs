//! Live log streaming for the renderer.
//!
//! Tunnel logs are streamed by tailing their file: providers disagree about
//! who writes it (frpc writes `log.to` itself, while cloudflared prints to
//! stdout and the pump writes the file), so the file is the only source that
//! covers both. While a tunnel log view is open, a task polls the file and
//! emits only the bytes appended since the last read.
//!
//! Application logs are written through [`LogStream::with_app_write`], so they
//! are queued and flushed in the same call that persists them and need no
//! polling.
//!
//! Every subscription carries an `epoch`; chunks echo it so the renderer can
//! discard chunks that predate the snapshot it just applied. Tail chunks also
//! carry `reset` when the file was truncated (the tunnel restarted).

use crate::models::ApiResponse;
use crate::system::SystemService;
use serde_json::json;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Runtime};

pub const TUNNEL_LOG_CHANNEL: &str = "tunnel:log";
pub const APP_LOG_CHANNEL: &str = "app:log";

/// Lines returned in a watch snapshot.
pub const SNAPSHOT_MAX_LINES: usize = 500;
/// Flush queued application log lines once this many are waiting.
const FLUSH_LINE_THRESHOLD: usize = 64;
/// Coalescing window for application log lines.
const FLUSH_INTERVAL: Duration = Duration::from_millis(150);
/// How often watched tunnel log files are checked for new bytes.
const TAIL_INTERVAL: Duration = Duration::from_millis(150);
/// Upper bound of bytes read from a growing file per poll.
const TAIL_READ_LIMIT: u64 = 256 * 1024;
/// Guard against unbounded memory if a writer never finishes a line.
const MAX_PENDING_BYTES: usize = 64 * 1024;

static STREAM: OnceLock<Arc<LogStream>> = OnceLock::new();

pub fn stream() -> &'static Arc<LogStream> {
    STREAM.get_or_init(|| Arc::new(LogStream::default()))
}

/// Installs the app handle used to emit streamed chunks. Lines written before
/// this call are only persisted, which is fine because nothing can be watching
/// yet.
pub fn attach<R: Runtime>(app: AppHandle<R>) {
    stream().attach(app);
}

/// Type-erased emitter so the stream works with any Tauri runtime (the real
/// one and the mock runtime used by tests).
type EmitFn = Arc<dyn Fn(&str, serde_json::Value) + Send + Sync>;

pub struct Snapshot {
    pub epoch: u64,
    pub content: String,
}

#[derive(Default)]
struct Inner {
    emit: Option<EmitFn>,
    next_epoch: u64,
    /// Watched tunnel id -> subscription epoch.
    tunnel_watchers: HashMap<String, u64>,
    app_epoch: Option<u64>,
    pending_app: Vec<String>,
    flush_scheduled: bool,
}

#[derive(Default)]
pub struct LogStream {
    inner: Mutex<Inner>,
}

impl LogStream {
    /// Installs the app handle used to emit chunks. Separate from the global
    /// [`attach`] so tests can use an isolated instance.
    pub fn attach<R: Runtime>(&self, app: AppHandle<R>) {
        let emit: EmitFn = Arc::new(move |event, data| {
            let _ = app.emit(event, ApiResponse::success(data));
        });
        self.lock().emit = Some(emit);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        // The lock only guards in-memory state; a poisoned lock would mean a
        // logging path panicked, so recover instead of losing all future logs.
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Starts streaming a tunnel's log and returns the file tail as it exists
    /// now. Bytes appended after the snapshot are picked up by the tail task.
    pub fn watch_tunnel(self: &Arc<Self>, tunnel_id: &str, log_path: &Path) -> Snapshot {
        let epoch = {
            let mut inner = self.lock();
            let epoch = inner.next_epoch;
            inner.next_epoch += 1;
            inner.tunnel_watchers.insert(tunnel_id.to_string(), epoch);
            epoch
        };
        let (lines, offset) =
            SystemService::read_log_tail_with_offset(log_path, SNAPSHOT_MAX_LINES);
        self.spawn_tail(tunnel_id.to_string(), epoch, log_path.to_path_buf(), offset);
        Snapshot {
            epoch,
            content: lines.join("\n"),
        }
    }

    pub fn unwatch_tunnel(&self, tunnel_id: &str) {
        self.lock().tunnel_watchers.remove(tunnel_id);
    }

    pub fn watch_app(&self, log_path: &Path) -> Snapshot {
        let content;
        let epoch;
        {
            let mut inner = self.lock();
            epoch = inner.next_epoch;
            inner.next_epoch += 1;
            inner.app_epoch = Some(epoch);
            inner.pending_app.clear();
            let len = std::fs::metadata(log_path).map(|m| m.len()).unwrap_or(0);
            drop(inner);
            content =
                SystemService::read_log_tail_until(log_path, len, SNAPSHOT_MAX_LINES).join("\n");
        }
        Snapshot { epoch, content }
    }

    pub fn unwatch_app(&self) {
        let mut inner = self.lock();
        inner.app_epoch = None;
        inner.pending_app.clear();
    }

    /// Writes an application log line via `write` and queues it for the open
    /// log view. The write and the queue update share a lock with
    /// [`Self::watch_app`], so a snapshot cannot miss or duplicate the line.
    pub fn with_app_write<F>(self: &Arc<Self>, line: &str, write: F)
    where
        F: FnOnce(),
    {
        let (queued, full) = {
            let mut inner = self.lock();
            write();
            let queued = inner.app_epoch.is_some();
            if queued {
                inner.pending_app.push(line.to_string());
            }
            (queued, inner.pending_app.len() >= FLUSH_LINE_THRESHOLD)
        };
        if queued {
            if full {
                self.flush();
            } else {
                self.schedule_flush();
            }
        }
    }

    fn schedule_flush(self: &Arc<Self>) {
        {
            let mut inner = self.lock();
            if inner.flush_scheduled {
                return;
            }
            inner.flush_scheduled = true;
        }
        let stream = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(FLUSH_INTERVAL).await;
            stream.flush();
        });
    }

    /// Emits queued application log lines. Safe to call at any time.
    pub fn flush(&self) {
        let (emit, app_batch) = {
            let mut inner = self.lock();
            inner.flush_scheduled = false;
            let emit = inner.emit.clone();
            let app_batch = match inner.app_epoch {
                Some(epoch) if !inner.pending_app.is_empty() => {
                    (epoch, std::mem::take(&mut inner.pending_app))
                }
                _ => {
                    inner.pending_app.clear();
                    (0, Vec::new())
                }
            };
            (emit, app_batch)
        };

        let Some(emit) = emit else {
            return;
        };
        if !app_batch.1.is_empty() {
            emit(
                APP_LOG_CHANNEL,
                json!({
                    "epoch": app_batch.0,
                    "lines": app_batch.1,
                }),
            );
        }
    }

    fn is_watching(&self, tunnel_id: &str, epoch: u64) -> bool {
        self.lock().tunnel_watchers.get(tunnel_id) == Some(&epoch)
    }

    fn spawn_tail(self: &Arc<Self>, tunnel_id: String, epoch: u64, path: PathBuf, offset: u64) {
        let stream = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let mut offset = offset;
            let mut pending = Vec::new();
            loop {
                tokio::time::sleep(TAIL_INTERVAL).await;
                if !stream.is_watching(&tunnel_id, epoch) {
                    break;
                }
                let Some((lines, reset)) = read_growth(&path, &mut offset, &mut pending) else {
                    continue;
                };
                if reset || !lines.is_empty() {
                    stream.emit_tunnel_chunk(&tunnel_id, epoch, lines, reset);
                }
            }
        });
    }

    fn emit_tunnel_chunk(&self, tunnel_id: &str, epoch: u64, lines: Vec<String>, reset: bool) {
        let emit = {
            let inner = self.lock();
            if inner.tunnel_watchers.get(tunnel_id) != Some(&epoch) {
                return;
            }
            let Some(emit) = inner.emit.clone() else {
                return;
            };
            emit
        };
        emit(
            TUNNEL_LOG_CHANNEL,
            json!({
                "tunnelId": tunnel_id,
                "epoch": epoch,
                "reset": reset,
                "lines": lines,
            }),
        );
    }
}

/// Reads bytes appended since `offset`. Returns complete lines and whether the
/// file was truncated (the tunnel process restarted). `pending` holds an
/// unterminated line across polls.
fn read_growth(
    path: &Path,
    offset: &mut u64,
    pending: &mut Vec<u8>,
) -> Option<(Vec<String>, bool)> {
    let mut file = File::open(path).ok()?;
    let len = file.metadata().ok()?.len();

    let mut reset = false;
    if len < *offset {
        // The process recreated its log file on restart.
        *offset = 0;
        pending.clear();
        reset = true;
    }
    if len == *offset {
        return if reset {
            Some((Vec::new(), true))
        } else {
            None
        };
    }

    file.seek(SeekFrom::Start(*offset)).ok()?;
    let to_read = (len - *offset).min(TAIL_READ_LIMIT);
    let mut bytes = Vec::new();
    file.take(to_read).read_to_end(&mut bytes).ok()?;
    *offset += bytes.len() as u64;
    pending.extend_from_slice(&bytes);

    let complete_len = pending
        .iter()
        .rposition(|&byte| byte == b'\n')
        .map_or(0, |pos| pos + 1);
    let complete: Vec<u8> = pending.drain(..complete_len).collect();
    let mut lines = split_lines(&complete);
    if pending.len() > MAX_PENDING_BYTES {
        lines.push(String::from_utf8_lossy(pending).into_owned());
        pending.clear();
    }
    Some((lines, reset))
}

fn split_lines(bytes: &[u8]) -> Vec<String> {
    let mut parts: Vec<&[u8]> = bytes.split(|&byte| byte == b'\n').collect();
    // Content ending with '\n' leaves one trailing empty item.
    if matches!(parts.last(), Some(part) if part.is_empty()) {
        parts.pop();
    }
    parts
        .into_iter()
        .map(|line| {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            String::from_utf8_lossy(line).into_owned()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    fn temp_log(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "frpc-desktop-log-stream-{}-{}",
            std::process::id(),
            name
        ));
        let _ = fs::create_dir_all(&dir);
        dir.join("test.log")
    }

    fn append(path: &Path, text: &str) {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        file.write_all(text.as_bytes()).unwrap();
    }

    #[test]
    fn watch_snapshot_excludes_later_lines() {
        let path = temp_log("snapshot");
        let _ = fs::remove_file(&path);
        let stream = Arc::new(LogStream::default());

        append(&path, "old\n");
        let first = stream.watch_tunnel("t1", &path);
        assert_eq!(first.content, "old");
        assert_eq!(first.epoch, 0);

        append(&path, "new\n");
        let second = stream.watch_tunnel("t1", &path);
        assert_eq!(second.content, "old\nnew");
        assert_eq!(second.epoch, 1);

        stream.unwatch_tunnel("t1");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn snapshot_reports_the_offset_of_an_unfinished_line() {
        let path = temp_log("partial");
        let _ = fs::remove_file(&path);
        let stream = Arc::new(LogStream::default());

        append(&path, "done\nhalf");
        let snapshot = stream.watch_tunnel("t1", &path);
        assert_eq!(snapshot.content, "done");
        assert_eq!(
            SystemService::read_log_tail_with_offset(&path, 500).1,
            5,
            "the offset must point at the start of the unfinished line"
        );

        stream.unwatch_tunnel("t1");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn growth_reader_returns_complete_lines_only() {
        let path = temp_log("growth");
        let _ = fs::remove_file(&path);
        let mut offset = 0;
        let mut pending = Vec::new();

        append(&path, "a\nb\npart");
        let (lines, reset) = read_growth(&path, &mut offset, &mut pending).unwrap();
        assert_eq!(lines, vec!["a", "b"]);
        assert!(!reset);

        append(&path, "ial\r\n");
        let (lines, reset) = read_growth(&path, &mut offset, &mut pending).unwrap();
        assert_eq!(lines, vec!["partial"]);
        assert!(!reset);

        // No new bytes means no event.
        assert!(read_growth(&path, &mut offset, &mut pending).is_none());

        // A truncated file restarts from the beginning.
        fs::write(&path, "fresh\n").unwrap();
        let (lines, reset) = read_growth(&path, &mut offset, &mut pending).unwrap();
        assert_eq!(lines, vec!["fresh"]);
        assert!(reset);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn tail_emits_appended_lines_to_the_renderer() {
        use tauri::Listener;

        let app = tauri::test::mock_app();
        let path = temp_log("tail-emit");
        let _ = fs::remove_file(&path);
        append(&path, "old\n");

        let stream = Arc::new(LogStream::default());
        stream.attach(app.handle().clone());
        let (tx, rx) = std::sync::mpsc::channel();
        let listener = app.listen(TUNNEL_LOG_CHANNEL, move |event| {
            let _ = tx.send(event.payload().to_string());
        });

        let snapshot = stream.watch_tunnel("t1", &path);
        assert_eq!(snapshot.content, "old");

        append(&path, "new\n");
        let payload = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("expected a streamed chunk");
        assert!(
            payload.contains(r#""new""#),
            "unexpected payload: {payload}"
        );
        assert!(payload.contains(r#""reset":false"#));

        stream.unwatch_tunnel("t1");
        app.unlisten(listener);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn app_writes_are_only_queued_while_watched() {
        let path = temp_log("app");
        let _ = fs::remove_file(&path);
        let stream = Arc::new(LogStream::default());

        stream.with_app_write("line", || append(&path, "line\n"));
        assert!(stream.lock().pending_app.is_empty());

        stream.watch_app(&path);
        stream.with_app_write("line", || append(&path, "line\n"));
        assert_eq!(stream.lock().pending_app, vec!["line".to_string()]);

        let _ = fs::remove_file(&path);
    }
}
