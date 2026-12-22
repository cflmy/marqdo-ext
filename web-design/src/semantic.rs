//! Semantic recoverability detection, provenance tracking, experiment bundle
//! export (E1/E2/E3/E4), ablation controls, and artifact drift verification
//! over the interpreted Marqdo Web design model.
//!
//! No LLM, no network, no extra Markdown parser, and no external crate beyond
//! `serde` / `serde_json` / `std`. Every structured entity, field, and
//! unverifiable region is derived from the public Analysis AST and UTF-8 spans
//! already loaded by `marqdo-web-design`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::diagnostic::{Diagnostic, LoadError, Span};
use crate::document::ContentBlock;
use crate::{design_id, Design, SourceRef};

pub const SEMANTIC_GRAPH_SCHEMA: &str = "marqdo.web.semantic-graph";
pub const RECOVERABILITY_REPORT_SCHEMA: &str = "marqdo.web.semantic-report";
pub const SEMANTIC_PROJECTION_SCHEMA: &str = "marqdo.web.semantic-projection";
pub const EXPERIMENT_BUNDLE_SCHEMA: &str = "marqdo.web.experiment-bundle";
pub const ARTIFACT_DRIFT_SCHEMA: &str = "marqdo.web.artifact-drift";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceRef {
    pub path: String,
    pub module_id: String,
    pub unit_id: String,
    pub anchor: String,
    pub source_digest: String,
    pub span: Span,
}

impl ProvenanceRef {
    fn from_source(source: &SourceRef, span_override: Option<(usize, usize)>) -> Self {
        let span = match span_override {
            Some((start, end)) => Span { start, end },
            None => source.span.clone(),
        };
        Self {
            path: source.path.clone(),
            module_id: source.module_id.clone(),
            unit_id: source.unit_id.clone(),
            anchor: source.anchor.clone(),
            source_digest: source.source_digest.clone(),
            span,
        }
    }

    pub fn resource_label(&self) -> String {
        format!("{}#{}", self.path, self.anchor)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticField {
    pub name: String,
    pub value: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticRecord {
    pub record_key: String,
    pub row_index: usize,
    pub fields: Vec<SemanticField>,
}

impl SemanticRecord {
    pub fn field_value(&self, col: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|f| f.name == col)
            .map(|f| f.value.as_str())
    }

    fn set_field_value(&mut self, col: &str, value: String) {
        if let Some(field) = self.fields.iter_mut().find(|f| f.name == col) {
            field.value = value;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticEntity {
    pub id: String,
    pub name: String,
    pub component_key: String,
    pub instance_ids: Vec<String>,
    pub scenario_state: Option<String>,
    pub key_column: String,
    pub columns: Vec<String>,
    pub records: Vec<SemanticRecord>,
    pub provenance: ProvenanceRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticScenarioState {
    pub state: String,
    pub initial: bool,
    pub content_anchor: String,
    pub entity_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticComponent {
    pub key: String,
    pub instances: Vec<String>,
    pub provenance: ProvenanceRef,
    pub slots: Vec<(String, String)>,
    pub inputs: Vec<String>,
    pub events: Vec<String>,
    pub dependencies: Vec<(String, String)>,
    pub scenarios: Vec<SemanticScenarioState>,
    pub transitions: Vec<(String, String, String)>,
    pub entity_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnverifiableKind {
    RawHtml,
    CodeFence,
    UnstructuredProse,
}

impl UnverifiableKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RawHtml => "raw_html",
            Self::CodeFence => "code_fence",
            Self::UnstructuredProse => "unstructured_prose",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnverifiableRegion {
    pub component_key: String,
    pub scenario_state: Option<String>,
    pub kind: UnverifiableKind,
    pub reason: String,
    pub preview_excerpt: String,
    pub provenance: ProvenanceRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticGraph {
    pub schema: String,
    pub design_id: String,
    pub root: String,
    pub components: Vec<SemanticComponent>,
    pub entities: Vec<SemanticEntity>,
    pub unverifiable_regions: Vec<UnverifiableRegion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SemanticQuery {
    EntityFieldLookup {
        entity: String,
        key_column: String,
        key_value: String,
        target_column: String,
    },
    FilteredMin {
        entity: String,
        target_column: String,
        filter_column: String,
        filter_value: String,
    },
    FilteredMax {
        entity: String,
        target_column: String,
        filter_column: String,
        filter_value: String,
    },
    FilteredCount {
        entity: String,
        filter_column: String,
        filter_value: String,
    },
    ActiveScenarioState {
        component: String,
    },
}

impl fmt::Display for SemanticQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EntityFieldLookup {
                entity,
                key_column,
                key_value,
                target_column,
            } => write!(
                f,
                "lookup:{entity}:{key_column}={key_value}:{target_column}"
            ),
            Self::FilteredMin {
                entity,
                target_column,
                filter_column,
                filter_value,
            } => write!(
                f,
                "min:{entity}:{target_column}:where:{filter_column}={filter_value}"
            ),
            Self::FilteredMax {
                entity,
                target_column,
                filter_column,
                filter_value,
            } => write!(
                f,
                "max:{entity}:{target_column}:where:{filter_column}={filter_value}"
            ),
            Self::FilteredCount {
                entity,
                filter_column,
                filter_value,
            } => write!(f, "count:{entity}:where:{filter_column}={filter_value}"),
            Self::ActiveScenarioState { component } => write!(f, "scenario:{component}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractorKind {
    ColumnFlattened,
    CssStripped,
    NaiveHtmlStrip,
    HtmlToMarkdown,
    SemanticDom,
    PreservedProjection,
}

impl ExtractorKind {
    pub const ALL: [Self; 6] = [
        Self::ColumnFlattened,
        Self::CssStripped,
        Self::NaiveHtmlStrip,
        Self::HtmlToMarkdown,
        Self::SemanticDom,
        Self::PreservedProjection,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ColumnFlattened => "column_flattened",
            Self::CssStripped => "css_stripped",
            Self::NaiveHtmlStrip => "naive_html_strip",
            Self::HtmlToMarkdown => "html_to_markdown",
            Self::SemanticDom => "semantic_dom",
            Self::PreservedProjection => "preserved_projection",
        }
    }
}

impl fmt::Display for ExtractorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Applicability {
    Exact,
    Likely,
    Ambiguous,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LossKind {
    UnrecoverableStateCollision,
    BrokenFieldAssociation,
    MissingFact,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticLossFinding {
    pub code: String,
    pub kind: LossKind,
    pub extractor: ExtractorKind,
    pub query: String,
    pub resource: String,
    pub changed_fact: String,
    pub answer_before: String,
    pub answer_after: String,
    pub html_rendering_changed: bool,
    pub extracted_changed: bool,
    pub lost_information: String,
    pub provenance: ProvenanceRef,
    pub applicability: Applicability,
    pub guidance: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractorSummary {
    pub extractor: ExtractorKind,
    pub total_checks: usize,
    pub recoverable: usize,
    pub unrecoverable: usize,
    pub not_distinguishable: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditMetrics {
    pub structured_block_count: usize,
    pub unverifiable_block_count: usize,
    pub verifiable_coverage_percent: u32,
    pub entity_count: usize,
    pub record_count: usize,
    pub field_fact_count: usize,
    pub scenario_component_count: usize,
    pub cross_component_edge_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterfactualCase {
    pub query: String,
    pub resource: String,
    pub changed_fact: String,
    pub answer_s1: String,
    pub answer_s2: String,
    pub recoverable_by_extractor: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoverabilityReport {
    pub schema: String,
    pub design_id: String,
    pub root: String,
    pub queries_evaluated: Vec<String>,
    pub metrics: AuditMetrics,
    pub summaries: Vec<ExtractorSummary>,
    pub counterfactual_pairs: Vec<CounterfactualCase>,
    pub findings: Vec<SemanticLossFinding>,
    pub unverifiable_regions: Vec<UnverifiableRegion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AblationFlag {
    Provenance,
    EntityBinding,
    Scoping,
    UnverifiableMarkers,
}

impl AblationFlag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Provenance => "provenance",
            Self::EntityBinding => "entity_binding",
            Self::Scoping => "scoping",
            Self::UnverifiableMarkers => "unverifiable_markers",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AblationConfig {
    pub no_provenance: bool,
    pub no_entity_binding: bool,
    pub no_scoping: bool,
    pub no_unverifiable_markers: bool,
}

impl AblationConfig {
    pub fn apply(&mut self, flag: AblationFlag) {
        match flag {
            AblationFlag::Provenance => self.no_provenance = true,
            AblationFlag::EntityBinding => self.no_entity_binding = true,
            AblationFlag::Scoping => self.no_scoping = true,
            AblationFlag::UnverifiableMarkers => self.no_unverifiable_markers = true,
        }
    }

    pub fn any(&self) -> bool {
        self.no_provenance
            || self.no_entity_binding
            || self.no_scoping
            || self.no_unverifiable_markers
    }
}

/// Parse one `--ablate` flag for E3 ablation experiments.
pub fn parse_ablation(name: &str) -> Result<AblationFlag, Diagnostic> {
    match name.trim() {
        "provenance" => Ok(AblationFlag::Provenance),
        "entity_binding" => Ok(AblationFlag::EntityBinding),
        "scoping" => Ok(AblationFlag::Scoping),
        "unverifiable_markers" => Ok(AblationFlag::UnverifiableMarkers),
        other => Err(Diagnostic::error(
            "web.semantic.query_invalid",
            format!(
                "unknown ablation flag {other:?}; expected provenance|entity_binding|scoping|unverifiable_markers"
            ),
        )),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SemanticScope {
    pub queries: Vec<SemanticQuery>,
    pub max_bytes: Option<usize>,
    pub include_unverifiable_markers: bool,
    pub ablations: AblationConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostMetrics {
    pub source_bytes: usize,
    pub source_lines: usize,
    pub extra_semantic_declarations: usize,
    pub full_bytes: usize,
    pub projected_bytes: usize,
    pub byte_reduction_percent: u32,
    pub estimated_full_tokens: usize,
    pub estimated_projected_tokens: usize,
    pub semantic_json_bytes: usize,
    pub json_ld_bytes: usize,
    pub flat_json_bytes: usize,
    pub html_bytes: usize,
    pub retained_facts: usize,
    pub pruned_facts: usize,
    pub budget_bytes: Option<usize>,
    pub budget_satisfied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticProjection {
    pub schema: String,
    pub design_id: String,
    pub root: String,
    pub scope_mode: String,
    pub scope_completeness: String,
    pub declared_queries: Vec<String>,
    pub recoverability_verified: bool,
    pub ablations: AblationConfig,
    pub cost: CostMetrics,
    pub components: Vec<SemanticComponent>,
    pub entities: Vec<SemanticEntity>,
    pub unverifiable_regions: Vec<UnverifiableRegion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperimentOptions {
    pub noise_level: u8,
}

impl Default for ExperimentOptions {
    fn default() -> Self {
        Self { noise_level: 1 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExperimentGroundTruth {
    pub query: String,
    pub resource: String,
    pub answer_s1: String,
    pub answer_s2: Option<String>,
    pub changed_fact: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExperimentVariant {
    pub variant: String,
    pub format: String,
    pub description: String,
    pub token_multiset_preserved: bool,
    pub bytes: usize,
    pub chars: usize,
    pub estimated_tokens: usize,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExperimentBundle {
    pub schema: String,
    pub design_id: String,
    pub root: String,
    pub noise_level: u8,
    pub metrics: AuditMetrics,
    pub ground_truth: Vec<ExperimentGroundTruth>,
    pub variants: Vec<ExperimentVariant>,
    pub unverifiable_regions: Vec<UnverifiableRegion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArtifactDriftReport {
    pub schema: String,
    pub artifact_kind: String,
    pub consistent: bool,
    pub design_id_matched: bool,
    pub expected_design_id: String,
    pub found_design_id: Option<String>,
    pub missing_entities: Vec<String>,
    pub missing_records: Vec<String>,
    pub missing_fields: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
}

fn safe_excerpt(text: &str) -> String {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = normalized.chars().take(80).collect();
    if normalized.chars().count() > 80 {
        out.push_str("...");
    }
    out
}

fn html_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn html_unescape(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn strip_heading_prefix(text: &str) -> String {
    let first_line = text.lines().next().unwrap_or("").trim();
    first_line.trim_start_matches('#').trim().to_string()
}

fn parse_numeric(raw: &str) -> Option<f64> {
    let cleaned = raw
        .trim()
        .trim_start_matches(['¥', '$', '€', '£', '￥'])
        .trim_end_matches(['元', '%'])
        .replace([',', '_'], "");
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn format_number(value: f64) -> String {
    if value.fract().abs() < 1e-9 && value.abs() < 1e15 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value}")
    }
}

fn is_visual_status_column(col: &str, entity: &SemanticEntity) -> bool {
    let lower = col.to_ascii_lowercase();
    if lower.contains("avail")
        || lower.contains("status")
        || lower.contains("done")
        || lower.contains("state")
        || lower.contains("stock")
        || col.contains("库存")
        || col.contains("状态")
        || col.contains("完成")
        || col.contains("可用")
    {
        return true;
    }
    entity.records.iter().all(|rec| {
        rec.field_value(col)
            .map(|v| {
                let vl = v.trim().to_ascii_lowercase();
                matches!(
                    vl.as_str(),
                    "true"
                        | "false"
                        | "yes"
                        | "no"
                        | "in stock"
                        | "out of stock"
                        | "available"
                        | "unavailable"
                        | "有货"
                        | "缺货"
                        | "已完成"
                        | "未完成"
                        | "是"
                        | "否"
                )
            })
            .unwrap_or(false)
    })
}

fn estimate_tokens(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

#[allow(clippy::too_many_arguments)]
fn collect_blocks(
    component_key: &str,
    instance_ids: &[String],
    source: &SourceRef,
    scenario_state: Option<&str>,
    blocks: &[ContentBlock],
    entities: &mut Vec<SemanticEntity>,
    unverifiable: &mut Vec<UnverifiableRegion>,
    component_entity_ids: &mut Vec<String>,
) {
    let mut current_heading: Option<String> = None;
    let mut table_index = 0usize;
    for block in blocks {
        match block.kind.as_str() {
            "heading" => {
                let cleaned = strip_heading_prefix(&block.text);
                if !cleaned.is_empty() {
                    current_heading = Some(cleaned);
                }
            }
            "table" => {
                if let Some(table) = &block.table {
                    table_index += 1;
                    let name = current_heading
                        .clone()
                        .unwrap_or_else(|| format!("{}.table_{table_index}", source.anchor));
                    let suffix = match scenario_state {
                        Some(state) => format!("scenario:{state}/table_{table_index}"),
                        None => format!("table_{table_index}"),
                    };
                    let id = format!("{component_key}/{suffix}");
                    let key_column = table.headers[0].clone();
                    let columns = table.headers.clone();
                    let records = table
                        .rows
                        .iter()
                        .enumerate()
                        .map(|(row_index, row)| {
                            let record_key = row[0].text.clone();
                            let fields = table
                                .headers
                                .iter()
                                .zip(row.iter())
                                .map(|(header, cell)| SemanticField {
                                    name: header.clone(),
                                    value: cell.text.clone(),
                                    span: Span {
                                        start: cell.span.0,
                                        end: cell.span.1,
                                    },
                                })
                                .collect();
                            SemanticRecord {
                                record_key,
                                row_index,
                                fields,
                            }
                        })
                        .collect();
                    let entity = SemanticEntity {
                        id: id.clone(),
                        name,
                        component_key: component_key.to_string(),
                        instance_ids: instance_ids.to_vec(),
                        scenario_state: scenario_state.map(ToString::to_string),
                        key_column,
                        columns,
                        records,
                        provenance: ProvenanceRef::from_source(source, Some(table.span)),
                    };
                    component_entity_ids.push(id);
                    entities.push(entity);
                } else if !block.text.trim().is_empty() {
                    unverifiable.push(UnverifiableRegion {
                        component_key: component_key.to_string(),
                        scenario_state: scenario_state.map(ToString::to_string),
                        kind: UnverifiableKind::UnstructuredProse,
                        reason: "table structure is irregular or missing consistent columns"
                            .to_string(),
                        preview_excerpt: safe_excerpt(&block.text),
                        provenance: ProvenanceRef::from_source(source, Some(block.span)),
                    });
                }
            }
            "placeholder" => {
                unverifiable.push(UnverifiableRegion {
                    component_key: component_key.to_string(),
                    scenario_state: scenario_state.map(ToString::to_string),
                    kind: UnverifiableKind::RawHtml,
                    reason: "raw HTML is rendered as inert text and excluded from static semantic guarantees".to_string(),
                    preview_excerpt: safe_excerpt(&block.text),
                    provenance: ProvenanceRef::from_source(source, Some(block.span)),
                });
            }
            "code" => {
                unverifiable.push(UnverifiableRegion {
                    component_key: component_key.to_string(),
                    scenario_state: scenario_state.map(ToString::to_string),
                    kind: UnverifiableKind::CodeFence,
                    reason:
                        "code fences (CSS/SVG/JS/source) are not executed or statically verified"
                            .to_string(),
                    preview_excerpt: safe_excerpt(&block.text),
                    provenance: ProvenanceRef::from_source(source, Some(block.span)),
                });
            }
            "paragraph" | "list" | "quote" if !block.text.trim().is_empty() => {
                unverifiable.push(UnverifiableRegion {
                    component_key: component_key.to_string(),
                    scenario_state: scenario_state.map(ToString::to_string),
                    kind: UnverifiableKind::UnstructuredProse,
                    reason: "free-form prose is not bound to structured entity-field keys"
                        .to_string(),
                    preview_excerpt: safe_excerpt(&block.text),
                    provenance: ProvenanceRef::from_source(source, Some(block.span)),
                });
            }
            _ => {}
        }
    }
}

/// Extract the deterministic semantic graph from a loaded `Design`.
pub fn extract_semantics(design: &Design) -> SemanticGraph {
    let mut components = Vec::new();
    let mut entities = Vec::new();
    let mut unverifiable_regions = Vec::new();

    for (key, def) in &design.definitions {
        let instance_ids: Vec<String> = design
            .instances
            .iter()
            .filter(|inst| &inst.definition == key)
            .map(|inst| inst.id.clone())
            .collect();
        let mut component_entity_ids = Vec::new();

        collect_blocks(
            key,
            &instance_ids,
            &def.source,
            None,
            &def.content,
            &mut entities,
            &mut unverifiable_regions,
            &mut component_entity_ids,
        );

        let mut scenarios = Vec::new();
        for scenario in &def.scenarios {
            let mut state_entity_ids = Vec::new();
            collect_blocks(
                key,
                &instance_ids,
                &scenario.content,
                Some(&scenario.state),
                &scenario.content_blocks,
                &mut entities,
                &mut unverifiable_regions,
                &mut state_entity_ids,
            );
            component_entity_ids.extend(state_entity_ids.iter().cloned());
            scenarios.push(SemanticScenarioState {
                state: scenario.state.clone(),
                initial: scenario.initial,
                content_anchor: format!("{}#{}", scenario.content.path, scenario.content.anchor),
                entity_ids: state_entity_ids,
            });
        }

        components.push(SemanticComponent {
            key: key.clone(),
            instances: instance_ids,
            provenance: ProvenanceRef::from_source(&def.source, None),
            slots: def
                .slots
                .iter()
                .map(|s| (s.slot.clone(), s.target.clone()))
                .collect(),
            inputs: def.inputs.iter().map(|i| i.name.clone()).collect(),
            events: def.events.iter().map(|e| e.name.clone()).collect(),
            dependencies: def
                .dependencies
                .iter()
                .map(|d| (d.target.clone(), d.reason.clone()))
                .collect(),
            scenarios,
            transitions: def
                .interactions
                .iter()
                .map(|t| (t.current.clone(), t.event.clone(), t.next.clone()))
                .collect(),
            entity_ids: component_entity_ids,
        });
    }

    SemanticGraph {
        schema: SEMANTIC_GRAPH_SCHEMA.to_string(),
        design_id: design_id(design),
        root: design.root.clone(),
        components,
        entities,
        unverifiable_regions,
    }
}

fn compute_metrics(graph: &SemanticGraph) -> AuditMetrics {
    let entity_count = graph.entities.len();
    let record_count: usize = graph.entities.iter().map(|e| e.records.len()).sum();
    let field_fact_count: usize = graph
        .entities
        .iter()
        .map(|e| e.records.iter().map(|r| r.fields.len()).sum::<usize>())
        .sum();
    let scenario_component_count = graph
        .components
        .iter()
        .filter(|c| !c.scenarios.is_empty())
        .count();
    let cross_component_edge_count: usize = graph
        .components
        .iter()
        .map(|c| c.slots.len() + c.dependencies.len())
        .sum();
    let structured_block_count = entity_count + scenario_component_count;
    let unverifiable_block_count = graph.unverifiable_regions.len();
    let total_blocks = structured_block_count + unverifiable_block_count;
    let verifiable_coverage_percent = if total_blocks == 0 {
        100
    } else {
        ((structured_block_count as f64 / total_blocks as f64) * 100.0).round() as u32
    };
    AuditMetrics {
        structured_block_count,
        unverifiable_block_count,
        verifiable_coverage_percent,
        entity_count,
        record_count,
        field_fact_count,
        scenario_component_count,
        cross_component_edge_count,
    }
}

/// Derive canonical queries for every structured table entity and multi-state
/// component when the caller did not specify explicit `--query` specs.
pub fn derive_default_queries(graph: &SemanticGraph) -> Vec<SemanticQuery> {
    let mut queries = Vec::new();
    for entity in &graph.entities {
        if entity.records.len() < 2 || entity.columns.len() < 2 {
            continue;
        }
        let first_key = entity.records[0].record_key.clone();
        let last_col = entity.columns.last().cloned().unwrap_or_default();
        queries.push(SemanticQuery::EntityFieldLookup {
            entity: entity.id.clone(),
            key_column: entity.key_column.clone(),
            key_value: first_key,
            target_column: last_col,
        });

        let numeric_cols: Vec<&String> = entity
            .columns
            .iter()
            .skip(1)
            .filter(|col| {
                let vals: Vec<Option<f64>> = entity
                    .records
                    .iter()
                    .map(|r| r.field_value(col).and_then(parse_numeric))
                    .collect();
                if vals.iter().any(Option::is_none) {
                    return false;
                }
                let unique: BTreeSet<String> =
                    vals.into_iter().flatten().map(format_number).collect();
                unique.len() >= 2
            })
            .collect();

        let filter_cols: Vec<&String> = entity
            .columns
            .iter()
            .skip(1)
            .filter(|col| {
                if numeric_cols.contains(col) && !is_visual_status_column(col, entity) {
                    return false;
                }
                let unique: BTreeSet<&str> = entity
                    .records
                    .iter()
                    .filter_map(|r| r.field_value(col))
                    .collect();
                unique.len() >= 2
            })
            .collect();

        if let (Some(num_col), Some(filter_col)) = (numeric_cols.first(), filter_cols.first()) {
            let global_min = entity
                .records
                .iter()
                .filter_map(|r| r.field_value(num_col).and_then(parse_numeric))
                .fold(f64::INFINITY, f64::min);

            let distinct_filters: Vec<String> = {
                let mut set = BTreeSet::new();
                for r in &entity.records {
                    if let Some(v) = r.field_value(filter_col) {
                        set.insert(v.to_string());
                    }
                }
                set.into_iter().collect()
            };

            let chosen_filter = distinct_filters
                .iter()
                .find(|fv| {
                    let filtered_min = entity
                        .records
                        .iter()
                        .filter(|r| r.field_value(filter_col) == Some(fv.as_str()))
                        .filter_map(|r| r.field_value(num_col).and_then(parse_numeric))
                        .fold(f64::INFINITY, f64::min);
                    filtered_min.is_finite() && (filtered_min - global_min).abs() > 1e-9
                })
                .or_else(|| distinct_filters.first())
                .cloned();

            if let Some(filter_value) = chosen_filter {
                queries.push(SemanticQuery::FilteredMin {
                    entity: entity.id.clone(),
                    target_column: (*num_col).clone(),
                    filter_column: (*filter_col).clone(),
                    filter_value: filter_value.clone(),
                });
                queries.push(SemanticQuery::FilteredCount {
                    entity: entity.id.clone(),
                    filter_column: (*filter_col).clone(),
                    filter_value,
                });
            }
        }
    }

    for component in &graph.components {
        if component.scenarios.len() >= 2 {
            queries.push(SemanticQuery::ActiveScenarioState {
                component: component.key.clone(),
            });
        }
    }
    queries
}

fn split_kv(segment: &str, full_spec: &str) -> Result<(String, String), Diagnostic> {
    let (k, v) = segment.split_once('=').ok_or_else(|| {
        Diagnostic::error(
            "web.semantic.query_invalid",
            format!(
                "invalid query filter/key clause {segment:?} in {full_spec:?}; expected <column>=<value>"
            ),
        )
    })?;
    let k = k.trim();
    let v = v.trim();
    if k.is_empty() || v.is_empty() {
        return Err(Diagnostic::error(
            "web.semantic.query_invalid",
            format!("empty column or value in {segment:?} (query {full_spec:?})"),
        ));
    }
    Ok((k.to_string(), v.to_string()))
}

/// Parse one deterministic `--query` specification.
pub fn parse_query(spec: &str) -> Result<SemanticQuery, Diagnostic> {
    let trimmed = spec.trim();
    let usage = "supported forms: lookup:<entity>:<key_col>=<key_val>:<target_col> | min:<entity>:<target_col>:where:<filter_col>=<filter_val> | max:<entity>:<target_col>:where:<filter_col>=<filter_val> | count:<entity>:where:<filter_col>=<filter_val> | scenario:<component>";

    if let Some(rest) = trimmed.strip_prefix("lookup:") {
        let parts: Vec<&str> = rest.splitn(3, ':').collect();
        if parts.len() != 3 || parts[0].trim().is_empty() || parts[2].trim().is_empty() {
            return Err(Diagnostic::error(
                "web.semantic.query_invalid",
                format!("invalid lookup query {trimmed:?}; {usage}"),
            ));
        }
        let (key_column, key_value) = split_kv(parts[1], trimmed)?;
        return Ok(SemanticQuery::EntityFieldLookup {
            entity: parts[0].trim().to_string(),
            key_column,
            key_value,
            target_column: parts[2].trim().to_string(),
        });
    }
    if let Some(rest) = trimmed.strip_prefix("min:") {
        let (head, where_part) = rest.split_once(":where:").ok_or_else(|| {
            Diagnostic::error(
                "web.semantic.query_invalid",
                format!("invalid min query {trimmed:?}; missing ':where:'. {usage}"),
            )
        })?;
        let (entity, target_column) = head.split_once(':').ok_or_else(|| {
            Diagnostic::error(
                "web.semantic.query_invalid",
                format!("invalid min query {trimmed:?}; expected min:<entity>:<target_col>:where:<col>=<val>"),
            )
        })?;
        if entity.trim().is_empty() || target_column.trim().is_empty() {
            return Err(Diagnostic::error(
                "web.semantic.query_invalid",
                format!("empty entity or target column in query {trimmed:?}"),
            ));
        }
        let (filter_column, filter_value) = split_kv(where_part, trimmed)?;
        return Ok(SemanticQuery::FilteredMin {
            entity: entity.trim().to_string(),
            target_column: target_column.trim().to_string(),
            filter_column,
            filter_value,
        });
    }
    if let Some(rest) = trimmed.strip_prefix("max:") {
        let (head, where_part) = rest.split_once(":where:").ok_or_else(|| {
            Diagnostic::error(
                "web.semantic.query_invalid",
                format!("invalid max query {trimmed:?}; missing ':where:'. {usage}"),
            )
        })?;
        let (entity, target_column) = head.split_once(':').ok_or_else(|| {
            Diagnostic::error(
                "web.semantic.query_invalid",
                format!("invalid max query {trimmed:?}; expected max:<entity>:<target_col>:where:<col>=<val>"),
            )
        })?;
        if entity.trim().is_empty() || target_column.trim().is_empty() {
            return Err(Diagnostic::error(
                "web.semantic.query_invalid",
                format!("empty entity or target column in query {trimmed:?}"),
            ));
        }
        let (filter_column, filter_value) = split_kv(where_part, trimmed)?;
        return Ok(SemanticQuery::FilteredMax {
            entity: entity.trim().to_string(),
            target_column: target_column.trim().to_string(),
            filter_column,
            filter_value,
        });
    }
    if let Some(rest) = trimmed.strip_prefix("count:") {
        let (entity, where_part) = rest.split_once(":where:").ok_or_else(|| {
            Diagnostic::error(
                "web.semantic.query_invalid",
                format!("invalid count query {trimmed:?}; missing ':where:'. {usage}"),
            )
        })?;
        if entity.trim().is_empty() {
            return Err(Diagnostic::error(
                "web.semantic.query_invalid",
                format!("empty entity in query {trimmed:?}"),
            ));
        }
        let (filter_column, filter_value) = split_kv(where_part, trimmed)?;
        return Ok(SemanticQuery::FilteredCount {
            entity: entity.trim().to_string(),
            filter_column,
            filter_value,
        });
    }
    if let Some(rest) = trimmed.strip_prefix("scenario:") {
        let component = rest.trim();
        if component.is_empty() {
            return Err(Diagnostic::error(
                "web.semantic.query_invalid",
                format!("empty component in scenario query {trimmed:?}; {usage}"),
            ));
        }
        return Ok(SemanticQuery::ActiveScenarioState {
            component: component.to_string(),
        });
    }
    Err(Diagnostic::error(
        "web.semantic.query_invalid",
        format!("unrecognized query {trimmed:?}; {usage}"),
    ))
}

/// Parse an `--extractor` option; `"all"` maps to `Ok(None)`.
pub fn parse_extractor(name: &str) -> Result<Option<ExtractorKind>, Diagnostic> {
    match name.trim() {
        "all" => Ok(None),
        "column_flattened" => Ok(Some(ExtractorKind::ColumnFlattened)),
        "css_stripped" => Ok(Some(ExtractorKind::CssStripped)),
        "naive_html_strip" => Ok(Some(ExtractorKind::NaiveHtmlStrip)),
        "html_to_markdown" => Ok(Some(ExtractorKind::HtmlToMarkdown)),
        "semantic_dom" => Ok(Some(ExtractorKind::SemanticDom)),
        "preserved_projection" => Ok(Some(ExtractorKind::PreservedProjection)),
        other => Err(Diagnostic::error(
            "web.semantic.query_invalid",
            format!(
                "unknown extractor {other:?}; expected all|column_flattened|css_stripped|naive_html_strip|html_to_markdown|semantic_dom|preserved_projection"
            ),
        )),
    }
}

fn resolve_entity<'a>(
    graph: &'a SemanticGraph,
    selector: &str,
) -> Result<&'a SemanticEntity, LoadError> {
    if let Some(exact) = graph.entities.iter().find(|e| e.id == selector) {
        return Ok(exact);
    }
    let matches: Vec<&SemanticEntity> = graph
        .entities
        .iter()
        .filter(|e| {
            e.name == selector
                || e.provenance.anchor == selector
                || e.component_key == selector
                || e.component_key.ends_with(&format!("#{selector}"))
        })
        .collect();
    match matches.len() {
        1 => Ok(matches[0]),
        0 => {
            let candidates: Vec<String> = graph
                .entities
                .iter()
                .map(|e| format!("{} (name={})", e.id, e.name))
                .collect();
            let hint = if candidates.is_empty() {
                "no structured table entities found in this design".to_string()
            } else {
                format!("available entities: {}", candidates.join(", "))
            };
            Err(LoadError::Design(vec![Diagnostic::error(
                "web.semantic.query_invalid",
                format!("unknown semantic entity {selector:?}; {hint}"),
            )]))
        }
        _ => {
            let ids: Vec<&str> = matches.iter().map(|e| e.id.as_str()).collect();
            Err(LoadError::Design(vec![Diagnostic::error(
                "web.semantic.query_invalid",
                format!(
                    "ambiguous semantic entity {selector:?}; use an exact id from: {}",
                    ids.join(", ")
                ),
            )]))
        }
    }
}

fn resolve_component<'a>(
    graph: &'a SemanticGraph,
    selector: &str,
) -> Result<&'a SemanticComponent, LoadError> {
    if let Some(exact) = graph.components.iter().find(|c| c.key == selector) {
        return Ok(exact);
    }
    let matches: Vec<&SemanticComponent> = graph
        .components
        .iter()
        .filter(|c| c.provenance.anchor == selector || c.key.ends_with(&format!("#{selector}")))
        .collect();
    match matches.len() {
        1 => Ok(matches[0]),
        0 => {
            let candidates: Vec<&str> = graph.components.iter().map(|c| c.key.as_str()).collect();
            Err(LoadError::Design(vec![Diagnostic::error(
                "web.semantic.query_invalid",
                format!(
                    "unknown component {selector:?}; available components: {}",
                    candidates.join(", ")
                ),
            )]))
        }
        _ => {
            let keys: Vec<&str> = matches.iter().map(|c| c.key.as_str()).collect();
            Err(LoadError::Design(vec![Diagnostic::error(
                "web.semantic.query_invalid",
                format!(
                    "ambiguous component {selector:?}; use an exact key from: {}",
                    keys.join(", ")
                ),
            )]))
        }
    }
}

fn ensure_column(entity: &SemanticEntity, column: &str) -> Result<(), LoadError> {
    if entity.columns.iter().any(|c| c == column) {
        Ok(())
    } else {
        Err(LoadError::Design(vec![Diagnostic::error(
            "web.semantic.query_invalid",
            format!(
                "entity {:?} has no column {:?}; available columns: {}",
                entity.id,
                column,
                entity.columns.join(", ")
            ),
        )
        .at(
            entity.provenance.path.clone(),
            Some((entity.provenance.span.start, entity.provenance.span.end)),
        )]))
    }
}

fn eval_entity_query(entity: &SemanticEntity, query: &SemanticQuery) -> Option<String> {
    match query {
        SemanticQuery::EntityFieldLookup {
            key_column,
            key_value,
            target_column,
            ..
        } => entity
            .records
            .iter()
            .find(|r| r.field_value(key_column) == Some(key_value.as_str()))
            .and_then(|r| r.field_value(target_column).map(ToString::to_string)),
        SemanticQuery::FilteredMin {
            target_column,
            filter_column,
            filter_value,
            ..
        } => {
            let val = entity
                .records
                .iter()
                .filter(|r| r.field_value(filter_column) == Some(filter_value.as_str()))
                .filter_map(|r| r.field_value(target_column).and_then(parse_numeric))
                .reduce(f64::min)?;
            Some(format_number(val))
        }
        SemanticQuery::FilteredMax {
            target_column,
            filter_column,
            filter_value,
            ..
        } => {
            let val = entity
                .records
                .iter()
                .filter(|r| r.field_value(filter_column) == Some(filter_value.as_str()))
                .filter_map(|r| r.field_value(target_column).and_then(parse_numeric))
                .reduce(f64::max)?;
            Some(format_number(val))
        }
        SemanticQuery::FilteredCount {
            filter_column,
            filter_value,
            ..
        } => {
            let count = entity
                .records
                .iter()
                .filter(|r| r.field_value(filter_column) == Some(filter_value.as_str()))
                .count();
            Some(count.to_string())
        }
        SemanticQuery::ActiveScenarioState { .. } => None,
    }
}

struct EntityPerturbation {
    perturbed: SemanticEntity,
    changed_fact: String,
    answer_before: String,
    answer_after: String,
}

fn perturb_entity(entity: &SemanticEntity, query: &SemanticQuery) -> Option<EntityPerturbation> {
    let before = eval_entity_query(entity, query)?;
    match query {
        SemanticQuery::FilteredMin {
            filter_column,
            filter_value,
            ..
        }
        | SemanticQuery::FilteredMax {
            filter_column,
            filter_value,
            ..
        }
        | SemanticQuery::FilteredCount {
            filter_column,
            filter_value,
            ..
        } => {
            let n = entity.records.len();
            for i in 0..n {
                for j in (i + 1)..n {
                    let vi = entity.records[i].field_value(filter_column)?.to_string();
                    let vj = entity.records[j].field_value(filter_column)?.to_string();
                    if vi == vj {
                        continue;
                    }
                    let mut candidate = entity.clone();
                    candidate.records[i].set_field_value(filter_column, vj.clone());
                    candidate.records[j].set_field_value(filter_column, vi.clone());
                    if let Some(after) = eval_entity_query(&candidate, query) {
                        if after != before {
                            let changed_fact = format!(
                                "{}[{}].{} ({} -> {}) <-> {}[{}].{} ({} -> {})",
                                entity.name,
                                entity.records[i].record_key,
                                filter_column,
                                vi,
                                vj,
                                entity.name,
                                entity.records[j].record_key,
                                filter_column,
                                vj,
                                vi
                            );
                            return Some(EntityPerturbation {
                                perturbed: candidate,
                                changed_fact,
                                answer_before: before,
                                answer_after: after,
                            });
                        }
                    }
                }
            }
            let alt_value = entity
                .records
                .iter()
                .filter_map(|r| r.field_value(filter_column))
                .find(|v| *v != filter_value.as_str())
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("not:{filter_value}"));
            for i in 0..n {
                let vi = entity.records[i].field_value(filter_column)?.to_string();
                let new_val = if vi == *filter_value {
                    alt_value.clone()
                } else {
                    filter_value.clone()
                };
                let mut candidate = entity.clone();
                candidate.records[i].set_field_value(filter_column, new_val.clone());
                if let Some(after) = eval_entity_query(&candidate, query) {
                    if after != before {
                        let changed_fact = format!(
                            "{}[{}].{} ({} -> {})",
                            entity.name, entity.records[i].record_key, filter_column, vi, new_val
                        );
                        return Some(EntityPerturbation {
                            perturbed: candidate,
                            changed_fact,
                            answer_before: before,
                            answer_after: after,
                        });
                    }
                }
            }
            None
        }
        SemanticQuery::EntityFieldLookup {
            key_column,
            key_value,
            target_column,
            ..
        } => {
            let target_idx = entity
                .records
                .iter()
                .position(|r| r.field_value(key_column) == Some(key_value.as_str()))?;
            let vi = entity.records[target_idx]
                .field_value(target_column)?
                .to_string();
            for j in 0..entity.records.len() {
                if j == target_idx {
                    continue;
                }
                let vj = entity.records[j].field_value(target_column)?.to_string();
                if vi == vj {
                    continue;
                }
                let mut candidate = entity.clone();
                candidate.records[target_idx].set_field_value(target_column, vj.clone());
                candidate.records[j].set_field_value(target_column, vi.clone());
                if let Some(after) = eval_entity_query(&candidate, query) {
                    if after != before {
                        let changed_fact = format!(
                            "{}[{}].{} ({} -> {}) <-> {}[{}].{} ({} -> {})",
                            entity.name,
                            entity.records[target_idx].record_key,
                            target_column,
                            vi,
                            vj,
                            entity.name,
                            entity.records[j].record_key,
                            target_column,
                            vj,
                            vi
                        );
                        return Some(EntityPerturbation {
                            perturbed: candidate,
                            changed_fact,
                            answer_before: before,
                            answer_after: after,
                        });
                    }
                }
            }
            None
        }
        SemanticQuery::ActiveScenarioState { .. } => None,
    }
}

// ---------------------------------------------------------------------------
// Bounded deterministic HTML rendering & scanning (zero external crates)
// ---------------------------------------------------------------------------

fn render_entity_semantic_html(entity: &SemanticEntity) -> String {
    let mut out = format!(
        "<table class=\"semantic-table\" data-entity=\"{}\" data-source=\"{}\" data-anchor=\"{}\" itemscope itemtype=\"https://schema.org/Dataset\"><thead><tr>",
        html_escape(&entity.name),
        html_escape(&entity.provenance.path),
        html_escape(&entity.provenance.anchor)
    );
    for col in &entity.columns {
        out.push_str(&format!("<th scope=\"col\">{}</th>", html_escape(col)));
    }
    out.push_str("</tr></thead><tbody>");
    for rec in &entity.records {
        out.push_str(&format!(
            "<tr data-record-key=\"{}\" itemscope itemtype=\"https://schema.org/Thing\">",
            html_escape(&rec.record_key)
        ));
        for field in &rec.fields {
            out.push_str(&format!(
                "<td data-field=\"{}\" itemprop=\"{}\">{}</td>",
                html_escape(&field.name),
                html_escape(&field.name),
                html_escape(&field.value)
            ));
        }
        out.push_str("</tr>");
    }
    out.push_str("</tbody></table>");
    out
}

fn render_entity_card_html(entity: &SemanticEntity) -> String {
    // Simulates a non-table CSS column-card layout where field tokens exist in
    // separate `<div>` groups without row/record DOM binding.
    let mut out = String::from("<div class=\"card-grid\">");
    for col in &entity.columns {
        let mut vals: Vec<&str> = entity
            .records
            .iter()
            .filter_map(|r| r.field_value(col))
            .collect();
        vals.sort_unstable();
        out.push_str(&format!("<div class=\"col\"><h4>{}</h4>", html_escape(col)));
        for val in vals {
            out.push_str(&format!("<span>{}</span>", html_escape(val)));
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    out
}

fn render_scenario_html(component: &SemanticComponent, active_state: &str) -> String {
    let mut out = format!(
        "<div class=\"scenario\" data-scenario data-component=\"{}\" data-current-state=\"{}\">",
        html_escape(&component.key),
        html_escape(active_state)
    );
    for s in &component.scenarios {
        let hidden = if s.state == active_state {
            ""
        } else {
            " hidden"
        };
        out.push_str(&format!(
            "<div class=\"scenario-panel{hidden}\" data-scenario-panel=\"{}\">{}</div>",
            html_escape(&s.state),
            html_escape(&s.content_anchor)
        ));
    }
    out.push_str("</div>");
    out
}

fn strip_html_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => in_tag = false,
            other if !in_tag => out.push(other),
            _ => {}
        }
    }
    html_unescape(&out.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn html_to_markdown_extract(html: &str) -> String {
    // Converts `<table ...>` rows to pipe-delimited Markdown lines, and strips
    // non-table `<div>`/`<span>` wrappers (ignoring `.hidden` classes) into text.
    if html.contains("<table") {
        let mut lines = Vec::new();
        for segment in html.split("<tr").skip(1) {
            let mut cells = Vec::new();
            let row_body = segment.split("</tr>").next().unwrap_or(segment);
            for part in row_body.split("<t").skip(1) {
                if part.starts_with('h') || part.starts_with('d') {
                    if let Some((_, rest)) = part.split_once('>') {
                        let cell_text = rest.split("</t").next().unwrap_or(rest).trim();
                        cells.push(html_unescape(cell_text));
                    }
                }
            }
            if !cells.is_empty() {
                lines.push(format!("| {} |", cells.join(" | ")));
            }
        }
        return lines.join("\n");
    }
    strip_html_tags(html)
}

fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(html_unescape(&rest[..end]))
}

fn parse_semantic_dom_html(html: &str) -> String {
    let mut parts = Vec::new();
    if let Some(table_idx) = html.find("<table") {
        let tag_end = html[table_idx..]
            .find('>')
            .map(|i| table_idx + i + 1)
            .unwrap_or(html.len());
        let open_tag = &html[table_idx..tag_end];
        let entity = extract_attr(open_tag, "data-entity").unwrap_or_default();
        parts.push(format!("entity={entity}"));
        for segment in html[tag_end..].split("<tr").skip(1) {
            let Some((row_open, row_rest)) = segment.split_once('>') else {
                continue;
            };
            let record_key = extract_attr(row_open, "data-record-key").unwrap_or_default();
            let row_body = row_rest.split("</tr>").next().unwrap_or(row_rest);
            let mut fields = Vec::new();
            for cell_seg in row_body.split("<td").skip(1) {
                let Some((cell_open, cell_rest)) = cell_seg.split_once('>') else {
                    continue;
                };
                let field_name = extract_attr(cell_open, "data-field").unwrap_or_default();
                let value = html_unescape(cell_rest.split("</td>").next().unwrap_or("").trim());
                fields.push(format!("{field_name}={value}"));
            }
            if !fields.is_empty() {
                parts.push(format!("row[{record_key}]:{}", fields.join(",")));
            }
        }
        return parts.join("\n");
    }
    if let Some(div_idx) = html.find("<div") {
        if let Some(end_rel) = html[div_idx..].find('>') {
            let open_tag = &html[div_idx..div_idx + end_rel + 1];
            let comp = extract_attr(open_tag, "data-component").unwrap_or_default();
            let state = extract_attr(open_tag, "data-current-state").unwrap_or_default();
            return format!("component={comp};active_state={state}");
        }
    }
    strip_html_tags(html)
}

fn extract_entity_view(entity: &SemanticEntity, extractor: ExtractorKind) -> String {
    match extractor {
        ExtractorKind::ColumnFlattened => {
            let mut out = Vec::new();
            for col in &entity.columns {
                let mut vals: Vec<&str> = entity
                    .records
                    .iter()
                    .filter_map(|r| r.field_value(col))
                    .collect();
                vals.sort_unstable();
                out.push(format!("{col}: {}", vals.join(" | ")));
            }
            out.join("\n")
        }
        ExtractorKind::CssStripped => {
            let mut rows = Vec::new();
            for rec in &entity.records {
                let fields: Vec<String> = rec
                    .fields
                    .iter()
                    .filter(|f| !is_visual_status_column(&f.name, entity))
                    .map(|f| format!("{}={}", f.name, f.value))
                    .collect();
                rows.push(fields.join(", "));
            }
            rows.join("\n")
        }
        ExtractorKind::NaiveHtmlStrip => strip_html_tags(&render_entity_card_html(entity)),
        ExtractorKind::HtmlToMarkdown => {
            html_to_markdown_extract(&render_entity_semantic_html(entity))
        }
        ExtractorKind::SemanticDom => parse_semantic_dom_html(&render_entity_semantic_html(entity)),
        ExtractorKind::PreservedProjection => {
            let mut out = Vec::new();
            for rec in &entity.records {
                let kv: Vec<String> = rec
                    .fields
                    .iter()
                    .map(|f| format!("{}={}", f.name, f.value))
                    .collect();
                out.push(format!(
                    "{}[{}]: {}",
                    entity.id,
                    rec.record_key,
                    kv.join(", ")
                ));
            }
            out.join("\n")
        }
    }
}

fn extract_scenario_view(
    component: &SemanticComponent,
    active_state: &str,
    extractor: ExtractorKind,
) -> String {
    match extractor {
        ExtractorKind::ColumnFlattened => {
            let mut states: Vec<&str> = component
                .scenarios
                .iter()
                .map(|s| s.state.as_str())
                .collect();
            states.sort_unstable();
            format!("states: {}", states.join(" | "))
        }
        ExtractorKind::CssStripped => component
            .scenarios
            .iter()
            .map(|s| format!("panel:{}({})", s.state, s.content_anchor))
            .collect::<Vec<_>>()
            .join("\n"),
        ExtractorKind::NaiveHtmlStrip => {
            strip_html_tags(&render_scenario_html(component, active_state))
        }
        ExtractorKind::HtmlToMarkdown => {
            html_to_markdown_extract(&render_scenario_html(component, active_state))
        }
        ExtractorKind::SemanticDom => {
            parse_semantic_dom_html(&render_scenario_html(component, active_state))
        }
        ExtractorKind::PreservedProjection => {
            format!("{}#active_state={active_state}", component.key)
        }
    }
}

fn classify_loss(
    extractor: ExtractorKind,
    query: &SemanticQuery,
    is_scenario: bool,
) -> (LossKind, &'static str, &'static str, String) {
    if is_scenario {
        return (
            LossKind::UnrecoverableStateCollision,
            "web.semantic.unrecoverable_state",
            "scenario active-state distinction stripped from extracted representation (all panels appear identical)",
            "use semantic DOM (`data-current-state`) or `preserved_projection` (`--emit-semantic` / `--semantic-format`)".to_string(),
        );
    }
    match extractor {
        ExtractorKind::ColumnFlattened | ExtractorKind::NaiveHtmlStrip => (
            LossKind::BrokenFieldAssociation,
            "web.semantic.association_lost",
            "row-to-field binding destroyed by layout flattening/tag stripping; values remain but record attribution is unrecoverable",
            "preserve structured table rows with `data-record-key` and `data-field`, or consume `--emit-semantic`".to_string(),
        ),
        ExtractorKind::CssStripped => (
            LossKind::MissingFact,
            "web.semantic.fact_missing",
            "status/availability attribute treated as CSS/icon-only encoding and stripped from extracted representation",
            "emit explicit text field values and retain structured table/entity bindings rather than CSS-only indicators".to_string(),
        ),
        _ => match query {
            SemanticQuery::EntityFieldLookup { .. } => (
                LossKind::BrokenFieldAssociation,
                "web.semantic.association_lost",
                "record-field attribution lost during extraction",
                "use `semantic_dom` or `preserved_projection`".to_string(),
            ),
            _ => (
                LossKind::UnrecoverableStateCollision,
                "web.semantic.unrecoverable_state",
                "distinct application states collapse to identical extracted output",
                "use `semantic_dom` or `preserved_projection`".to_string(),
            ),
        },
    }
}

fn validate_queries(graph: &SemanticGraph, queries: &[SemanticQuery]) -> Result<(), LoadError> {
    for query in queries {
        match query {
            SemanticQuery::EntityFieldLookup {
                entity,
                key_column,
                target_column,
                ..
            } => {
                let ent = resolve_entity(graph, entity)?;
                ensure_column(ent, key_column)?;
                ensure_column(ent, target_column)?;
            }
            SemanticQuery::FilteredMin {
                entity,
                target_column,
                filter_column,
                ..
            }
            | SemanticQuery::FilteredMax {
                entity,
                target_column,
                filter_column,
                ..
            } => {
                let ent = resolve_entity(graph, entity)?;
                ensure_column(ent, target_column)?;
                ensure_column(ent, filter_column)?;
            }
            SemanticQuery::FilteredCount {
                entity,
                filter_column,
                ..
            } => {
                let ent = resolve_entity(graph, entity)?;
                ensure_column(ent, filter_column)?;
            }
            SemanticQuery::ActiveScenarioState { component } => {
                let _ = resolve_component(graph, component)?;
            }
        }
    }
    Ok(())
}

/// Run counterfactual semantic recoverability auditing across all 6 extractors.
pub fn audit_recoverability(
    design: &Design,
    queries: &[SemanticQuery],
) -> Result<RecoverabilityReport, LoadError> {
    let graph = extract_semantics(design);
    let metrics = compute_metrics(&graph);
    let active_queries = if queries.is_empty() {
        derive_default_queries(&graph)
    } else {
        queries.to_vec()
    };
    validate_queries(&graph, &active_queries)?;

    let mut summaries: BTreeMap<ExtractorKind, ExtractorSummary> = ExtractorKind::ALL
        .into_iter()
        .map(|ext| {
            (
                ext,
                ExtractorSummary {
                    extractor: ext,
                    total_checks: 0,
                    recoverable: 0,
                    unrecoverable: 0,
                    not_distinguishable: 0,
                },
            )
        })
        .collect();
    let mut findings = Vec::new();
    let mut counterfactual_pairs = Vec::new();
    let mut queries_evaluated = Vec::new();

    for query in &active_queries {
        let query_str = query.to_string();
        queries_evaluated.push(query_str.clone());
        match query {
            SemanticQuery::ActiveScenarioState { component } => {
                let comp = resolve_component(&graph, component)?;
                if comp.scenarios.len() < 2 {
                    for ext in ExtractorKind::ALL {
                        let s = summaries.get_mut(&ext).expect("summary");
                        s.total_checks += 1;
                        s.not_distinguishable += 1;
                    }
                    continue;
                }
                let initial = comp
                    .scenarios
                    .iter()
                    .find(|s| s.initial)
                    .unwrap_or(&comp.scenarios[0]);
                let other = comp
                    .scenarios
                    .iter()
                    .find(|s| s.state != initial.state)
                    .expect("at least 2 scenarios");
                let changed_fact = format!(
                    "scenario.active_state ({} -> {})",
                    initial.state, other.state
                );
                let mut matrix = BTreeMap::new();
                for ext in ExtractorKind::ALL {
                    let s = summaries.get_mut(&ext).expect("summary");
                    s.total_checks += 1;
                    let view1 = extract_scenario_view(comp, &initial.state, ext);
                    let view2 = extract_scenario_view(comp, &other.state, ext);
                    let recoverable = view1 != view2;
                    matrix.insert(ext.as_str().to_string(), recoverable);
                    if !recoverable {
                        s.unrecoverable += 1;
                        let (kind, code, lost, guidance) = classify_loss(ext, query, true);
                        findings.push(SemanticLossFinding {
                            code: code.to_string(),
                            kind,
                            extractor: ext,
                            query: query_str.clone(),
                            resource: comp.key.clone(),
                            changed_fact: changed_fact.clone(),
                            answer_before: initial.state.clone(),
                            answer_after: other.state.clone(),
                            html_rendering_changed: true,
                            extracted_changed: false,
                            lost_information: lost.to_string(),
                            provenance: comp.provenance.clone(),
                            applicability: Applicability::Exact,
                            guidance,
                        });
                    } else {
                        s.recoverable += 1;
                    }
                }
                counterfactual_pairs.push(CounterfactualCase {
                    query: query_str,
                    resource: comp.key.clone(),
                    changed_fact,
                    answer_s1: initial.state.clone(),
                    answer_s2: other.state.clone(),
                    recoverable_by_extractor: matrix,
                });
            }
            SemanticQuery::EntityFieldLookup { entity, .. }
            | SemanticQuery::FilteredMin { entity, .. }
            | SemanticQuery::FilteredMax { entity, .. }
            | SemanticQuery::FilteredCount { entity, .. } => {
                let ent = resolve_entity(&graph, entity)?;
                let Some(pert) = perturb_entity(ent, query) else {
                    for ext in ExtractorKind::ALL {
                        let s = summaries.get_mut(&ext).expect("summary");
                        s.total_checks += 1;
                        s.not_distinguishable += 1;
                    }
                    continue;
                };
                let mut matrix = BTreeMap::new();
                for ext in ExtractorKind::ALL {
                    let s = summaries.get_mut(&ext).expect("summary");
                    s.total_checks += 1;
                    let view1 = extract_entity_view(ent, ext);
                    let view2 = extract_entity_view(&pert.perturbed, ext);
                    let recoverable = view1 != view2;
                    matrix.insert(ext.as_str().to_string(), recoverable);
                    if !recoverable {
                        s.unrecoverable += 1;
                        let (kind, code, lost, guidance) = classify_loss(ext, query, false);
                        findings.push(SemanticLossFinding {
                            code: code.to_string(),
                            kind,
                            extractor: ext,
                            query: query_str.clone(),
                            resource: ent.id.clone(),
                            changed_fact: pert.changed_fact.clone(),
                            answer_before: pert.answer_before.clone(),
                            answer_after: pert.answer_after.clone(),
                            html_rendering_changed: true,
                            extracted_changed: false,
                            lost_information: lost.to_string(),
                            provenance: ent.provenance.clone(),
                            applicability: Applicability::Exact,
                            guidance,
                        });
                    } else {
                        s.recoverable += 1;
                    }
                }
                counterfactual_pairs.push(CounterfactualCase {
                    query: query_str,
                    resource: ent.id.clone(),
                    changed_fact: pert.changed_fact,
                    answer_s1: pert.answer_before,
                    answer_s2: pert.answer_after,
                    recoverable_by_extractor: matrix,
                });
            }
        }
    }

    let ordered_summaries = ExtractorKind::ALL
        .into_iter()
        .map(|ext| summaries.remove(&ext).expect("summary"))
        .collect();

    Ok(RecoverabilityReport {
        schema: RECOVERABILITY_REPORT_SCHEMA.to_string(),
        design_id: graph.design_id,
        root: graph.root,
        queries_evaluated,
        metrics,
        summaries: ordered_summaries,
        counterfactual_pairs,
        findings,
        unverifiable_regions: graph.unverifiable_regions,
    })
}

fn count_facts(entities: &[SemanticEntity], components: &[SemanticComponent]) -> usize {
    let entity_facts: usize = entities
        .iter()
        .map(|e| e.records.iter().map(|r| r.fields.len()).sum::<usize>())
        .sum();
    let scenario_facts: usize = components.iter().map(|c| c.scenarios.len()).sum();
    entity_facts + scenario_facts
}

struct ProjectionView<'a> {
    design_id: &'a str,
    root: &'a str,
    scope_mode: &'a str,
    scope_completeness: &'a str,
    declared_queries: &'a [String],
    recoverability_verified: bool,
    ablations: &'a AblationConfig,
    components: &'a [SemanticComponent],
    entities: &'a [SemanticEntity],
    unverifiable: &'a [UnverifiableRegion],
    cost: Option<&'a CostMetrics>,
}

fn build_projection_markdown(view: &ProjectionView<'_>) -> String {
    let mut out = String::new();
    out.push_str("# Semantic Projection\n\n");
    out.push_str(&format!("- schema: `{SEMANTIC_PROJECTION_SCHEMA}`\n"));
    out.push_str(&format!("- design_id: `{}`\n", view.design_id));
    out.push_str(&format!("- root: `{}`\n", view.root));
    out.push_str(&format!("- scope_mode: `{}`\n", view.scope_mode));
    out.push_str(&format!(
        "- scope_completeness: `{}`\n",
        view.scope_completeness
    ));
    out.push_str(&format!(
        "- recoverability_verified: `{}`\n",
        view.recoverability_verified
    ));
    if view.ablations.any() {
        out.push_str(&format!(
            "- ablations: no_provenance={} no_entity_binding={} no_scoping={} no_unverifiable_markers={}\n",
            view.ablations.no_provenance,
            view.ablations.no_entity_binding,
            view.ablations.no_scoping,
            view.ablations.no_unverifiable_markers
        ));
    }
    if !view.declared_queries.is_empty() {
        out.push_str("- declared_queries:\n");
        for q in view.declared_queries {
            out.push_str(&format!("  - `{q}`\n"));
        }
    }
    if let Some(c) = view.cost {
        out.push_str(&format!(
            "- cost: source_bytes={} full_bytes={} projected_bytes={} reduction={}% est_tokens={}/{} retained_facts={} pruned_facts={} extra_decls={}\n",
            c.source_bytes,
            c.full_bytes,
            c.projected_bytes,
            c.byte_reduction_percent,
            c.estimated_projected_tokens,
            c.estimated_full_tokens,
            c.retained_facts,
            c.pruned_facts,
            c.extra_semantic_declarations
        ));
    }

    out.push_str("\n## Entities\n\n");
    if view.entities.is_empty() {
        out.push_str("- (none)\n");
    }
    for entity in view.entities {
        out.push_str(&format!("### `{}` ({})\n\n", entity.id, entity.name));
        if !view.ablations.no_provenance {
            out.push_str(&format!(
                "- source: `{}#{}` (sha256:`{}` span:`{}..{}`)\n",
                entity.provenance.path,
                entity.provenance.anchor,
                entity.provenance.source_digest,
                entity.provenance.span.start,
                entity.provenance.span.end
            ));
        }
        if let Some(state) = &entity.scenario_state {
            out.push_str(&format!("- scenario_state: `{state}`\n"));
        }
        if view.ablations.no_entity_binding {
            // Ablation: flatten values by column, discarding record-key binding.
            out.push_str("- binding: `ablated`\n\n");
            for col in &entity.columns {
                let mut vals: Vec<&str> = entity
                    .records
                    .iter()
                    .filter_map(|r| r.field_value(col))
                    .collect();
                vals.sort_unstable();
                out.push_str(&format!("- {col}: {}\n", vals.join(" | ")));
            }
            out.push('\n');
        } else {
            out.push_str(&format!("- key_column: `{}`\n\n", entity.key_column));
            for rec in &entity.records {
                out.push_str(&format!("#### Record `{}`\n", rec.record_key));
                for field in &rec.fields {
                    out.push_str(&format!("- {}: {}\n", field.name, field.value));
                }
                out.push('\n');
            }
        }
    }

    out.push_str("## Components & Scenarios\n\n");
    for comp in view.components {
        out.push_str(&format!("### `{}`\n", comp.key));
        if !view.ablations.no_provenance {
            out.push_str(&format!(
                "- source: `{}#{}` (sha256:`{}`)\n",
                comp.provenance.path, comp.provenance.anchor, comp.provenance.source_digest
            ));
        }
        if !comp.scenarios.is_empty() {
            out.push_str("- scenarios:\n");
            for s in &comp.scenarios {
                let mark = if s.initial { " (initial)" } else { "" };
                out.push_str(&format!(
                    "  - `{}`{mark} -> `{}`\n",
                    s.state, s.content_anchor
                ));
            }
        }
        if !comp.transitions.is_empty() {
            out.push_str("- transitions:\n");
            for (cur, ev, next) in &comp.transitions {
                out.push_str(&format!("  - `{cur}` --{ev}--> `{next}`\n"));
            }
        }
        out.push('\n');
    }

    if !view.ablations.no_unverifiable_markers && !view.unverifiable.is_empty() {
        out.push_str("## Unverifiable Regions\n\n");
        for region in view.unverifiable {
            if view.ablations.no_provenance {
                out.push_str(&format!(
                    "- [{}]: {} — `{}`\n",
                    region.kind.as_str(),
                    region.reason,
                    region.preview_excerpt.replace('`', "'")
                ));
            } else {
                out.push_str(&format!(
                    "- [{}] `{}#{}` ({}..{}): {} — `{}`\n",
                    region.kind.as_str(),
                    region.provenance.path,
                    region.provenance.anchor,
                    region.provenance.span.start,
                    region.provenance.span.end,
                    region.reason,
                    region.preview_excerpt.replace('`', "'")
                ));
            }
        }
    }

    out
}

fn build_json_ld_value(projection: &SemanticProjection) -> Value {
    let mut nodes = Vec::new();
    for entity in &projection.entities {
        let mut records_val = Vec::new();
        for rec in &entity.records {
            let mut props = Vec::new();
            for field in &rec.fields {
                props.push(json!({
                    "@type": "PropertyValue",
                    "name": field.name,
                    "value": field.value,
                }));
            }
            records_val.push(json!({
                "@type": "Thing",
                "identifier": rec.record_key,
                "additionalProperty": props,
            }));
        }
        let mut node = Map::new();
        node.insert("@type".to_string(), json!("Dataset"));
        node.insert("@id".to_string(), json!(entity.id));
        node.insert("name".to_string(), json!(entity.name));
        node.insert("hasPart".to_string(), Value::Array(records_val));
        if !projection.ablations.no_provenance {
            node.insert(
                "isBasedOn".to_string(),
                json!(format!(
                    "{}#{}@sha256:{}",
                    entity.provenance.path,
                    entity.provenance.anchor,
                    entity.provenance.source_digest
                )),
            );
        }
        nodes.push(Value::Object(node));
    }
    json!({
        "@context": "https://schema.org",
        "identifier": projection.design_id,
        "@graph": nodes,
    })
}

fn build_flat_json_value(projection: &SemanticProjection) -> Value {
    let mut rows = Vec::new();
    for entity in &projection.entities {
        for rec in &entity.records {
            let mut obj = Map::new();
            obj.insert("entity".to_string(), json!(entity.name));
            obj.insert("entity_id".to_string(), json!(entity.id));
            obj.insert("record_key".to_string(), json!(rec.record_key));
            for field in &rec.fields {
                obj.insert(field.name.clone(), json!(field.value));
            }
            rows.push(Value::Object(obj));
        }
    }
    Value::Array(rows)
}

/// Deterministic Schema.org-style JSON-LD baseline (E2).
pub fn semantic_json_ld(projection: &SemanticProjection) -> Result<String, LoadError> {
    serde_json::to_string_pretty(&build_json_ld_value(projection)).map_err(|error| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.serialize",
            format!("cannot serialize JSON-LD baseline: {error}"),
        )])
    })
}

/// Deterministic flat record-array JSON baseline (E2 / NEXT-EVAL style).
pub fn semantic_flat_json(projection: &SemanticProjection) -> Result<String, LoadError> {
    serde_json::to_string_pretty(&build_flat_json_value(projection)).map_err(|error| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.serialize",
            format!("cannot serialize flat JSON baseline: {error}"),
        )])
    })
}

/// Deterministic semantic HTML fragment with Microdata (`itemscope`/`itemprop`)
/// and `data-*` bindings (E2).
pub fn semantic_html_fragment(projection: &SemanticProjection) -> String {
    let mut out = format!(
        "<section data-design-id=\"{}\" data-root=\"{}\">",
        html_escape(&projection.design_id),
        html_escape(&projection.root)
    );
    for entity in &projection.entities {
        out.push_str(&render_entity_semantic_html(entity));
    }
    for comp in &projection.components {
        if !comp.scenarios.is_empty() {
            let active = comp
                .scenarios
                .iter()
                .find(|s| s.initial)
                .unwrap_or(&comp.scenarios[0]);
            out.push_str(&render_scenario_html(comp, &active.state));
        }
    }
    out.push_str("</section>");
    out
}

/// Produce a full or task-scoped, cost-constrained semantic projection.
pub fn project_semantics(
    design: &Design,
    scope: &SemanticScope,
) -> Result<SemanticProjection, LoadError> {
    let graph = extract_semantics(design);
    let source_bytes: usize = design.sources.iter().map(|s| s.source_bytes).sum();
    let source_lines: usize = design.sources.iter().map(|s| s.source_lines).sum();
    let include_markers =
        scope.include_unverifiable_markers && !scope.ablations.no_unverifiable_markers;
    let full_unverifiable = if include_markers {
        graph.unverifiable_regions.clone()
    } else {
        Vec::new()
    };
    let no_ablation = AblationConfig::default();
    let full_md = build_projection_markdown(&ProjectionView {
        design_id: &graph.design_id,
        root: &graph.root,
        scope_mode: "full",
        scope_completeness: "full_structured_model_excluding_unverifiable",
        declared_queries: &[],
        recoverability_verified: true,
        ablations: &no_ablation,
        components: &graph.components,
        entities: &graph.entities,
        unverifiable: &full_unverifiable,
        cost: None,
    });
    let full_bytes = full_md.len();
    let full_facts = count_facts(&graph.entities, &graph.components);

    let effective_scoping = !scope.queries.is_empty() && !scope.ablations.no_scoping;
    let declared_queries: Vec<String> = scope.queries.iter().map(ToString::to_string).collect();

    if !scope.queries.is_empty() {
        validate_queries(&graph, &scope.queries)?;
    }

    let (
        scope_mode,
        scope_completeness,
        components,
        entities,
        unverifiable_regions,
        mut recoverability_verified,
    ) = if !effective_scoping {
        (
            "full".to_string(),
            "full_structured_model_excluding_unverifiable".to_string(),
            graph.components.clone(),
            graph.entities.clone(),
            full_unverifiable,
            true,
        )
    } else {
        let mut needed_cols: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut needed_components: BTreeSet<String> = BTreeSet::new();
        let mut verified = true;

        for query in &scope.queries {
            match query {
                SemanticQuery::EntityFieldLookup {
                    entity,
                    key_column,
                    target_column,
                    ..
                } => {
                    let ent = resolve_entity(&graph, entity)?;
                    let cols = needed_cols.entry(ent.id.clone()).or_default();
                    cols.insert(ent.key_column.clone());
                    cols.insert(key_column.clone());
                    cols.insert(target_column.clone());
                    needed_components.insert(ent.component_key.clone());
                }
                SemanticQuery::FilteredMin {
                    entity,
                    target_column,
                    filter_column,
                    ..
                }
                | SemanticQuery::FilteredMax {
                    entity,
                    target_column,
                    filter_column,
                    ..
                } => {
                    let ent = resolve_entity(&graph, entity)?;
                    let cols = needed_cols.entry(ent.id.clone()).or_default();
                    cols.insert(ent.key_column.clone());
                    cols.insert(target_column.clone());
                    cols.insert(filter_column.clone());
                    needed_components.insert(ent.component_key.clone());
                }
                SemanticQuery::FilteredCount {
                    entity,
                    filter_column,
                    ..
                } => {
                    let ent = resolve_entity(&graph, entity)?;
                    let cols = needed_cols.entry(ent.id.clone()).or_default();
                    cols.insert(ent.key_column.clone());
                    cols.insert(filter_column.clone());
                    needed_components.insert(ent.component_key.clone());
                }
                SemanticQuery::ActiveScenarioState { component } => {
                    let comp = resolve_component(&graph, component)?;
                    needed_components.insert(comp.key.clone());
                }
            }
        }

        let projected_entities: Vec<SemanticEntity> = graph
            .entities
            .iter()
            .filter_map(|ent| {
                let cols = needed_cols.get(&ent.id)?;
                let filtered_cols: Vec<String> = ent
                    .columns
                    .iter()
                    .filter(|c| cols.contains(*c))
                    .cloned()
                    .collect();
                let filtered_records: Vec<SemanticRecord> = ent
                    .records
                    .iter()
                    .map(|rec| SemanticRecord {
                        record_key: rec.record_key.clone(),
                        row_index: rec.row_index,
                        fields: rec
                            .fields
                            .iter()
                            .filter(|f| cols.contains(&f.name))
                            .cloned()
                            .collect(),
                    })
                    .collect();
                Some(SemanticEntity {
                    id: ent.id.clone(),
                    name: ent.name.clone(),
                    component_key: ent.component_key.clone(),
                    instance_ids: ent.instance_ids.clone(),
                    scenario_state: ent.scenario_state.clone(),
                    key_column: ent.key_column.clone(),
                    columns: filtered_cols,
                    records: filtered_records,
                    provenance: ent.provenance.clone(),
                })
            })
            .collect();

        let projected_components: Vec<SemanticComponent> = graph
            .components
            .iter()
            .filter(|c| needed_components.contains(&c.key))
            .cloned()
            .collect();

        let projected_unverifiable = if include_markers {
            graph
                .unverifiable_regions
                .iter()
                .filter(|r| needed_components.contains(&r.component_key))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };

        for query in &scope.queries {
            match query {
                SemanticQuery::ActiveScenarioState { component } => {
                    if let Ok(comp) = resolve_component(&graph, component) {
                        if comp.scenarios.len() >= 2 {
                            let initial = comp
                                .scenarios
                                .iter()
                                .find(|s| s.initial)
                                .unwrap_or(&comp.scenarios[0]);
                            let other = comp
                                .scenarios
                                .iter()
                                .find(|s| s.state != initial.state)
                                .expect("two scenarios");
                            let v1 = extract_scenario_view(
                                comp,
                                &initial.state,
                                ExtractorKind::PreservedProjection,
                            );
                            let v2 = extract_scenario_view(
                                comp,
                                &other.state,
                                ExtractorKind::PreservedProjection,
                            );
                            if v1 == v2 {
                                verified = false;
                            }
                        }
                    }
                }
                SemanticQuery::EntityFieldLookup { entity, .. }
                | SemanticQuery::FilteredMin { entity, .. }
                | SemanticQuery::FilteredMax { entity, .. }
                | SemanticQuery::FilteredCount { entity, .. } => {
                    if let Ok(full_ent) = resolve_entity(&graph, entity) {
                        if let Some(proj_ent) =
                            projected_entities.iter().find(|e| e.id == full_ent.id)
                        {
                            if let Some(pert) = perturb_entity(proj_ent, query) {
                                let v1 = extract_entity_view(
                                    proj_ent,
                                    ExtractorKind::PreservedProjection,
                                );
                                let v2 = extract_entity_view(
                                    &pert.perturbed,
                                    ExtractorKind::PreservedProjection,
                                );
                                if v1 == v2 {
                                    verified = false;
                                }
                            } else if eval_entity_query(proj_ent, query)
                                != eval_entity_query(full_ent, query)
                            {
                                verified = false;
                            }
                        } else {
                            verified = false;
                        }
                    }
                }
            }
        }

        (
            "task_scoped".to_string(),
            "bounded_to_declared_queries".to_string(),
            projected_components,
            projected_entities,
            projected_unverifiable,
            verified,
        )
    };

    // When `entity_binding` is ablated, re-verify recoverability against the
    // column-flattened view so the flag honestly reflects lost binding.
    if scope.ablations.no_entity_binding {
        let check_queries = if scope.queries.is_empty() {
            derive_default_queries(&graph)
        } else {
            scope.queries.clone()
        };
        for query in &check_queries {
            match query {
                SemanticQuery::ActiveScenarioState { component } => {
                    if let Ok(comp) = resolve_component(&graph, component) {
                        if comp.scenarios.len() >= 2 {
                            let initial = comp
                                .scenarios
                                .iter()
                                .find(|s| s.initial)
                                .unwrap_or(&comp.scenarios[0]);
                            let other = comp
                                .scenarios
                                .iter()
                                .find(|s| s.state != initial.state)
                                .expect("two scenarios");
                            if extract_scenario_view(
                                comp,
                                &initial.state,
                                ExtractorKind::ColumnFlattened,
                            ) == extract_scenario_view(
                                comp,
                                &other.state,
                                ExtractorKind::ColumnFlattened,
                            ) {
                                recoverability_verified = false;
                            }
                        }
                    }
                }
                SemanticQuery::EntityFieldLookup { entity, .. }
                | SemanticQuery::FilteredMin { entity, .. }
                | SemanticQuery::FilteredMax { entity, .. }
                | SemanticQuery::FilteredCount { entity, .. } => {
                    if let Ok(full_ent) = resolve_entity(&graph, entity) {
                        if let Some(proj_ent) = entities.iter().find(|e| e.id == full_ent.id) {
                            if let Some(pert) = perturb_entity(proj_ent, query) {
                                let v1 =
                                    extract_entity_view(proj_ent, ExtractorKind::ColumnFlattened);
                                let v2 = extract_entity_view(
                                    &pert.perturbed,
                                    ExtractorKind::ColumnFlattened,
                                );
                                if v1 == v2 {
                                    recoverability_verified = false;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let projected_facts = count_facts(&entities, &components);
    let pruned_facts = full_facts.saturating_sub(projected_facts);

    let draft_md = build_projection_markdown(&ProjectionView {
        design_id: &graph.design_id,
        root: &graph.root,
        scope_mode: &scope_mode,
        scope_completeness: &scope_completeness,
        declared_queries: &declared_queries,
        recoverability_verified,
        ablations: &scope.ablations,
        components: &components,
        entities: &entities,
        unverifiable: &unverifiable_regions,
        cost: None,
    });
    let projected_bytes = draft_md.len();
    let byte_reduction_percent = if full_bytes == 0 || projected_bytes >= full_bytes {
        0
    } else {
        (((full_bytes - projected_bytes) as f64 / full_bytes as f64) * 100.0).round() as u32
    };
    let budget_satisfied = scope
        .max_bytes
        .map(|limit| projected_bytes <= limit)
        .unwrap_or(true);

    let temp_cost = CostMetrics {
        source_bytes,
        source_lines,
        extra_semantic_declarations: 0,
        full_bytes,
        projected_bytes,
        byte_reduction_percent,
        estimated_full_tokens: estimate_tokens(&full_md),
        estimated_projected_tokens: estimate_tokens(&draft_md),
        semantic_json_bytes: 0,
        json_ld_bytes: 0,
        flat_json_bytes: 0,
        html_bytes: 0,
        retained_facts: projected_facts,
        pruned_facts,
        budget_bytes: scope.max_bytes,
        budget_satisfied,
    };

    let mut projection = SemanticProjection {
        schema: SEMANTIC_PROJECTION_SCHEMA.to_string(),
        design_id: graph.design_id,
        root: graph.root,
        scope_mode,
        scope_completeness,
        declared_queries,
        recoverability_verified,
        ablations: scope.ablations.clone(),
        cost: temp_cost,
        components,
        entities,
        unverifiable_regions,
    };

    let json_ld_bytes = semantic_json_ld(&projection)?.len();
    let flat_json_bytes = semantic_flat_json(&projection)?.len();
    let html_bytes = semantic_html_fragment(&projection).len();
    let semantic_json_bytes = semantic_json(&projection)?.len();
    projection.cost.json_ld_bytes = json_ld_bytes;
    projection.cost.flat_json_bytes = flat_json_bytes;
    projection.cost.html_bytes = html_bytes;
    projection.cost.semantic_json_bytes = semantic_json_bytes;

    if let Some(limit) = scope.max_bytes {
        if projected_bytes > limit {
            return Err(LoadError::Design(vec![Diagnostic::error(
                "web.semantic.budget_exceeded",
                format!(
                    "semantic projection requires {projected_bytes} bytes, exceeding --max-bytes {limit}; refusing to silently drop required facts. Increase --max-bytes to at least {projected_bytes} or narrow --query."
                ),
            )]));
        }
    }

    Ok(projection)
}

/// Deterministic Markdown serialization of a `SemanticProjection`.
pub fn semantic_markdown(projection: &SemanticProjection) -> String {
    build_projection_markdown(&ProjectionView {
        design_id: &projection.design_id,
        root: &projection.root,
        scope_mode: &projection.scope_mode,
        scope_completeness: &projection.scope_completeness,
        declared_queries: &projection.declared_queries,
        recoverability_verified: projection.recoverability_verified,
        ablations: &projection.ablations,
        components: &projection.components,
        entities: &projection.entities,
        unverifiable: &projection.unverifiable_regions,
        cost: Some(&projection.cost),
    })
}

/// Deterministic JSON serialization of a `SemanticProjection`.
pub fn semantic_json(projection: &SemanticProjection) -> Result<String, LoadError> {
    serde_json::to_string_pretty(projection).map_err(|error| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.serialize",
            format!("cannot serialize semantic projection: {error}"),
        )])
    })
}

/// Deterministic E1 causal experiment bundle generator (paired A/B/C/D variants).
pub fn export_experiment_bundle(
    design: &Design,
    queries: &[SemanticQuery],
    options: &ExperimentOptions,
) -> Result<ExperimentBundle, LoadError> {
    let graph = extract_semantics(design);
    let metrics = compute_metrics(&graph);
    let active_queries = if queries.is_empty() {
        derive_default_queries(&graph)
    } else {
        queries.to_vec()
    };
    validate_queries(&graph, &active_queries)?;

    let mut ground_truth = Vec::new();
    for query in &active_queries {
        match query {
            SemanticQuery::ActiveScenarioState { component } => {
                let comp = resolve_component(&graph, component)?;
                let initial = comp
                    .scenarios
                    .iter()
                    .find(|s| s.initial)
                    .or_else(|| comp.scenarios.first());
                let other =
                    initial.and_then(|init| comp.scenarios.iter().find(|s| s.state != init.state));
                ground_truth.push(ExperimentGroundTruth {
                    query: query.to_string(),
                    resource: comp.key.clone(),
                    answer_s1: initial.map(|s| s.state.clone()).unwrap_or_default(),
                    answer_s2: other.map(|s| s.state.clone()),
                    changed_fact: other.map(|o| {
                        format!(
                            "scenario.active_state ({} -> {})",
                            initial.map(|s| s.state.as_str()).unwrap_or(""),
                            o.state
                        )
                    }),
                });
            }
            SemanticQuery::EntityFieldLookup { entity, .. }
            | SemanticQuery::FilteredMin { entity, .. }
            | SemanticQuery::FilteredMax { entity, .. }
            | SemanticQuery::FilteredCount { entity, .. } => {
                let ent = resolve_entity(&graph, entity)?;
                let answer_s1 = eval_entity_query(ent, query).unwrap_or_default();
                let pert = perturb_entity(ent, query);
                ground_truth.push(ExperimentGroundTruth {
                    query: query.to_string(),
                    resource: ent.id.clone(),
                    answer_s1,
                    answer_s2: pert.as_ref().map(|p| p.answer_after.clone()),
                    changed_fact: pert.map(|p| p.changed_fact),
                });
            }
        }
    }

    let proj = project_semantics(
        design,
        &SemanticScope {
            queries: Vec::new(),
            max_bytes: None,
            include_unverifiable_markers: true,
            ablations: AblationConfig::default(),
        },
    )?;

    let make_variant = |variant: &str,
                        format: &str,
                        description: &str,
                        token_multiset_preserved: bool,
                        content: String| {
        let bytes = content.len();
        let chars = content.chars().count();
        let estimated_tokens = estimate_tokens(&content);
        ExperimentVariant {
            variant: variant.to_string(),
            format: format.to_string(),
            description: description.to_string(),
            token_multiset_preserved,
            bytes,
            chars,
            estimated_tokens,
            content,
        }
    };

    // Variant A: complete structured facts with explicit row/record association.
    let mut variant_a = String::new();
    for entity in &graph.entities {
        variant_a.push_str(&format!("## {}\n", entity.name));
        variant_a.push_str(&format!("| {} |\n", entity.columns.join(" | ")));
        variant_a.push_str(&format!(
            "| {} |\n",
            entity
                .columns
                .iter()
                .map(|_| "---")
                .collect::<Vec<_>>()
                .join(" | ")
        ));
        for rec in &entity.records {
            let vals: Vec<&str> = rec.fields.iter().map(|f| f.value.as_str()).collect();
            variant_a.push_str(&format!("| {} |\n", vals.join(" | ")));
        }
        variant_a.push('\n');
    }
    for comp in &graph.components {
        if !comp.scenarios.is_empty() {
            let active = comp
                .scenarios
                .iter()
                .find(|s| s.initial)
                .unwrap_or(&comp.scenarios[0]);
            variant_a.push_str(&format!(
                "## {}\nactive_state: {}\n\n",
                comp.key, active.state
            ));
        }
    }

    // Variant B: exact same entity/column/field tokens, row associations stripped.
    let mut variant_b = String::new();
    for entity in &graph.entities {
        variant_b.push_str(&format!("## {}\n", entity.name));
        for col in &entity.columns {
            let mut vals: Vec<&str> = entity
                .records
                .iter()
                .filter_map(|r| r.field_value(col))
                .collect();
            vals.sort_unstable();
            variant_b.push_str(&format!("{col}: {}\n", vals.join(" ")));
        }
        variant_b.push('\n');
    }
    for comp in &graph.components {
        if !comp.scenarios.is_empty() {
            let mut states: Vec<&str> = comp.scenarios.iter().map(|s| s.state.as_str()).collect();
            states.sort_unstable();
            variant_b.push_str(&format!(
                "## {}\nstates: {}\n\n",
                comp.key,
                states.join(" ")
            ));
        }
    }

    // Variant C: complete facts + associations + deterministic irrelevant noise.
    let noise_blocks = match options.noise_level {
        0 => 0usize,
        1 => 3usize,
        _ => 8usize,
    };
    let mut variant_c = String::new();
    for i in 1..=noise_blocks {
        variant_c.push_str(&format!(
            "> [navigation-noise-{i}] Home | Docs | Releases | Community | Privacy | Terms | Help Center\n"
        ));
    }
    if noise_blocks > 0 {
        variant_c.push('\n');
    }
    variant_c.push_str(&variant_a);
    for i in 1..=noise_blocks {
        variant_c.push_str(&format!(
            "> [recommendation-noise-{i}] Related reading, archive announcements, and footer metadata unrelated to the queried facts.\n"
        ));
    }

    // Variant D: same complete semantic model in alternative machine formats.
    let d_json = semantic_json(&proj)?;
    let d_flat = semantic_flat_json(&proj)?;
    let d_jsonld = semantic_json_ld(&proj)?;
    let d_html = semantic_html_fragment(&proj);

    Ok(ExperimentBundle {
        schema: EXPERIMENT_BUNDLE_SCHEMA.to_string(),
        design_id: graph.design_id,
        root: graph.root,
        noise_level: options.noise_level,
        metrics,
        ground_truth,
        variants: vec![
            make_variant(
                "A",
                "structured_markdown",
                "Complete facts with explicit row/record and active-state associations",
                true,
                variant_a,
            ),
            make_variant(
                "B",
                "association_stripped_text",
                "Exact same fact tokens grouped and sorted by column; row/state associations stripped",
                true,
                variant_b,
            ),
            make_variant(
                "C",
                "redundant_with_associations",
                "Complete facts and associations plus controlled irrelevant boilerplate noise",
                false,
                variant_c,
            ),
            make_variant(
                "D_json",
                "semantic_json",
                "Complete semantic projection in structured JSON format",
                false,
                d_json,
            ),
            make_variant(
                "D_flat_json",
                "flat_json",
                "Complete entity records in flat JSON array format (NEXT-EVAL style)",
                false,
                d_flat,
            ),
            make_variant(
                "D_json_ld",
                "json_ld",
                "Complete structured entities in Schema.org-style JSON-LD format",
                false,
                d_jsonld,
            ),
            make_variant(
                "D_semantic_html",
                "semantic_html",
                "Semantic HTML tables with data-* attributes and Microdata",
                false,
                d_html,
            ),
        ],
        unverifiable_regions: graph.unverifiable_regions,
    })
}

/// Verify whether an existing published `semantic.json` or offline `index.html`
/// artifact matches the current source `Design` (stale/drift and missing facts).
pub fn verify_artifact_consistency(design: &Design, artifact_content: &str) -> ArtifactDriftReport {
    let graph = extract_semantics(design);
    let expected_design_id = graph.design_id.clone();
    let trimmed = artifact_content.trim_start();

    let mut missing_entities = Vec::new();
    let mut missing_records = Vec::new();
    let mut missing_fields = Vec::new();
    let mut diagnostics = Vec::new();

    if trimmed.starts_with('{') {
        let parsed: Result<Value, _> = serde_json::from_str(trimmed);
        match parsed {
            Ok(val) => {
                let found_id = val["design_id"].as_str().map(ToString::to_string);
                let design_id_matched = found_id.as_deref() == Some(expected_design_id.as_str());
                if !design_id_matched {
                    diagnostics.push(Diagnostic::error(
                        "web.semantic.artifact_stale",
                        format!(
                            "artifact design_id {:?} does not match current source design_id {:?}",
                            found_id, expected_design_id
                        ),
                    ));
                }
                let found_entities = val["entities"].as_array();
                for ent in &graph.entities {
                    let matched_ent = found_entities.and_then(|arr| {
                        arr.iter()
                            .find(|item| item["id"].as_str() == Some(ent.id.as_str()))
                    });
                    let Some(found_ent) = matched_ent else {
                        missing_entities.push(ent.id.clone());
                        diagnostics.push(Diagnostic::error(
                            "web.semantic.fact_missing",
                            format!("published artifact is missing entity {:?}", ent.id),
                        ));
                        continue;
                    };
                    let found_records = found_ent["records"].as_array();
                    for rec in &ent.records {
                        let matched_rec = found_records.and_then(|arr| {
                            arr.iter().find(|item| {
                                item["record_key"].as_str() == Some(rec.record_key.as_str())
                            })
                        });
                        let Some(found_rec) = matched_rec else {
                            missing_records.push(format!("{}[{}]", ent.id, rec.record_key));
                            diagnostics.push(Diagnostic::error(
                                "web.semantic.fact_missing",
                                format!(
                                    "published artifact is missing record {}[{}]",
                                    ent.id, rec.record_key
                                ),
                            ));
                            continue;
                        };
                        let found_fields = found_rec["fields"].as_array();
                        for field in &rec.fields {
                            let ok = found_fields
                                .map(|arr| {
                                    arr.iter().any(|f| {
                                        f["name"].as_str() == Some(field.name.as_str())
                                            && f["value"].as_str() == Some(field.value.as_str())
                                    })
                                })
                                .unwrap_or(false);
                            if !ok {
                                let label = format!(
                                    "{}[{}].{}={}",
                                    ent.id, rec.record_key, field.name, field.value
                                );
                                missing_fields.push(label.clone());
                                diagnostics.push(Diagnostic::error(
                                    "web.semantic.fact_missing",
                                    format!(
                                        "published artifact is missing or changed field {label}"
                                    ),
                                ));
                            }
                        }
                    }
                }
                let consistent = design_id_matched
                    && missing_entities.is_empty()
                    && missing_records.is_empty()
                    && missing_fields.is_empty();
                return ArtifactDriftReport {
                    schema: ARTIFACT_DRIFT_SCHEMA.to_string(),
                    artifact_kind: "semantic_json".to_string(),
                    consistent,
                    design_id_matched,
                    expected_design_id,
                    found_design_id: found_id,
                    missing_entities,
                    missing_records,
                    missing_fields,
                    diagnostics,
                };
            }
            Err(err) => {
                diagnostics.push(Diagnostic::error(
                    "web.semantic.artifact_stale",
                    format!("artifact JSON cannot be parsed: {err}"),
                ));
                return ArtifactDriftReport {
                    schema: ARTIFACT_DRIFT_SCHEMA.to_string(),
                    artifact_kind: "semantic_json".to_string(),
                    consistent: false,
                    design_id_matched: false,
                    expected_design_id,
                    found_design_id: None,
                    missing_entities,
                    missing_records,
                    missing_fields,
                    diagnostics,
                };
            }
        }
    }

    // HTML artifact check: verify every source digest marker, entity, record key,
    // and field cell appears in the escaped semantic HTML output.
    let mut all_digests_present = true;
    for source in &design.sources {
        let marker = format!("sha256:{}", source.source_digest);
        if !artifact_content.contains(&marker) {
            all_digests_present = false;
            diagnostics.push(Diagnostic::error(
                "web.semantic.artifact_stale",
                format!(
                    "HTML artifact does not match current digest for {} ({marker})",
                    source.path
                ),
            ));
        }
    }
    for ent in &graph.entities {
        let ent_marker = format!("data-entity=\"{}\"", html_escape(&ent.name));
        if !artifact_content.contains(&ent_marker) {
            missing_entities.push(ent.id.clone());
            diagnostics.push(Diagnostic::error(
                "web.semantic.fact_missing",
                format!("HTML artifact missing semantic table marker {ent_marker}"),
            ));
            continue;
        }
        for rec in &ent.records {
            let rec_marker = format!("data-record-key=\"{}\"", html_escape(&rec.record_key));
            if !artifact_content.contains(&rec_marker) {
                missing_records.push(format!("{}[{}]", ent.id, rec.record_key));
                diagnostics.push(Diagnostic::error(
                    "web.semantic.fact_missing",
                    format!("HTML artifact missing record marker {rec_marker}"),
                ));
                continue;
            }
            for field in &rec.fields {
                let field_marker = format!("data-field=\"{}\"", html_escape(&field.name));
                let escaped_val = html_escape(&field.value);
                if !artifact_content.contains(&field_marker)
                    || !artifact_content.contains(&escaped_val)
                {
                    let label = format!(
                        "{}[{}].{}={}",
                        ent.id, rec.record_key, field.name, field.value
                    );
                    missing_fields.push(label.clone());
                    diagnostics.push(Diagnostic::error(
                        "web.semantic.fact_missing",
                        format!("HTML artifact missing field {label}"),
                    ));
                }
            }
        }
    }
    let consistent = all_digests_present
        && missing_entities.is_empty()
        && missing_records.is_empty()
        && missing_fields.is_empty();
    ArtifactDriftReport {
        schema: ARTIFACT_DRIFT_SCHEMA.to_string(),
        artifact_kind: "semantic_html".to_string(),
        consistent,
        design_id_matched: all_digests_present,
        expected_design_id,
        found_design_id: None,
        missing_entities,
        missing_records,
        missing_fields,
        diagnostics,
    }
}

/// Deterministic human-readable text rendering of a `RecoverabilityReport`.
pub fn audit_report_text(report: &RecoverabilityReport) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "semantic-audit root={} design_id={} queries={} coverage={}% entities={} records={} facts={}\n",
        report.root,
        report.design_id,
        report.queries_evaluated.len(),
        report.metrics.verifiable_coverage_percent,
        report.metrics.entity_count,
        report.metrics.record_count,
        report.metrics.field_fact_count
    ));
    for summary in &report.summaries {
        out.push_str(&format!(
            "  extractor={:<20} total={} recoverable={} unrecoverable={} not_distinguishable={}\n",
            summary.extractor.as_str(),
            summary.total_checks,
            summary.recoverable,
            summary.unrecoverable,
            summary.not_distinguishable
        ));
    }
    if !report.findings.is_empty() {
        out.push_str("findings:\n");
        for finding in &report.findings {
            out.push_str(&format!(
                "  [{}] extractor={} query={} resource={} changed={} answer={}->{} lost={} guidance={}\n",
                finding.code,
                finding.extractor.as_str(),
                finding.query,
                finding.resource,
                finding.changed_fact,
                finding.answer_before,
                finding.answer_after,
                finding.lost_information,
                finding.guidance
            ));
        }
    }
    if !report.unverifiable_regions.is_empty() {
        out.push_str(&format!(
            "unverifiable_regions={}\n",
            report.unverifiable_regions.len()
        ));
        for region in &report.unverifiable_regions {
            out.push_str(&format!(
                "  [{}] {}#{} ({}..{}): {}\n",
                region.kind.as_str(),
                region.provenance.path,
                region.provenance.anchor,
                region.provenance.span.start,
                region.provenance.span.end,
                region.reason
            ));
        }
    }
    out
}

/// Deterministic JSON serialization of a `RecoverabilityReport`.
pub fn audit_report_json(report: &RecoverabilityReport) -> Result<String, LoadError> {
    serde_json::to_string_pretty(report).map_err(|error| {
        LoadError::Engine(vec![Diagnostic::error(
            "web.engine.serialize",
            format!("cannot serialize recoverability report: {error}"),
        )])
    })
}
