//! Static input snapshot: run the public CLI `check --emit` and validate Analysis 3.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::Value;

use crate::diagnostic::{span_from, Diagnostic, Diagnostics, LoadError};
use crate::extensions::{
    reject_duplicate_keys, validate_extensions as validate_extension_map, Extensions,
};

static UNIQUE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct Module {
    /// Canonical physical path.
    pub path: PathBuf,
    /// Root-relative path used in diagnostics and source identities.
    pub relative: String,
    pub source: String,
    pub source_digest: String,
    pub module_id: String,
    pub units: Vec<Value>,
    pub anchors: Vec<Value>,
    pub document: Value,
    pub references: Vec<Value>,
}

impl Module {
    pub fn text(&self, span: &Value) -> Option<&str> {
        let (start, end) = span_from(span)?;
        let bytes = self.source.as_bytes();
        if start > end || end > bytes.len() {
            return None;
        }
        std::str::from_utf8(&bytes[start..end]).ok()
    }

    pub fn text_span(&self, start: usize, end: usize) -> Option<&str> {
        let bytes = self.source.as_bytes();
        if start > end || end > bytes.len() {
            return None;
        }
        std::str::from_utf8(&bytes[start..end]).ok()
    }
}

fn temp_dir() -> Result<PathBuf, LoadError> {
    let unique = UNIQUE.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("marqdo-web-design-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&path).map_err(|error| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.tempdir",
            format!("cannot create temporary directory: {error}"),
        )])
    })?;
    Ok(path)
}

/// Run `check --emit`, retrying transient spawn failures.
///
/// A busy CI host can fail `fork/exec` with `EAGAIN`/`EINTR` even though the
/// CLI exists; retrying a bounded number of times keeps that host resource
/// pressure from surfacing as a bogus `web.engine.cli_missing` diagnostic.
fn run_check(cli: &Path, document: &Path, emit: &Path, cwd: &Path) -> std::io::Result<Output> {
    let mut attempt = 0u32;
    loop {
        match Command::new(cli)
            .arg("check")
            .arg(document)
            .arg("--emit")
            .arg(emit)
            .current_dir(cwd)
            .output()
        {
            Ok(output) => return Ok(output),
            Err(error)
                if attempt < 5
                    && (matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
                    ) || matches!(error.raw_os_error(), Some(4) | Some(11))) =>
            {
                attempt += 1;
                std::thread::sleep(Duration::from_millis(25 * u64::from(attempt)));
            }
            Err(error) => return Err(error),
        }
    }
}

/// Analyse one document through the public CLI, returning the single module.
pub fn analyze(cli: &Path, document: &Path, root: &Path) -> Result<Module, LoadError> {
    let canonical = document.canonicalize().map_err(|error| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.entry",
            format!("cannot canonicalize {}: {error}", document.display()),
        )])
    })?;
    let work = temp_dir()?;
    let emit = work.join("analysis.json");
    let output =
        run_check(cli, &canonical, &emit, canonical.parent().unwrap_or(root)).map_err(|error| {
            LoadError::Engine(vec![Diagnostic::error(
                "web.engine.cli_missing",
                format!("cannot execute {}: {error}", cli.display()),
            )])
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(LoadError::Engine(vec![Diagnostic::error(
            "web.engine.cli_failed",
            format!(
                "`check --emit` failed with exit {:?}: {stderr}",
                output.status.code()
            ),
        )
        .at(
            relative_path(&canonical, root).unwrap_or_else(|| canonical.display().to_string()),
            None,
        )]));
    }
    let raw = std::fs::read(&emit).map_err(|error| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.analysis",
            format!("cannot read emitted Analysis: {error}"),
        )])
    })?;
    reject_duplicate_keys(&raw).map_err(|detail| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.protocol",
            format!("Analysis JSON is rejected: {detail}"),
        )])
    })?;
    let analysis: Value = serde_json::from_slice(&raw).map_err(|error| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.analysis",
            format!("emitted Analysis is not valid JSON: {error}"),
        )])
    })?;
    validate_analysis(&analysis, &canonical, root)?;
    let module = analysis["modules"][0].clone();
    let source = module["source"].as_str().unwrap_or_default().to_string();
    let source_digest = module["source_digest"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let module_id = module["id"].as_str().unwrap_or_default().to_string();
    let units = module["units"].as_array().cloned().unwrap_or_default();
    let anchors = module["anchors"].as_array().cloned().unwrap_or_default();
    let document = module["document"].clone();
    let references = module["references"].as_array().cloned().unwrap_or_default();
    let relative =
        relative_path(&canonical, root).unwrap_or_else(|| canonical.display().to_string());
    let _ = std::fs::remove_dir_all(&work);
    Ok(Module {
        path: canonical,
        relative,
        source,
        source_digest,
        module_id,
        units,
        anchors,
        document,
        references,
    })
}

fn relative_path(path: &Path, root: &Path) -> Option<String> {
    path.strip_prefix(root)
        .ok()
        .map(|value| value.to_string_lossy().replace('\\', "/"))
}

fn validate_analysis(analysis: &Value, document: &Path, root: &Path) -> Result<(), LoadError> {
    let engine = |code, message: String| {
        LoadError::Engine(vec![Diagnostic::error(code, message).at(
            relative_path(document, root).unwrap_or_else(|| document.display().to_string()),
            None,
        )])
    };
    if analysis["schema"].as_str() != Some("marqdo.analysis") {
        return Err(engine(
            "web.engine.protocol",
            "CLI output is not marqdo.analysis".to_string(),
        ));
    }
    if analysis.get("schema_version").is_some() {
        return Err(engine(
            "web.engine.protocol",
            "Analysis carries the retired schema_version member; the current marqdo.analysis contract has no protocol version. Regenerate it with the current CLI and reinstall the web Tool.".to_string(),
        ));
    }
    if let Some(map) = analysis.get("extensions").and_then(Value::as_object) {
        let decoded: Extensions =
            serde_json::from_value(Value::Object(map.clone())).map_err(|error| {
                engine(
                    "web.engine.protocol",
                    format!("Analysis extensions are invalid: {error}"),
                )
            })?;
        validate_extension_map("analysis", &decoded).map_err(|detail| {
            engine(
                "web.engine.protocol",
                format!("Analysis extensions are rejected: {detail}"),
            )
        })?;
    }
    if let Some(diagnostics) = analysis.get("diagnostics").and_then(Value::as_array) {
        for diagnostic in diagnostics {
            if let Some(map) = diagnostic.get("extensions").and_then(Value::as_object) {
                let decoded: Extensions = serde_json::from_value(Value::Object(map.clone()))
                    .map_err(|error| {
                        engine(
                            "web.engine.protocol",
                            format!("Diagnostic extensions are invalid: {error}"),
                        )
                    })?;
                validate_extension_map("diagnostics[].extensions", &decoded).map_err(|detail| {
                    engine(
                        "web.engine.protocol",
                        format!("Diagnostic extensions are rejected: {detail}"),
                    )
                })?;
            }
        }
    }
    let modules = analysis["modules"]
        .as_array()
        .ok_or_else(|| engine("web.engine.protocol", "Analysis has no modules".to_string()))?;
    if modules.len() != 1 {
        return Err(engine(
            "web.engine.protocol",
            format!("expected one analyzed module, found {}", modules.len()),
        ));
    }
    let module = &modules[0];
    let digest = module["source_digest"].as_str().unwrap_or_default();
    if digest.len() != 64 || !digest.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(engine(
            "web.engine.protocol",
            "Analysis module has no valid source_digest".to_string(),
        ));
    }
    let source = module["source"].as_str().unwrap_or_default();
    if source.is_empty() {
        return Err(engine(
            "web.engine.protocol",
            "Analysis module inlines no source; stale/tampered input".to_string(),
        ));
    }
    Ok(())
}

pub fn engine_diagnostics(error: LoadError) -> Diagnostics {
    error.into_diagnostics()
}

#[cfg(test)]
mod protocol_tests {
    use super::*;
    use serde_json::json;

    fn document() -> PathBuf {
        PathBuf::from("index.mq.md")
    }

    fn root() -> PathBuf {
        PathBuf::from(".")
    }

    #[test]
    fn retired_version_member_is_rejected() {
        let value = json!({"schema": "marqdo.analysis", "schema_version": 3});
        let error = validate_analysis(&value, &document(), &root()).unwrap_err();
        let message = format!("{error:?}");
        assert!(message.contains("schema_version"), "{message}");
        assert!(message.contains("Regenerate"), "{message}");
    }

    #[test]
    fn unknown_critical_extension_is_rejected() {
        let value = json!({
            "schema": "marqdo.analysis",
            "extensions": {"com.example.metrics": {"critical": true, "data": {}}}
        });
        let error = validate_analysis(&value, &document(), &root()).unwrap_err();
        assert!(
            format!("{error:?}").contains("com.example.metrics"),
            "{error:?}"
        );
    }

    #[test]
    fn non_critical_extension_proceeds_to_core_validation() {
        let value = json!({
            "schema": "marqdo.analysis",
            "extensions": {"com.example.metrics": {"critical": false, "data": {"n": 1}}}
        });
        let error = validate_analysis(&value, &document(), &root()).unwrap_err();
        assert!(
            !format!("{error:?}").contains("com.example.metrics"),
            "{error:?}"
        );
    }
}
