//! Marqdo Web Design — the single interpreter of the Web author contract over
//! public CLI 无版本 `marqdo.analysis` (WEB-01/WEB-03).
//!
//! The library never parses Markdown itself: it runs the verified CLI's public
//! `check --emit`, consumes 无版本 `marqdo.analysis` units/anchors/AST/spans/references, and
//! binds design links by exact candidate path + anchor. Diagnostics carry stable
//! codes with source path/span. Engine failures (missing CLI, protocol drift,
//! stale/tampered Analysis) are distinct from author-contract errors so hosts can
//! map exit codes 2 and 1.

pub mod analysis;
pub mod diagnostic;
pub mod document;
pub mod extensions;
pub mod semantic;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use analysis::Module;
use diagnostic::{Diagnostic, LoadError, Span};
use document::{Cell, Link, Unit};

pub use diagnostic::{LoadError as Error, Severity};
pub use document::{ContentBlock, ContentCell, ContentLink, ContentTable};
pub use semantic::{
    audit_recoverability, audit_report_json, audit_report_text, derive_default_queries,
    export_experiment_bundle, extract_semantics, parse_ablation, parse_extractor, parse_query,
    project_semantics, semantic_flat_json, semantic_html_fragment, semantic_json, semantic_json_ld,
    semantic_markdown, verify_artifact_consistency, AblationConfig, AblationFlag, Applicability,
    ArtifactDriftReport, AuditMetrics, CostMetrics, CounterfactualCase, ExperimentBundle,
    ExperimentGroundTruth, ExperimentOptions, ExperimentVariant, ExtractorKind, ExtractorSummary,
    LossKind, ProvenanceRef, RecoverabilityReport, SemanticComponent, SemanticEntity,
    SemanticField, SemanticGraph, SemanticLossFinding, SemanticProjection, SemanticQuery,
    SemanticRecord, SemanticScenarioState, SemanticScope, UnverifiableKind, UnverifiableRegion,
};

/// Explicit inputs; there is no implicit CLI or project discovery.
#[derive(Debug, Clone)]
pub struct LoadConfig {
    /// Verified `marqdo` executable.
    pub cli: PathBuf,
    pub entry: PathBuf,
    /// Exact Knowledge H2 anchor (no `#`).
    pub unit: String,
    /// Explicit design root; every component target must stay inside it.
    pub root: PathBuf,
    pub max_depth: usize,
    pub max_modules: usize,
    pub max_definitions: usize,
    pub max_instances: usize,
    pub max_scenes: usize,
    pub max_transitions: usize,
    pub max_file_bytes: usize,
    pub max_source_bytes: usize,
}

impl LoadConfig {
    pub fn new(
        cli: impl Into<PathBuf>,
        entry: impl Into<PathBuf>,
        unit: impl Into<String>,
        root: impl Into<PathBuf>,
    ) -> Self {
        Self {
            cli: cli.into(),
            entry: entry.into(),
            unit: unit.into(),
            root: root.into(),
            max_depth: 12,
            max_modules: 100,
            max_definitions: 200,
            max_instances: 1000,
            max_scenes: 32,
            max_transitions: 128,
            max_file_bytes: 1024 * 1024,
            max_source_bytes: 16 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRef {
    /// Root-relative path.
    pub path: String,
    pub module_id: String,
    pub unit_id: String,
    pub unit_path: Vec<String>,
    pub anchor: String,
    pub source_digest: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Width {
    Auto,
    Fr(u8),
    Px(u16),
}

impl std::fmt::Display for Width {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Auto => write!(formatter, "auto"),
            Self::Fr(value) => write!(formatter, "{value}fr"),
            Self::Px(value) => write!(formatter, "{value}px"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildSlot {
    pub slot: String,
    pub row: u32,
    pub width: Width,
    pub target: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputDecl {
    pub name: String,
    pub entry_type: String,
    pub description: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDecl {
    pub name: String,
    pub data: String,
    pub description: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub state: String,
    /// Content unit (Knowledge H2/H3), never a design-component declaration.
    pub content: SourceRef,
    /// Safe structural projection of the content unit.
    pub content_blocks: Vec<ContentBlock>,
    pub initial: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interaction {
    pub current: String,
    pub event: String,
    pub next: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// Component definition key (`root-relative path#anchor`).
    pub target: String,
    pub reason: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acceptance {
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentDef {
    pub key: String,
    pub source: SourceRef,
    pub slots: Vec<ChildSlot>,
    /// Safe structural projection of the direct `内容` section, if present.
    pub content: Vec<ContentBlock>,
    pub inputs: Vec<InputDecl>,
    pub events: Vec<EventDecl>,
    pub scenarios: Vec<Scenario>,
    pub interactions: Vec<Interaction>,
    pub dependencies: Vec<Dependency>,
    pub acceptance: Option<Acceptance>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// `root` then one segment per slot path; reused definitions keep separate instances.
    pub id: String,
    pub definition: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceIdentity {
    pub path: String,
    pub module_id: String,
    pub source_digest: String,
    pub source_bytes: usize,
    pub source_lines: usize,
}

#[derive(Debug, Clone)]
pub struct Design {
    pub root: String,
    /// Canonical explicit design root; source links are derived from it.
    pub root_dir: PathBuf,
    pub definitions: BTreeMap<String, ComponentDef>,
    pub instances: Vec<Instance>,
    pub sources: Vec<SourceIdentity>,
}

fn design_error(code: &'static str, message: impl Into<String>) -> LoadError {
    LoadError::Design(vec![Diagnostic::error(code, message)])
}

fn engine_error(code: &'static str, message: impl Into<String>) -> LoadError {
    LoadError::Engine(vec![Diagnostic::error(code, message)])
}

fn source_ref(module: &Module, unit: &Unit, anchor: &str) -> SourceRef {
    SourceRef {
        path: module.relative.clone(),
        module_id: module.module_id.clone(),
        unit_id: unit.id.clone(),
        unit_path: unit.path.clone(),
        anchor: anchor.to_string(),
        source_digest: module.source_digest.clone(),
        span: Span {
            start: unit.span.0,
            end: unit.span.1,
        },
    }
}

fn definition_key(module: &Module, anchor: &str) -> String {
    format!("{}#{}", module.relative, anchor)
}

fn parse_row(value: &str) -> Result<u32, &'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
        return Err("row must be a positive integer");
    }
    let parsed: u32 = trimmed.parse().map_err(|_| "row is out of range")?;
    if parsed == 0 {
        return Err("row numbering starts at 1");
    }
    Ok(parsed)
}

fn parse_slot(value: &str) -> Result<String, &'static str> {
    let slot = value.trim();
    let mut chars = slot.chars();
    let Some(first) = chars.next() else {
        return Err("slot is empty");
    };
    if !first.is_ascii_lowercase() {
        return Err("slot must start with [a-z]");
    }
    if !chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | '-')) {
        return Err("slot may only contain [a-z0-9_-]");
    }
    Ok(slot.to_string())
}

fn parse_width(value: &str) -> Result<Width, &'static str> {
    let width = value.trim();
    if width == "auto" {
        return Ok(Width::Auto);
    }
    if let Some(fr) = width.strip_suffix("fr") {
        let parsed: u8 = fr.parse().map_err(|_| "fr width must be an integer")?;
        if !(1..=12).contains(&parsed) {
            return Err("fr width must be 1..=12");
        }
        return Ok(Width::Fr(parsed));
    }
    if let Some(px) = width.strip_suffix("px") {
        let parsed: u16 = px.parse().map_err(|_| "px width must be an integer")?;
        if !(120..=1200).contains(&parsed) {
            return Err("px width must be 120..=1200");
        }
        return Ok(Width::Px(parsed));
    }
    Err("width must be auto, 1fr..12fr or 120px..1200px")
}

fn single_link<'a>(
    cell: &'a Cell,
    path: &str,
    span: (usize, usize),
) -> Result<&'a Link, LoadError> {
    match cell.links.len() {
        0 => Err(LoadError::Design(vec![Diagnostic::error(
            "web.link.none",
            "component cell must contain exactly one Markdown Link",
        )
        .at(path.to_string(), Some(span))])),
        1 => Ok(&cell.links[0]),
        count => Err(LoadError::Design(vec![Diagnostic::error(
            "web.link.multiple",
            format!("component cell must contain exactly one Link, found {count}"),
        )
        .at(path.to_string(), Some(span))])),
    }
}

fn find_reference<'a>(module: &'a Module, link: &Link) -> Result<&'a Value, LoadError> {
    module
        .references
        .iter()
        .find(|reference| {
            reference["url"].as_str() == Some(link.url.as_str())
                && diagnostic::span_from(&reference["span"]) == Some(link.span)
        })
        .ok_or_else(|| {
            LoadError::Design(vec![Diagnostic::error(
                "web.link.reference",
                format!("no Analysis reference for design link {:?}", link.url),
            )
            .at(module.relative.clone(), Some(link.span))])
        })
}

fn plain_text(
    cells: &[Cell],
    module: &Module,
    code: &'static str,
) -> Result<Vec<String>, LoadError> {
    let mut values = Vec::new();
    for cell in cells {
        if !cell.links.is_empty() {
            return Err(LoadError::Design(vec![Diagnostic::error(
                code,
                "this contract table accepts plain text only, not links",
            )
            .at(module.relative.clone(), Some(cell.span))]));
        }
        values.push(cell.text.trim().to_string());
    }
    Ok(values)
}

fn normalized_key(module: &Module, anchor: &str) -> String {
    format!("{}#{}", module.relative, anchor)
}

fn parse_initial(value: &str) -> Result<bool, &'static str> {
    match value.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err("初始 must be exactly `true` or `false`"),
    }
}

fn design_candidate(
    reference: &serde_json::Value,
    link: &Link,
    module: &Module,
) -> Result<String, LoadError> {
    if let Some(candidate) = reference["candidate_path"].as_str() {
        if !candidate.is_empty() {
            return Ok(candidate.to_string());
        }
    }
    // A link inside the explicit design --root can lie outside the CLI's nearest
    // project root (for example a component referencing `../shared/x.mq.md`).
    // Analysis then reports `outside_scope` without candidate_path; the public
    // reference URL plus the explicit design root still determine the physical
    // target, so derive it and require the root check afterwards.
    if reference["state"].as_str() == Some("outside_scope") {
        let raw = link.url.split('#').next().unwrap_or("");
        if !raw.is_empty() && !raw.starts_with('/') && !raw.contains("://") && !raw.contains('\\') {
            return Ok(raw.to_string());
        }
    }
    Err(LoadError::Design(vec![Diagnostic::error(
        "web.link.candidate",
        "design link must expose a project-relative candidate path",
    )
    .at(module.relative.clone(), Some(link.span))]))
}

fn json_span(span: (usize, usize)) -> Span {
    Span {
        start: span.0,
        end: span.1,
    }
}

struct Loader {
    config: LoadConfig,
    root: PathBuf,
    modules: BTreeMap<PathBuf, Module>,
    definitions: BTreeMap<String, ComponentDef>,
    stack: Vec<String>,
    source_bytes: usize,
}

impl Loader {
    fn analyze(&mut self, document: &Path) -> Result<Module, LoadError> {
        let canonical = document.canonicalize().map_err(|error| {
            engine_error(
                "web.engine.entry",
                format!("cannot canonicalize {}: {error}", document.display()),
            )
        })?;
        if let Some(module) = self.modules.get(&canonical) {
            return Ok(module.clone());
        }
        if self.modules.len() >= self.config.max_modules {
            return Err(design_error(
                "web.limit.modules",
                format!("analysis module limit {} reached", self.config.max_modules),
            ));
        }
        let module = analysis::analyze(&self.config.cli, &canonical, &self.root)?;
        if module.source.len() > self.config.max_file_bytes {
            return Err(design_error(
                "web.limit.source",
                format!(
                    "source file {} exceeds the {} byte limit",
                    module.relative, self.config.max_file_bytes
                ),
            ));
        }
        self.source_bytes += module.source.len();
        if self.source_bytes > self.config.max_source_bytes {
            return Err(design_error(
                "web.limit.bytes",
                format!("source byte limit {} reached", self.config.max_source_bytes),
            ));
        }
        self.modules.insert(canonical, module.clone());
        Ok(module)
    }

    fn resolve_target(
        &mut self,
        module: &Module,
        link: &Link,
    ) -> Result<(Module, Unit, String), LoadError> {
        let reference = find_reference(module, link)?;
        let fragment = reference["fragment"].as_str().unwrap_or("").to_string();
        if fragment.is_empty() {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.link.candidate",
                "design link must expose an exact anchor fragment",
            )
            .at(module.relative.clone(), Some(link.span))]));
        }
        let candidate = design_candidate(reference, link, module)?;
        if Path::new(&candidate).is_absolute() || link.url.contains("://") {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.link.absolute",
                "design link must be a project-relative .mq.md path",
            )
            .at(module.relative.clone(), Some(link.span))]));
        }
        if !candidate.ends_with(".mq.md") {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.link.target_kind",
                format!("design target must be a .mq.md document, got {candidate:?}"),
            )
            .at(module.relative.clone(), Some(link.span))]));
        }
        let source_dir = module.path.parent().unwrap_or(&self.root);
        let target = source_dir.join(&candidate);
        let canonical = target.canonicalize().map_err(|error| {
            LoadError::Design(vec![Diagnostic::error(
                "web.link.target_missing",
                format!("cannot resolve design target {candidate:?}: {error}"),
            )
            .at(module.relative.clone(), Some(link.span))])
        })?;
        if !canonical.starts_with(&self.root) {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.link.outside_root",
                format!("design target {candidate:?} escapes the explicit root"),
            )
            .at(module.relative.clone(), Some(link.span))]));
        }
        let target_module = self.analyze(&canonical)?;
        let unit = document::knowledge_h2(&target_module, &fragment).map_err(|diagnostic| {
            let span = diagnostic.span.clone().map(|span| (span.start, span.end));
            LoadError::Design(vec![diagnostic.at(target_module.relative.clone(), span)])
        })?;
        Ok((target_module, unit, fragment))
    }

    fn resolve_content_unit(
        &mut self,
        module: &Module,
        link: &Link,
    ) -> Result<(Module, Unit), LoadError> {
        let reference = find_reference(module, link)?;
        let fragment = reference["fragment"].as_str().unwrap_or("").to_string();
        if fragment.is_empty() {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.scene.content",
                "场景 content link must name an exact anchor",
            )
            .at(module.relative.clone(), Some(link.span))]));
        }
        let candidate = match design_candidate(reference, link, module) {
            Ok(candidate) => candidate,
            Err(_) if reference["fragment"].as_str().is_some() => String::new(),
            Err(error) => return Err(error),
        };
        let target_module = if candidate.is_empty() {
            module.clone()
        } else {
            if Path::new(&candidate).is_absolute() || link.url.contains("://") {
                return Err(LoadError::Design(vec![Diagnostic::error(
                    "web.scene.content",
                    "场景 content target must be project-relative",
                )
                .at(module.relative.clone(), Some(link.span))]));
            }
            let target = module.path.parent().unwrap_or(&self.root).join(&candidate);
            let canonical = target.canonicalize().map_err(|error| {
                LoadError::Design(vec![Diagnostic::error(
                    "web.scene.content",
                    format!("cannot resolve 场景 content target {candidate:?}: {error}"),
                )
                .at(module.relative.clone(), Some(link.span))])
            })?;
            if !canonical.starts_with(&self.root) {
                return Err(LoadError::Design(vec![Diagnostic::error(
                    "web.scene.content",
                    "场景 content target escapes the explicit root",
                )
                .at(module.relative.clone(), Some(link.span))]));
            }
            self.analyze(&canonical)?
        };
        let scene_unit =
            document::any_unit_by_anchor(&target_module, &fragment).map_err(|diagnostic| {
                let span = diagnostic.span.clone().map(|span| (span.start, span.end));
                LoadError::Design(vec![diagnostic.at(target_module.relative.clone(), span)])
            })?;
        if scene_unit.mode != "knowledge" || matches!(scene_unit.kind.as_str(), "exec" | "function")
        {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.scene.content",
                format!(
                    "场景 content must be a Knowledge unit (kind={} mode={})",
                    scene_unit.kind, scene_unit.mode
                ),
            )
            .with_anchor(fragment)
            .at(module.relative.clone(), Some(link.span))]));
        }
        Ok((target_module, scene_unit))
    }

    fn resolve_dependency_component(
        &mut self,
        module: &Module,
        link: &Link,
    ) -> Result<(Module, Unit), LoadError> {
        let reference = find_reference(module, link)?;
        let candidate = reference["candidate_path"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let fragment = reference["fragment"].as_str().unwrap_or("").to_string();
        if candidate.is_empty() || fragment.is_empty() {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.dependency.target",
                "依赖 component cell must link to a design component anchor",
            )
            .at(module.relative.clone(), Some(link.span))]));
        }
        if Path::new(&candidate).is_absolute() || link.url.contains("://") {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.dependency.target",
                "依赖 target must be project-relative",
            )
            .at(module.relative.clone(), Some(link.span))]));
        }
        let target = module.path.parent().unwrap_or(&self.root).join(&candidate);
        let canonical = target.canonicalize().map_err(|error| {
            LoadError::Design(vec![Diagnostic::error(
                "web.dependency.target",
                format!("cannot resolve 依赖 target {candidate:?}: {error}"),
            )
            .at(module.relative.clone(), Some(link.span))])
        })?;
        if !canonical.starts_with(&self.root) {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.dependency.target",
                "依赖 target escapes the explicit root",
            )
            .at(module.relative.clone(), Some(link.span))]));
        }
        let target_module = self.analyze(&canonical)?;
        let target_unit =
            document::knowledge_h2(&target_module, &fragment).map_err(|diagnostic| {
                let span = diagnostic.span.clone().map(|span| (span.start, span.end));
                LoadError::Design(vec![diagnostic.at(target_module.relative.clone(), span)])
            })?;
        Ok((target_module, target_unit))
    }

    fn load_definition(
        &mut self,
        module: &Module,
        unit: &Unit,
        anchor: &str,
        depth: usize,
    ) -> Result<String, LoadError> {
        let key = definition_key(module, anchor);
        if self.definitions.contains_key(&key) {
            return Ok(key);
        }
        if depth > self.config.max_depth {
            return Err(design_error(
                "web.limit.depth",
                format!("design recursion depth {} exceeded", self.config.max_depth),
            ));
        }
        if self.stack.iter().any(|item| item == &key) {
            return Err(design_error(
                "web.link.cycle",
                format!("visual containment cycle at {key}"),
            ));
        }
        self.stack.push(key.clone());
        let table = document::components_table(module, unit)?;
        let mut slots: Vec<ChildSlot> = Vec::new();
        if let Some((section, table)) = table {
            let mut previous_row = 0u32;
            let mut seen_slots = BTreeSet::new();
            for cells in &table.rows {
                let row_text = cells[0].text.trim();
                let slot_text = cells[1].text.trim();
                let width_text = cells[3].text.trim();
                let row = parse_row(row_text).map_err(|message| {
                    LoadError::Design(vec![Diagnostic::error("web.layout.row", message)
                        .at(module.relative.clone(), Some(cells[0].span))])
                })?;
                if previous_row == 0 {
                    if row != 1 {
                        return Err(LoadError::Design(vec![Diagnostic::error(
                            "web.layout.row_order",
                            "first component row must be 1",
                        )
                        .at(module.relative.clone(), Some(cells[0].span))]));
                    }
                } else if row != previous_row && row != previous_row + 1 {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.layout.row_order",
                        format!("rows must be continuous; {previous_row} followed by {row}"),
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                previous_row = row;
                let slot = parse_slot(slot_text).map_err(|message| {
                    LoadError::Design(vec![Diagnostic::error("web.layout.slot", message)
                        .at(module.relative.clone(), Some(cells[1].span))])
                })?;
                if !seen_slots.insert(slot.clone()) {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.layout.slot_duplicate",
                        format!("slot {slot:?} is declared twice in one component"),
                    )
                    .at(module.relative.clone(), Some(cells[1].span))]));
                }
                let width = parse_width(width_text).map_err(|message| {
                    LoadError::Design(vec![Diagnostic::error("web.layout.width", message)
                        .at(module.relative.clone(), Some(cells[3].span))])
                })?;
                let link = single_link(&cells[2], &module.relative, cells[2].span)?;
                if cells[2].text.trim() != link.text.trim() {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.link.cell_text",
                        "component cell must contain only the design Link",
                    )
                    .at(module.relative.clone(), Some(cells[2].span))]));
                }
                let (target_module, target_unit, target_anchor) =
                    self.resolve_target(module, link)?;
                let target_key =
                    self.load_definition(&target_module, &target_unit, &target_anchor, depth + 1)?;
                let row_slots = slots.iter().filter(|existing| existing.row == row).count() + 1;
                if row_slots > 12 {
                    return Err(design_error(
                        "web.layout.slots_per_row",
                        format!("row {row} exceeds the 12 slots per row limit"),
                    ));
                }
                slots.push(ChildSlot {
                    slot,
                    row,
                    width,
                    target: target_key,
                    span: Span {
                        start: cells[2].span.0,
                        end: cells[2].span.1,
                    },
                });
            }
            let _ = section;
        }
        let mut inputs = Vec::new();
        if let Some((_, table)) =
            document::section_table(module, unit, "输入", &["名称", "类型", "说明"])?
        {
            let mut seen = BTreeSet::new();
            for cells in &table.rows {
                let values = plain_text(cells, module, "web.input.text")?;
                if values[0].is_empty() {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.input.name",
                        "输入 name must not be empty",
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                if !seen.insert(values[0].clone()) {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.input.name",
                        format!("输入 name {:?} is declared twice", values[0]),
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                inputs.push(InputDecl {
                    name: values[0].clone(),
                    entry_type: values[1].clone(),
                    description: values[2].clone(),
                    span: json_span(cells[0].span),
                });
            }
        }
        let mut events = Vec::new();
        if let Some((_, table)) =
            document::section_table(module, unit, "事件", &["名称", "数据", "说明"])?
        {
            let mut seen = BTreeSet::new();
            for cells in &table.rows {
                let values = plain_text(cells, module, "web.event.text")?;
                if values[0].is_empty() {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.event.name",
                        "事件 name must not be empty",
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                if !seen.insert(values[0].clone()) {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.event.name",
                        format!("事件 name {:?} is declared twice", values[0]),
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                events.push(EventDecl {
                    name: values[0].clone(),
                    data: values[1].clone(),
                    description: values[2].clone(),
                    span: json_span(cells[0].span),
                });
            }
        }
        let mut scenarios = Vec::new();
        if let Some((_, table)) =
            document::section_table(module, unit, "场景", &["状态", "内容", "初始"])?
        {
            if !slots.is_empty() {
                return Err(design_error(
                    "web.scene.not_leaf",
                    "`场景` is only allowed on a leaf component (no child slots)",
                ));
            }
            if table.rows.len() > self.config.max_scenes {
                return Err(design_error(
                    "web.limit.scenes",
                    format!("scene limit {} exceeded", self.config.max_scenes),
                ));
            }
            let mut seen = BTreeSet::new();
            let mut initial = 0;
            for cells in &table.rows {
                let state = cells[0].text.trim().to_string();
                if !valid_state(&state) {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.scene.state",
                        format!("state {state:?} must be a lowercase ASCII slug"),
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                if !seen.insert(state.clone()) {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.scene.state_duplicate",
                        format!("state {state:?} is declared twice"),
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                let link = single_link(&cells[1], &module.relative, cells[1].span)?;
                let (target_module, target_unit) = self.resolve_content_unit(module, link)?;
                if cells[1].text.trim() != link.text.trim() {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.scene.content",
                        "场景 content cell must contain only the content Link",
                    )
                    .at(module.relative.clone(), Some(cells[1].span))]));
                }
                let is_initial = parse_initial(cells[2].text.trim()).map_err(|message| {
                    LoadError::Design(vec![Diagnostic::error("web.scene.initial", message)
                        .at(module.relative.clone(), Some(cells[2].span))])
                })?;
                if is_initial {
                    initial += 1;
                }
                let content = source_ref(&target_module, &target_unit, target_unit.anchor_text());
                let content_start = target_unit
                    .heading_span
                    .map(|(_, end)| end)
                    .unwrap_or(target_unit.span.0);
                let content_blocks =
                    document::content_blocks(&target_module, (content_start, target_unit.span.1));
                scenarios.push(Scenario {
                    state,
                    content,
                    content_blocks,
                    initial: is_initial,
                });
            }
            if initial != 1 {
                return Err(design_error(
                    "web.scene.initial",
                    format!("exactly one scene must be initial, found {initial}"),
                ));
            }
        }
        let mut interactions = Vec::new();
        if let Some((_, table)) =
            document::section_table(module, unit, "交互", &["当前", "事件", "下一状态"])?
        {
            if scenarios.is_empty() {
                return Err(design_error(
                    "web.interaction.without_scene",
                    "`交互` requires a `场景` table",
                ));
            }
            if table.rows.len() > self.config.max_transitions {
                return Err(design_error(
                    "web.limit.transitions",
                    format!("transition limit {} exceeded", self.config.max_transitions),
                ));
            }
            let states: BTreeSet<&str> = scenarios.iter().map(|item| item.state.as_str()).collect();
            let initial_state = scenarios
                .iter()
                .find(|item| item.initial)
                .map(|item| item.state.clone())
                .unwrap_or_default();
            let mut seen = BTreeSet::new();
            for cells in &table.rows {
                let values = plain_text(cells, module, "web.interaction.text")?;
                let (current, event, next) =
                    (values[0].clone(), values[1].clone(), values[2].clone());
                if !states.contains(current.as_str()) || !states.contains(next.as_str()) {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.interaction.state",
                        format!(
                            "transition {current:?} -> {next:?} references an undeclared state"
                        ),
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                if event.is_empty() {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.interaction.event",
                        "transition event label must not be empty",
                    )
                    .at(module.relative.clone(), Some(cells[1].span))]));
                }
                if !seen.insert((current.clone(), event.clone())) {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.interaction.event_duplicate",
                        format!("event {event:?} is declared twice for state {current:?}"),
                    )
                    .at(module.relative.clone(), Some(cells[1].span))]));
                }
                interactions.push(Interaction {
                    current,
                    event,
                    next,
                    span: json_span(cells[0].span),
                });
            }
            let mut reachable = BTreeSet::from([initial_state.clone()]);
            let mut changed = true;
            while changed {
                changed = false;
                for transition in &interactions {
                    if reachable.contains(&transition.current)
                        && !reachable.contains(&transition.next)
                    {
                        reachable.insert(transition.next.clone());
                        changed = true;
                    }
                }
            }
            for state in &states {
                if !reachable.contains(*state) {
                    return Err(design_error(
                        "web.interaction.unreachable",
                        format!("scene state {state:?} is not reachable from the initial state"),
                    ));
                }
            }
            if scenarios.len() > 1 && interactions.is_empty() {
                return Err(design_error(
                    "web.interaction.missing",
                    "multi-state `场景` requires an `交互` table",
                ));
            }
        } else if scenarios.len() > 1 {
            return Err(design_error(
                "web.interaction.missing",
                "multi-state `场景` requires an `交互` table",
            ));
        }
        let mut dependencies = Vec::new();
        if let Some((_, table)) = document::section_table(module, unit, "依赖", &["组件", "原因"])?
        {
            for cells in &table.rows {
                let link = single_link(&cells[0], &module.relative, cells[0].span)?;
                if cells[0].text.trim() != link.text.trim() {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.dependency.target",
                        "依赖 component cell must contain only the Link",
                    )
                    .at(module.relative.clone(), Some(cells[0].span))]));
                }
                let reason = cells[1].text.trim().to_string();
                if reason.is_empty() {
                    return Err(LoadError::Design(vec![Diagnostic::error(
                        "web.dependency.reason",
                        "依赖 reason must not be empty",
                    )
                    .at(module.relative.clone(), Some(cells[1].span))]));
                }
                let (target_module, target_unit) =
                    self.resolve_dependency_component(module, link)?;
                // A dependency names a design component that may not be placed in
                // this visual tree; load its definition so the graph is explicit.
                let target_key = normalized_key(&target_module, target_unit.anchor_text());
                if self.stack.iter().any(|item| item == &target_key) {
                    return Err(design_error(
                        "web.dependency.cycle",
                        format!(
                            "design dependency cycle at {target_key}; coordination is required"
                        ),
                    ));
                }
                let target_key = self.load_definition(
                    &target_module,
                    &target_unit,
                    target_unit.anchor_text(),
                    depth + 1,
                )?;
                dependencies.push(Dependency {
                    target: target_key,
                    reason,
                    span: json_span(cells[0].span),
                });
            }
        }
        let mut acceptance = None;
        if let Some(section) = document::direct_sections(module, unit)
            .into_iter()
            .find(|section| section.name == "验收")
        {
            let start = section
                .heading_span
                .map(|(_, end)| end)
                .unwrap_or(section.span.0);
            let text = module
                .text_span(start, section.span.1)
                .unwrap_or_default()
                .trim()
                .to_string();
            if text.is_empty() {
                return Err(design_error(
                    "web.acceptance.empty",
                    "`验收` section must not be empty",
                ));
            }
            acceptance = Some(Acceptance {
                text,
                span: json_span(section.span),
            });
        }
        let content = match document::direct_sections(module, unit)
            .into_iter()
            .find(|section| section.name == "内容")
        {
            Some(section) => {
                let start = section
                    .heading_span
                    .map(|(_, end)| end)
                    .unwrap_or(section.span.0);
                document::content_blocks(module, (start, section.span.1))
            }
            None => Vec::new(),
        };
        self.stack.pop();
        if self.definitions.len() >= self.config.max_definitions {
            return Err(design_error(
                "web.limit.definitions",
                format!("definition limit {} exceeded", self.config.max_definitions),
            ));
        }
        let definition = ComponentDef {
            key: key.clone(),
            source: source_ref(module, unit, anchor),
            slots,
            content,
            inputs,
            events,
            scenarios,
            interactions,
            dependencies,
            acceptance,
        };
        self.definitions.insert(key.clone(), definition);
        Ok(key)
    }
}

impl Loader {
    fn verify_stable(&mut self) -> Result<(), LoadError> {
        let modules: Vec<Module> = self.modules.values().cloned().collect();
        for module in modules {
            let fresh = analysis::analyze(&self.config.cli, &module.path, &self.root)?;
            if fresh.source_digest != module.source_digest {
                return Err(LoadError::Engine(vec![Diagnostic::error(
                    "web.engine.stale",
                    format!(
                        "source {} changed during one design load ({} -> {})",
                        module.relative, module.source_digest, fresh.source_digest
                    ),
                )
                .at(module.relative.clone(), None)]));
            }
        }
        Ok(())
    }
}

fn valid_state(state: &str) -> bool {
    let mut chars = state.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '_' | '-'))
}

fn validate_design(definitions: &BTreeMap<String, ComponentDef>) -> Result<(), LoadError> {
    // Dependencies must name loaded design components and stay acyclic.
    let mut edges: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (key, definition) in definitions {
        for dependency in &definition.dependencies {
            if !definitions.contains_key(&dependency.target) {
                return Err(LoadError::Design(vec![Diagnostic::error(
                    "web.dependency.unknown",
                    format!(
                        "依赖 target {:?} is not a loaded design component",
                        dependency.target
                    ),
                )
                .at(
                    definition.source.path.clone(),
                    Some((dependency.span.start, dependency.span.end)),
                )]));
            }
            edges
                .entry(key.as_str())
                .or_default()
                .push(dependency.target.as_str());
        }
    }
    fn visit<'a>(
        node: &'a str,
        edges: &BTreeMap<&'a str, Vec<&'a str>>,
        visiting: &mut BTreeSet<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> bool {
        if done.contains(node) {
            return true;
        }
        if !visiting.insert(node) {
            return false;
        }
        if let Some(targets) = edges.get(node) {
            for target in targets {
                if !visit(target, edges, visiting, done) {
                    return false;
                }
            }
        }
        visiting.remove(node);
        done.insert(node);
        true
    }
    let mut done = BTreeSet::new();
    for node in edges.keys() {
        let mut visiting = BTreeSet::new();
        if !visit(node, &edges, &mut visiting, &mut done) {
            return Err(design_error(
                "web.dependency.cycle",
                "design dependency cycle requires coordination and cannot be claimed parallel",
            ));
        }
    }
    // Scene content must never be a design component declaration.
    let keys: BTreeSet<String> = definitions.keys().cloned().collect();
    for definition in definitions.values() {
        for scenario in &definition.scenarios {
            let target = normalized_key_from_source(&scenario.content);
            if keys.contains(&target) {
                return Err(design_error(
                    "web.scene.content_component",
                    format!(
                        "场景 content {:?} is a design component declaration",
                        target
                    ),
                ));
            }
        }
    }
    Ok(())
}

fn normalized_key_from_source(source: &SourceRef) -> String {
    format!("{}#{}", source.path, source.anchor)
}

/// Load one explicit design unit and interpret the contract.
pub fn load(config: &LoadConfig) -> Result<Design, LoadError> {
    if config.unit.starts_with('#') {
        return Err(design_error(
            "web.unit.anchor_invalid",
            "`unit` is the exact anchor without a leading '#'",
        ));
    }
    let root = config.root.canonicalize().map_err(|error| {
        engine_error(
            "web.engine.root",
            format!(
                "cannot canonicalize root {}: {error}",
                config.root.display()
            ),
        )
    })?;
    let entry = config.entry.canonicalize().map_err(|error| {
        engine_error(
            "web.engine.entry",
            format!(
                "cannot canonicalize entry {}: {error}",
                config.entry.display()
            ),
        )
    })?;
    if !entry.starts_with(&root) {
        return Err(design_error(
            "web.unit.entry_outside_root",
            "ENTRY must stay inside --root",
        ));
    }
    if entry.extension().and_then(|ext| ext.to_str()) != Some("md")
        || !entry.to_string_lossy().ends_with(".mq.md")
    {
        return Err(design_error(
            "web.unit.entry_kind",
            "ENTRY must be a .mq.md document",
        ));
    }
    let mut loader = Loader {
        config: config.clone(),
        root: root.clone(),
        modules: BTreeMap::new(),
        definitions: BTreeMap::new(),
        stack: Vec::new(),
        source_bytes: 0,
    };
    let module = loader.analyze(&entry)?;
    let unit = document::knowledge_h2(&module, &config.unit)?;
    let root_key = loader.load_definition(&module, &unit, &config.unit, 0)?;
    validate_design(&loader.definitions)?;
    loader.verify_stable()?;
    let mut instances = Vec::new();
    collect_instances(&loader.definitions, &root_key, "root", &mut instances);
    if instances.len() > config.max_instances {
        return Err(design_error(
            "web.limit.instances",
            format!("instance limit {} exceeded", config.max_instances),
        ));
    }
    let mut sources = loader
        .modules
        .values()
        .map(|module| SourceIdentity {
            path: module.relative.clone(),
            module_id: module.module_id.clone(),
            source_digest: module.source_digest.clone(),
            source_bytes: module.source.len(),
            source_lines: module.source.lines().count(),
        })
        .collect::<Vec<_>>();
    sources.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(Design {
        root: root_key,
        root_dir: root.clone(),
        definitions: loader.definitions,
        instances,
        sources,
    })
}

fn collect_instances(
    definitions: &BTreeMap<String, ComponentDef>,
    key: &str,
    path: &str,
    out: &mut Vec<Instance>,
) {
    out.push(Instance {
        id: path.to_string(),
        definition: key.to_string(),
    });
    if let Some(definition) = definitions.get(key) {
        for slot in &definition.slots {
            collect_instances(
                definitions,
                &slot.target,
                &format!("{path}/{}", slot.slot),
                out,
            );
        }
    }
}

/// Deterministic design identity (FNV-1a over root, sources and definitions).
pub fn design_id(design: &Design) -> String {
    fn fnv(bytes: &[u8]) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
        hash
    }
    let mut material = String::new();
    material.push_str(&design.root);
    material.push('\n');
    for source in &design.sources {
        material.push_str(&format!("{}:{}\n", source.path, source.source_digest));
    }
    for (key, definition) in &design.definitions {
        material.push_str(&format!("{key}:"));
        for slot in &definition.slots {
            material.push_str(&format!("{}:{};", slot.slot, slot.target));
        }
        material.push('\n');
    }
    format!(
        "fnv128:{:016x}{:016x}",
        fnv(material.as_bytes()),
        material.len()
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignGraph {
    /// Visual containment: parent definition key -> child definition key (+slot).
    pub visual_edges: Vec<(String, String, String)>,
    /// Non-visual design dependencies: definition key -> target definition key.
    pub dependency_edges: Vec<(String, String, String)>,
    /// Dependency cycles that need coordination (normally empty; load rejects them).
    pub dependency_cycles: Vec<Vec<String>>,
}

pub fn graph(design: &Design) -> DesignGraph {
    let mut visual_edges = Vec::new();
    let mut dependency_edges = Vec::new();
    for (key, definition) in &design.definitions {
        for slot in &definition.slots {
            visual_edges.push((key.clone(), slot.target.clone(), slot.slot.clone()));
        }
        for dependency in &definition.dependencies {
            dependency_edges.push((
                key.clone(),
                dependency.target.clone(),
                dependency.reason.clone(),
            ));
        }
    }
    let mut adjacency: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (from, to, _) in &dependency_edges {
        adjacency
            .entry(from.as_str())
            .or_default()
            .push(to.as_str());
    }
    let mut cycles: Vec<Vec<String>> = Vec::new();
    let mut done: BTreeSet<&str> = BTreeSet::new();
    fn walk<'a>(
        node: &'a str,
        adjacency: &BTreeMap<&'a str, Vec<&'a str>>,
        stack: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
        cycles: &mut Vec<Vec<String>>,
    ) {
        if done.contains(node) {
            return;
        }
        if let Some(position) = stack.iter().position(|item| *item == node) {
            cycles.push(
                stack[position..]
                    .iter()
                    .map(|item| item.to_string())
                    .collect(),
            );
            return;
        }
        stack.push(node);
        if let Some(targets) = adjacency.get(node) {
            for target in targets {
                walk(target, adjacency, stack, done, cycles);
            }
        }
        stack.pop();
        done.insert(node);
    }
    for node in adjacency.keys() {
        let mut stack = Vec::new();
        walk(node, &adjacency, &mut stack, &mut done, &mut cycles);
    }
    cycles.sort();
    cycles.dedup();
    DesignGraph {
        visual_edges,
        dependency_edges,
        dependency_cycles: cycles,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    pub added_components: Vec<String>,
    pub removed_components: Vec<String>,
    pub changed_components: Vec<String>,
    pub changed_sources: Vec<String>,
    pub unchanged: bool,
}

/// Compare two accepted designs; a changed source digest or component model is drift.
pub fn drift(previous: &Design, current: &Design) -> Drift {
    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    for key in current.definitions.keys() {
        match previous.definitions.get(key) {
            None => added.push(key.clone()),
            Some(before) if before != &current.definitions[key] => changed.push(key.clone()),
            Some(_) => {}
        }
    }
    for key in previous.definitions.keys() {
        if !current.definitions.contains_key(key) {
            removed.push(key.clone());
        }
    }
    let mut changed_sources = Vec::new();
    let previous_sources: BTreeMap<&str, &str> = previous
        .sources
        .iter()
        .map(|source| (source.path.as_str(), source.source_digest.as_str()))
        .collect();
    let current_sources: BTreeMap<&str, &str> = current
        .sources
        .iter()
        .map(|source| (source.path.as_str(), source.source_digest.as_str()))
        .collect();
    for path in current_sources.keys() {
        if previous_sources.get(path) != current_sources.get(path) {
            changed_sources.push(path.to_string());
        }
    }
    for path in previous_sources.keys() {
        if !current_sources.contains_key(path) {
            changed_sources.push(path.to_string());
        }
    }
    added.sort();
    removed.sort();
    changed.sort();
    changed_sources.sort();
    let unchanged =
        added.is_empty() && removed.is_empty() && changed.is_empty() && changed_sources.is_empty();
    Drift {
        added_components: added,
        removed_components: removed,
        changed_components: changed,
        changed_sources,
        unchanged,
    }
}

/// Select one loaded component and its visual subtree as an independent Design.
pub fn slice(design: &Design, component: &str) -> Result<Design, LoadError> {
    if !design.definitions.contains_key(component) {
        return Err(design_error(
            "web.slice.unknown",
            format!("unknown component definition {component:?}"),
        ));
    }
    let mut keys: BTreeSet<String> = BTreeSet::new();
    let mut queue = vec![component.to_string()];
    while let Some(key) = queue.pop() {
        if !keys.insert(key.clone()) {
            continue;
        }
        if let Some(definition) = design.definitions.get(&key) {
            for slot in &definition.slots {
                queue.push(slot.target.clone());
            }
        }
    }
    let definitions: BTreeMap<String, ComponentDef> = design
        .definitions
        .iter()
        .filter(|(key, _)| keys.contains(*key))
        .map(|(key, definition)| (key.clone(), definition.clone()))
        .collect();
    let mut instances = Vec::new();
    collect_instances(&definitions, component, "root", &mut instances);
    let used_paths: BTreeSet<String> = definitions
        .values()
        .map(|definition| definition.source.path.clone())
        .collect();
    let sources = design
        .sources
        .iter()
        .filter(|source| used_paths.contains(&source.path))
        .cloned()
        .collect();
    Ok(Design {
        root: component.to_string(),
        root_dir: design.root_dir.clone(),
        definitions,
        instances,
        sources,
    })
}

fn relative_link(base: Option<&Path>, root: &Path, path: &str) -> String {
    let Some(base) = base else {
        return path.to_string();
    };
    let target = root.join(path);
    let base_components: Vec<_> = base.components().collect();
    let target_components: Vec<_> = target.components().collect();
    let mut common = 0;
    while common < base_components.len()
        && common < target_components.len()
        && base_components[common] == target_components[common]
    {
        common += 1;
    }
    let mut relative = PathBuf::new();
    for _ in common..base_components.len() {
        relative.push("..");
    }
    for component in &target_components[common..] {
        relative.push(component.as_os_str());
    }
    relative.to_string_lossy().replace('\\', "/")
}

fn push_source_link(out: &mut String, base: Option<&Path>, design: &Design, source: &SourceRef) {
    let link = relative_link(base, &design.root_dir, &source.path);
    out.push_str(&format!(
        "- [{}]({}#{}) — `sha256:{}`\n",
        source.path, link, source.anchor, source.source_digest
    ));
}

/// Derive the Markdown handoff from the model only; never re-reads sources.
/// Links are project-relative (authoritative when the handoff stays in-project).
pub fn handoff(design: &Design) -> String {
    handoff_with_base(design, None)
}

/// Handoff whose source links are recomputed relative to an output directory.
pub fn handoff_relative_to(design: &Design, output_dir: &Path) -> String {
    handoff_with_base(design, Some(output_dir))
}

fn handoff_with_base(design: &Design, base: Option<&Path>) -> String {
    let graph = graph(design);
    let mut out = String::new();
    out.push_str("# Design handoff\n\n");
    out.push_str(&format!("- design id: `{}`\n", design_id(design)));
    out.push_str(&format!("- root: `{}`\n\n", design.root));
    out.push_str("## Sources\n\n");
    for source in &design.sources {
        out.push_str(&format!(
            "- `{}` — `sha256:{}`\n",
            source.path, source.source_digest
        ));
    }
    out.push_str("\n## Component tree\n\n");
    for instance in &design.instances {
        let depth = instance.id.matches('/').count();
        let indent = "  ".repeat(depth);
        out.push_str(&format!(
            "{indent}- `{}` → `{}`\n",
            instance.id, instance.definition
        ));
    }
    out.push_str("\n## Design graph\n\n");
    out.push_str("Visual containment:\n");
    for (parent, child, slot) in &graph.visual_edges {
        out.push_str(&format!("- `{parent}` --{slot}--> `{child}`\n"));
    }
    out.push_str("\nNon-visual dependencies:\n");
    if graph.dependency_edges.is_empty() {
        out.push_str("- 未声明\n");
    }
    for (from, to, reason) in &graph.dependency_edges {
        out.push_str(&format!("- `{from}` -> `{to}`: {reason}\n"));
    }
    if !graph.dependency_cycles.is_empty() {
        out.push_str("\nDependency cycle groups (需要协调，不自动宣称可并行):\n");
        for group in &graph.dependency_cycles {
            out.push_str(&format!("- {}\n", group.join(" -> ")));
        }
    }
    out.push_str("\n## Components\n\n");
    for (key, definition) in &design.definitions {
        out.push_str(&format!("### `{key}`\n\n"));
        out.push_str("Source:\n");
        push_source_link(&mut out, base, design, &definition.source);
        let instances: Vec<&str> = design
            .instances
            .iter()
            .filter(|instance| &instance.definition == key)
            .map(|instance| instance.id.as_str())
            .collect();
        if !instances.is_empty() {
            out.push_str(&format!("\nInstances: {}\n", instances.join(", ")));
        }
        if !definition.content.is_empty() {
            out.push_str("\nResponsibility / visual notes:\n");
            for block in &definition.content {
                let text = block.text.trim();
                if !text.is_empty() {
                    out.push_str(&format!(
                        "- ({}) `{}`\n",
                        block.kind,
                        text.replace('`', "\\`").replace('\n', " ")
                    ));
                }
            }
        }
        out.push_str(&format!("\nLayout slots ({}):\n", definition.slots.len()));
        for slot in &definition.slots {
            out.push_str(&format!(
                "- row {} slot `{}` width `{}` -> `{}`\n",
                slot.row, slot.slot, slot.width, slot.target
            ));
        }
        if !definition.inputs.is_empty() {
            out.push_str("\nInputs:\n");
            for input in &definition.inputs {
                out.push_str(&format!(
                    "- `{}` ({}) {}\n",
                    input.name, input.entry_type, input.description
                ));
            }
        }
        if !definition.events.is_empty() {
            out.push_str("\nEvents:\n");
            for event in &definition.events {
                out.push_str(&format!(
                    "- `{}` ({}) {}\n",
                    event.name, event.data, event.description
                ));
            }
        }
        if !definition.scenarios.is_empty() {
            out.push_str("\nScenarios:\n");
            for scenario in &definition.scenarios {
                out.push_str(&format!(
                    "- `{}`{} content `{}#{}`\n",
                    scenario.state,
                    if scenario.initial { " (initial)" } else { "" },
                    scenario.content.path,
                    scenario.content.anchor
                ));
            }
        }
        if !definition.interactions.is_empty() {
            out.push_str("\nInteractions:\n");
            for interaction in &definition.interactions {
                out.push_str(&format!(
                    "- `{}` --{}--> `{}`\n",
                    interaction.current, interaction.event, interaction.next
                ));
            }
        }
        if !definition.dependencies.is_empty() {
            out.push_str("\nDependencies:\n");
            for dependency in &definition.dependencies {
                out.push_str(&format!(
                    "- `{}`: {}\n",
                    dependency.target, dependency.reason
                ));
            }
        }
        if let Some(acceptance) = &definition.acceptance {
            out.push_str(&format!("\nAcceptance:\n{}\n", acceptance.text));
        }
        out.push_str("\n未实现/边界: 原型与模拟交付；真实业务功能、登录/支付/数据库/网络由目标应用实现；本 handoff 不生成生产代码。\n\n");
    }
    out
}

/// Count definitions/instances for diagnostics and tests.
pub fn statistics(design: &Design) -> (usize, usize) {
    (design.definitions.len(), design.instances.len())
}
