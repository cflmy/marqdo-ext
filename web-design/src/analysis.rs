//! Static input snapshot: run the public CLI `check --emit` and validate Analysis 3.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::Value;

use crate::diagnostic::{span_from, Diagnostic, Diagnostics, LoadError};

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
    if analysis["schema_version"].as_u64() != Some(3) {
        return Err(engine(
            "web.engine.protocol",
            "Analysis schema_version must be 3".to_string(),
        ));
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
