pub mod collect;
pub mod package;
pub mod redact;

use crate::db::DbManager;
use crate::models::ApiResponse;
use crate::process::RuntimeManager;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

pub const PROGRESS_CHANNEL: &str = "diagnosticsProgress";

fn default_log_range() -> String {
    "24h".to_string()
}

fn default_strict_privacy() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub scope: String,
    #[serde(default)]
    pub instance_id: Option<String>,
    #[serde(default = "default_log_range")]
    pub log_range: String,
    #[serde(default = "default_strict_privacy")]
    pub strict_privacy: bool,
    #[serde(default)]
    pub target_dir: Option<String>,
}

impl ExportRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.scope != "current" && self.scope != "all" {
            return Err("Invalid scope".to_string());
        }
        if !matches!(self.log_range.as_str(), "1h" | "24h" | "7d") {
            return Err("Invalid logRange".to_string());
        }
        if let Some(dir) = self.target_dir.as_deref() {
            if dir.trim().is_empty() {
                return Err("Invalid targetDir".to_string());
            }
        }
        Ok(())
    }

    pub fn log_range_hours(&self) -> i64 {
        match self.log_range.as_str() {
            "1h" => 1,
            "7d" => 7 * 24,
            _ => 24,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ExportRequest;

    #[test]
    fn omitted_strict_privacy_defaults_to_on() {
        let request: ExportRequest = serde_json::from_str(r#"{"scope":"all"}"#).unwrap();
        assert!(request.strict_privacy);
        assert_eq!(request.log_range, "24h");
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportCounts {
    pub instances: usize,
    pub log_files: usize,
    pub redacted_fields: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub file_path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub counts: ExportCounts,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticsProgress {
    pub stage: String,
    pub percent: u8,
}

#[derive(Debug, Clone)]
pub struct DiagnosticsPaths {
    pub config_dir: PathBuf,
    pub log_dir: PathBuf,
    pub app_log_path: PathBuf,
    pub downloads_dir: PathBuf,
}

fn emit_progress(app: &AppHandle, stage: &str, percent: u8) {
    let _ = app.emit(
        PROGRESS_CHANNEL,
        ApiResponse::success(DiagnosticsProgress {
            stage: stage.to_string(),
            percent,
        }),
    );
}

pub async fn run_export(
    app: AppHandle,
    db: &DbManager,
    runtime: &RuntimeManager,
    paths: DiagnosticsPaths,
    request: ExportRequest,
) -> Result<ExportResult, String> {
    request.validate()?;
    emit_progress(&app, "collecting", 10);
    let collected = collect::collect(db, runtime, &paths, &request).await?;
    emit_progress(&app, "packaging", 65);
    let result = package::create_zip(collected, &request, &paths)?;
    emit_progress(&app, "finalizing", 95);
    Ok(result)
}

pub fn sanitize_zip_relative(path: &str) -> Result<String, String> {
    let normalized = Path::new(path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("/");
    if normalized.is_empty()
        || normalized
            .split('/')
            .any(|part| part.is_empty() || part == ".." || part == ".")
    {
        return Err(format!("Unsafe zip path: {}", path));
    }
    Ok(normalized)
}
