use super::collect::CollectedExport;
use super::{sanitize_zip_relative, DiagnosticsPaths, ExportCounts, ExportRequest, ExportResult};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const MAX_FILE_BYTES: usize = 10 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 50 * 1024 * 1024;

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Result<Self, String> {
        let path = std::env::temp_dir().join(format!("frpc-diagnostics-{}", Uuid::new_v4()));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&path).map_err(|e| e.to_string())?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[derive(Debug, Clone)]
struct ZipEntryPlan {
    zip_path: String,
    fs_path: PathBuf,
    keep_bytes: usize,
    keep_tail: bool,
}

impl ZipEntryPlan {
    fn original_bytes(&self) -> usize {
        fs::metadata(&self.fs_path)
            .map(|m| m.len() as usize)
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TruncationRecord {
    file: String,
    reason: String,
    original_bytes: usize,
    kept_bytes: usize,
}

pub fn create_zip(
    mut collected: CollectedExport,
    request: &ExportRequest,
    paths: &DiagnosticsPaths,
) -> Result<ExportResult, String> {
    let target_dir = resolve_target_dir(request, paths)?;
    fs::create_dir_all(&target_dir).map_err(|e| format!("Failed to create target dir: {}", e))?;
    let file_name = unique_file_name(&target_dir);
    let zip_path = target_dir.join(&file_name);

    let temp = TempDir::new()?;
    let staging = temp.path();

    write_staging_files(staging, &collected)?;
    let (final_scan_count, skipped) = final_scan(staging, &collected)?;
    collected.redacted_fields += final_scan_count;

    let mut plan = build_plan(staging)?;
    apply_size_limits(&mut plan);
    write_manifest(staging, &collected, request, &plan, &skipped)?;
    let manifest_entry = ZipEntryPlan {
        zip_path: "manifest.json".to_string(),
        fs_path: staging.join("manifest.json"),
        keep_bytes: fs::metadata(staging.join("manifest.json"))
            .map(|m| m.len() as usize)
            .unwrap_or(0),
        keep_tail: false,
    };
    plan.insert(0, manifest_entry);

    let (file_name, size_bytes) = match write_zip(&zip_path, &plan) {
        Ok(result) => result,
        Err(e) => {
            let _ = fs::remove_file(&zip_path);
            return Err(e);
        }
    };
    if size_bytes > MAX_TOTAL_BYTES as u64 {
        let _ = fs::remove_file(&zip_path);
        return Err("Report exceeds total size limit".to_string());
    }
    let counts = ExportCounts {
        instances: collected.instances.len(),
        log_files: plan
            .iter()
            .filter(|entry| entry.zip_path.starts_with("logs/"))
            .count(),
        redacted_fields: collected.redacted_fields,
    };
    Ok(ExportResult {
        file_path: zip_path.to_string_lossy().to_string(),
        file_name,
        size_bytes,
        counts,
    })
}

fn resolve_target_dir(
    request: &ExportRequest,
    paths: &DiagnosticsPaths,
) -> Result<PathBuf, String> {
    if let Some(dir) = request.target_dir.as_deref() {
        if !dir.trim().is_empty() {
            return Ok(PathBuf::from(dir));
        }
    }
    Ok(paths.downloads_dir.clone())
}

fn unique_file_name(target_dir: &Path) -> String {
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let base = format!("frpc-desktop-diagnostics-{}", stamp);
    let mut candidate = format!("{base}.zip");
    let mut index = 1;
    while target_dir.join(&candidate).exists() {
        candidate = format!("{base}-{index}.zip");
        index += 1;
    }
    candidate
}

fn write_staging_files(staging: &Path, collected: &CollectedExport) -> Result<(), String> {
    let runtime_value = serde_json::json!({
        "appVersion": collected.app_version,
        "generatedAt": collected.generated_at,
        "platform": collected.system.platform,
        "arch": collected.system.arch,
        "osVersion": collected.system.os_version,
        "kernelVersion": collected.system.kernel_version,
        "hostname": collected.system.hostname,
        "username": collected.system.username,
        "homeDir": collected.system.home_dir,
        "language": collected.language,
        "appLogLevel": collected.app_log_level,
        "instances": collected.instances.iter().map(|instance| {
            serde_json::json!({
                "id": instance.id,
                "name": instance.name,
                "provider": instance.provider,
                "running": instance.running,
                "frpcVersion": instance.frpc_version,
                "cloudflaredVersion": instance.cloudflared_version
            })
        }).collect::<Vec<_>>()
    });
    let (runtime_value, _) = collected.redactor.redact_value(&runtime_value);
    write_pretty(staging, "app/runtime.json", &runtime_value)?;

    for instance in &collected.instances {
        let relative = format!("instances/{}/config.toml", instance.id);
        let (config, _) = collected.redactor.redact_toml(&instance.config_toml)?;
        write_text(staging, &relative, &config)?;
    }

    let plugins_value = serde_json::to_value(&collected.plugins).map_err(|e| e.to_string())?;
    let (plugins_value, _) = collected.redactor.redact_value(&plugins_value);
    write_pretty(staging, "plugins.json", &plugins_value)?;

    for log in &collected.logs {
        let (text, _) = collected
            .redactor
            .redact_text(&String::from_utf8_lossy(&log.content));
        write_bytes(staging, &log.zip_path, text.as_bytes())?;
    }
    Ok(())
}

fn write_pretty(staging: &Path, relative: &str, value: &serde_json::Value) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    write_bytes(staging, relative, &bytes)
}

fn write_text(staging: &Path, relative: &str, text: &str) -> Result<(), String> {
    write_bytes(staging, relative, text.as_bytes())
}

fn write_bytes(staging: &Path, relative: &str, bytes: &[u8]) -> Result<(), String> {
    let safe = sanitize_zip_relative(relative)?;
    let path = staging.join(&safe);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn final_scan(staging: &Path, collected: &CollectedExport) -> Result<(usize, Vec<String>), String> {
    let mut count = 0;
    let mut skipped = Vec::new();
    let mut paths = Vec::new();
    paths.push(staging.join("app/runtime.json"));
    paths.push(staging.join("plugins.json"));
    for instance in &collected.instances {
        paths.push(staging.join(format!("instances/{}/config.toml", instance.id)));
    }
    for log in &collected.logs {
        paths.push(staging.join(sanitize_zip_relative(&log.zip_path)?));
    }
    for path in paths {
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&bytes);
        let is_json = path.extension().is_some_and(|ext| ext == "json");
        let is_toml = path.extension().is_some_and(|ext| ext == "toml");
        let scanned = if is_json {
            serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .and_then(|value| {
                    let (value, added) = collected.redactor.redact_value(&value);
                    serde_json::to_string_pretty(&value)
                        .ok()
                        .map(|text| (text, added))
                })
        } else if is_toml {
            collected.redactor.redact_toml(&text).ok()
        } else {
            let (text, added) = collected.redactor.redact_text(&text);
            Some((text, added))
        };
        let Some((redacted, added)) = scanned else {
            skipped.push(
                path.strip_prefix(staging)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
            fs::remove_file(&path).map_err(|e| e.to_string())?;
            continue;
        };
        count += added;
        if added > 0 {
            fs::write(path, redacted.as_bytes()).map_err(|e| e.to_string())?;
        }
    }
    Ok((count, skipped))
}

fn build_plan(staging: &Path) -> Result<Vec<ZipEntryPlan>, String> {
    let mut plan = Vec::new();
    if staging.join("app/runtime.json").exists() {
        push_file(&mut plan, staging, "app/runtime.json".to_string(), false)?;
    }
    let instances_dir = staging.join("instances");
    let mut instance_files = list_relative_files(&instances_dir)?;
    instance_files.sort_by(|a, b| a.0.cmp(&b.0));
    for (relative, path) in instance_files {
        plan.push(ZipEntryPlan {
            zip_path: format!("instances/{}", relative),
            fs_path: path,
            keep_bytes: 0,
            keep_tail: false,
        });
    }
    if staging.join("plugins.json").exists() {
        push_file(&mut plan, staging, "plugins.json".to_string(), false)?;
    }
    let logs_dir = staging.join("logs");
    let mut log_files = list_relative_files(&logs_dir)?;
    log_files.sort_by(|a, b| a.0.cmp(&b.0));
    for (relative, path) in log_files {
        plan.push(ZipEntryPlan {
            zip_path: format!("logs/{}", relative),
            fs_path: path,
            keep_bytes: 0,
            keep_tail: true,
        });
    }
    Ok(plan)
}

fn push_file(
    plan: &mut Vec<ZipEntryPlan>,
    staging: &Path,
    relative: String,
    keep_tail: bool,
) -> Result<(), String> {
    let path = staging.join(&relative);
    let keep_bytes = fs::metadata(&path).map(|m| m.len() as usize).unwrap_or(0);
    plan.push(ZipEntryPlan {
        zip_path: relative,
        fs_path: path,
        keep_bytes,
        keep_tail,
    });
    Ok(())
}

fn list_relative_files(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    walk_dir(root, root, &mut files)?;
    Ok(files)
}

fn walk_dir(root: &Path, dir: &Path, files: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            walk_dir(root, &path, files)?;
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            files.push((relative, path));
        }
    }
    Ok(())
}

fn apply_size_limits(plan: &mut [ZipEntryPlan]) {
    let mut remaining = MAX_TOTAL_BYTES - 1024 * 1024;
    for entry in plan {
        let original = entry.original_bytes();
        let mut keep = if !entry.keep_tail && (original > MAX_FILE_BYTES || original > remaining) {
            0
        } else {
            original.min(MAX_FILE_BYTES)
        };
        if keep > remaining {
            keep = remaining;
        }
        entry.keep_bytes = keep;
        remaining = remaining.saturating_sub(keep);
    }
}

fn write_manifest(
    staging: &Path,
    collected: &CollectedExport,
    request: &ExportRequest,
    plan: &[ZipEntryPlan],
    skipped: &[String],
) -> Result<(), String> {
    let mut truncated = Vec::new();
    for entry in plan {
        let original = entry.original_bytes();
        if entry.keep_bytes < original {
            truncated.push(TruncationRecord {
                file: entry.zip_path.clone(),
                reason: if original > MAX_FILE_BYTES {
                    "maxFileBytes".to_string()
                } else {
                    "maxTotalBytes".to_string()
                },
                original_bytes: original,
                kept_bytes: entry.keep_bytes,
            });
        }
    }

    let manifest = serde_json::json!({
        "schemaVersion": 1,
        "format": "frpc-desktop-diagnostics",
        "appVersion": collected.app_version,
        "generatedAt": collected.generated_at,
        "logRange": request.log_range,
        "strictPrivacy": request.strict_privacy,
        "skipped": skipped,
        "logRangeApplied": collected.logs.iter().all(|log| log.log_range_applied),
        "logRanges": collected.logs.iter().map(|log| serde_json::json!({"file": log.zip_path, "logRangeApplied": log.log_range_applied})).collect::<Vec<_>>(),
        "omitted": plan.iter().filter(|entry| !entry.keep_tail && entry.keep_bytes == 0 && entry.original_bytes() > 0).map(|entry| serde_json::json!({"file": entry.zip_path, "reason": "sizeLimit"})).collect::<Vec<_>>(),
        "privacy": {
            "username": collected.system.username,
            "homeDir": collected.system.home_dir,
            "hostname": collected.system.hostname
        },
        "counts": {
            "instances": collected.instances.len(),
            "logFiles": plan.iter().filter(|entry| entry.zip_path.starts_with("logs/")).count(),
            "redactedFields": collected.redacted_fields
        },
        "instances": collected.instances.iter().map(|instance| {
            serde_json::json!({
                "id": instance.id,
                "name": instance.name,
                "provider": instance.provider,
                "running": instance.running,
                "configFile": format!("instances/{}/config.toml", instance.id)
            })
        }).collect::<Vec<_>>(),
        "truncated": truncated
    });
    let (manifest, _) = collected.redactor.redact_value(&manifest);
    let bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    if bytes.len() > 1024 * 1024 {
        return Err("Manifest exceeds size limit".to_string());
    }
    fs::write(staging.join("manifest.json"), bytes).map_err(|e| e.to_string())
}

fn write_zip(zip_path: &Path, plan: &[ZipEntryPlan]) -> Result<(String, u64), String> {
    let file = fs::File::create(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    for entry in plan {
        if !entry.keep_tail && entry.keep_bytes == 0 && entry.original_bytes() > 0 {
            continue;
        }
        let bytes = fs::read(&entry.fs_path).map_err(|e| e.to_string())?;
        let keep = entry.keep_bytes.min(bytes.len());
        zip.start_file(&entry.zip_path, options)
            .map_err(|e| e.to_string())?;
        let slice = if entry.keep_tail && keep < bytes.len() {
            &bytes[bytes.len() - keep..]
        } else {
            &bytes[..keep]
        };
        zip.write_all(slice).map_err(|e| e.to_string())?;
    }
    let file = zip.finish().map_err(|e| e.to_string())?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    let name = zip_path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "diagnostics.zip".to_string());
    Ok((name, size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::collect::{InstanceConfig, LogFile, PluginInfo, SystemInfo};
    use crate::diagnostics::redact::RedactionContext;
    use crate::diagnostics::ExportRequest;

    fn request(target_dir: std::path::PathBuf) -> ExportRequest {
        ExportRequest {
            scope: "all".to_string(),
            instance_id: None,
            log_range: "24h".to_string(),
            strict_privacy: false,
            target_dir: Some(target_dir.to_string_lossy().to_string()),
        }
    }

    #[test]
    fn structured_files_are_omitted_and_logs_are_truncated() {
        let temp = TempDir::new().unwrap();
        let config = temp.path().join("large.toml");
        let log = temp.path().join("large.log");
        fs::File::create(&config)
            .unwrap()
            .set_len((MAX_FILE_BYTES + 1) as u64)
            .unwrap();
        fs::File::create(&log)
            .unwrap()
            .set_len((MAX_FILE_BYTES + 1) as u64)
            .unwrap();
        let mut plan = vec![
            ZipEntryPlan {
                zip_path: "instances/1/config.toml".into(),
                fs_path: config,
                keep_bytes: 0,
                keep_tail: false,
            },
            ZipEntryPlan {
                zip_path: "logs/main.log".into(),
                fs_path: log,
                keep_bytes: 0,
                keep_tail: true,
            },
        ];
        apply_size_limits(&mut plan);
        assert_eq!(plan[0].keep_bytes, 0);
        assert_eq!(plan[1].keep_bytes, MAX_FILE_BYTES);
        let mut many_logs = vec![plan[1].clone(); 6];
        apply_size_limits(&mut many_logs);
        assert!(
            many_logs
                .iter()
                .map(|entry| entry.keep_bytes)
                .sum::<usize>()
                < MAX_TOTAL_BYTES
        );
        assert!(many_logs
            .iter()
            .any(|entry| entry.keep_bytes < MAX_FILE_BYTES));
        let temp_path = temp.path().to_owned();
        drop(temp);
        assert!(!temp_path.exists());
    }

    #[test]
    fn temporary_directory_is_removed_after_failure() {
        let temp_path;
        {
            let temp = TempDir::new().unwrap();
            temp_path = temp.path().to_owned();
            assert!(write_bytes(temp.path(), "../unsafe", b"sample").is_err());
        }
        assert!(!temp_path.exists());
    }

    #[test]
    fn zip_contains_no_real_secrets_and_a_complete_manifest() {
        let root = std::env::temp_dir().join(format!("frpc_diag_e2e_{}", Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();

        let fixture_secret = "fixture-token-7f3a9c";
        let collected = CollectedExport {
            app_version: "2.1.1".to_string(),
            generated_at: "2026-12-14T03:00:00+08:00".to_string(),
            system: SystemInfo {
                platform: "linux".to_string(),
                arch: "x86_64".to_string(),
                os_version: "TestOS".to_string(),
                kernel_version: "6.1".to_string(),
                hostname: "<host>".to_string(),
                username: "<user>".to_string(),
                home_dir: "~".to_string(),
            },
            language: "zh-CN".to_string(),
            app_log_level: "info".to_string(),
            redactor: RedactionContext {
                username: "alice".to_string(),
                home_dir: "/home/alice".to_string(),
                hostname: "alice-laptop".to_string(),
                strict_privacy: false,
            },
            instances: vec![InstanceConfig {
                id: "1".to_string(),
                name: "Bearer dummy-json-credential".to_string(),
                provider: "frpc".to_string(),
                config_toml: format!(
                    "serverAddr = \"127.0.0.1\"\n[auth]\nmethod = \"token\"\ntoken = \"{}\"\n",
                    fixture_secret
                ),
                running: true,
                frpc_version: Some(1),
                cloudflared_version: None,
            }],
            logs: vec![LogFile {
                zip_path: "logs/app/main.log".to_string(),
                content: format!(
                    "Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJhIn0.sig\nlogin https://user:password@example.com\ntoken={}\nsecret_key=dummy-key-value\n-----BEGIN PRIVATE KEY-----\ndummy-pem-value\n-----END PRIVATE KEY-----\n/home/alice/path alice-laptop",
                    fixture_secret
                )
                .into_bytes(),
                original_bytes: 120,
                log_range_applied: true,
            }],
            plugins: vec![PluginInfo {
                name: "web".to_string(),
                plugin_type: "https2http".to_string(),
                version: None,
                enabled: true,
            }],
            redacted_fields: 0,
        };
        let paths = DiagnosticsPaths {
            config_dir: root.join("config"),
            log_dir: root.join("log"),
            app_log_path: root.join("log/main.log"),
            downloads_dir: root.join("downloads"),
        };

        let mut oversized = collected.clone();
        let result = create_zip(collected, &request(root.clone()), &paths).unwrap();
        assert_eq!(result.counts.instances, 1);
        assert_eq!(result.counts.log_files, 1);
        assert!(result.size_bytes > 0);
        assert!(result.file_path.ends_with(".zip"));

        let file = fs::File::open(&result.file_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut all_text = String::new();
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).unwrap();
            let name = entry.name().to_string();
            assert!(entry.size() <= MAX_FILE_BYTES as u64);
            let mut text = String::new();
            std::io::Read::read_to_string(&mut entry, &mut text).unwrap();
            if name.ends_with(".json") {
                serde_json::from_str::<serde_json::Value>(&text).unwrap();
            }
            if name.ends_with(".toml") {
                let value: toml::Value = toml::from_str(&text).unwrap();
                assert_eq!(
                    value["auth"]["token"].as_str(),
                    Some(super::super::redact::REDACTED)
                );
            }
            all_text.push_str(&text);
            all_text.push('\n');
        }
        assert!(!all_text.contains(fixture_secret));
        for value in [
            "dummy-json-credential",
            "dummy-key-value",
            "dummy-pem-value",
            "/home/alice",
            "alice-laptop",
        ] {
            assert!(!all_text.contains(value));
        }
        assert!(!all_text.contains("eyJ"));
        assert!(!all_text.contains("password@example.com"));

        let manifest = archive.by_name("manifest.json").unwrap();
        let manifest: serde_json::Value = serde_json::from_reader(manifest).unwrap();
        assert_eq!(manifest["schemaVersion"], 1);
        assert_eq!(manifest["counts"]["instances"], 1);
        assert_eq!(manifest["counts"]["logFiles"], 1);
        assert!(manifest["counts"]["redactedFields"].as_i64().unwrap() > 0);
        assert!(manifest["truncated"].is_array());
        assert!(result.size_bytes <= MAX_TOTAL_BYTES as u64);

        oversized.instances[0].config_toml =
            format!("data = \"{}\"\n", "x".repeat(MAX_FILE_BYTES + 1));
        oversized.logs[0].content = vec![b'x'; MAX_FILE_BYTES + 1];
        let large_result = create_zip(oversized, &request(root.clone()), &paths).unwrap();
        let mut large_archive =
            zip::ZipArchive::new(fs::File::open(&large_result.file_path).unwrap()).unwrap();
        assert!(large_archive.by_name("instances/1/config.toml").is_err());
        assert_eq!(
            large_archive.by_name("logs/app/main.log").unwrap().size(),
            MAX_FILE_BYTES as u64
        );
        let large_manifest: serde_json::Value =
            serde_json::from_reader(large_archive.by_name("manifest.json").unwrap()).unwrap();
        assert!(large_manifest["omitted"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["file"] == "instances/1/config.toml"));
        assert!(large_result.size_bytes <= MAX_TOTAL_BYTES as u64);

        fs::remove_dir_all(&root).unwrap();
    }
}
