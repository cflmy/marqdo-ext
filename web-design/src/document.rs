//! Deterministic selection of the contract's units and GFM tables from 无版本 `marqdo.analysis`.
//!
//! Only public Analysis facts are consumed: unit ids/paths/spans/anchors and the
//! canonical Markdown AST. No Markdown parser is implemented here; cell text is
//! read from the analysis-provided source by UTF-8 byte span.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::analysis::Module;
use crate::diagnostic::{span_from, Diagnostic};

pub const COMPONENTS: &str = "组件";
pub const COMPONENTS_HEADER: [&str; 4] = ["行", "槽", "组件", "宽度"];

#[derive(Debug, Clone)]
pub struct Unit {
    pub id: String,
    pub kind: String,
    pub mode: String,
    pub name: String,
    pub level: u64,
    pub path: Vec<String>,
    pub parent_id: Option<String>,
    pub span: (usize, usize),
    pub heading_span: Option<(usize, usize)>,
}

impl Unit {
    pub fn anchor_text(&self) -> &str {
        self.path.last().map(String::as_str).unwrap_or("")
    }
}

#[derive(Debug, Clone)]
pub struct Link {
    pub url: String,
    pub span: (usize, usize),
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub span: (usize, usize),
    pub text: String,
    pub links: Vec<Link>,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub span: (usize, usize),
    pub headers: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}

fn units(module: &Module) -> Vec<Unit> {
    module
        .units
        .iter()
        .filter_map(|unit| {
            let id = unit["id"].as_str()?.to_string();
            Some(Unit {
                id,
                kind: unit["kind"].as_str().unwrap_or("").to_string(),
                mode: unit["mode"].as_str().unwrap_or("").to_string(),
                name: unit["name"].as_str().unwrap_or("").to_string(),
                level: unit["level"].as_u64()?,
                path: unit["path"]
                    .as_array()?
                    .iter()
                    .filter_map(|value| value.as_str().map(ToString::to_string))
                    .collect(),
                parent_id: unit["parent_id"].as_str().map(ToString::to_string),
                span: span_from(&unit["span"]).unwrap_or((0, 0)),
                heading_span: span_from(&unit["heading_span"]),
            })
        })
        .collect()
}

fn text_at(module: &Module, span: (usize, usize)) -> String {
    module
        .text_span(span.0, span.1)
        .unwrap_or_default()
        .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentCell {
    pub text: String,
    pub span: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<ContentCell>>,
    pub span: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentBlock {
    pub kind: String,
    pub text: String,
    pub span: (usize, usize),
    pub links: Vec<ContentLink>,
    pub table: Option<ContentTable>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentLink {
    pub text: String,
    pub url: String,
    pub span: (usize, usize),
}

fn extract_content_table(module: &Module, table_node: &Value) -> Option<ContentTable> {
    let span = span_from(&table_node["span"])?;
    let mut ast_rows = Vec::new();
    if let Some(children) = table_node["children"].as_array() {
        for child in children {
            if child["kind"].as_str() == Some("table_row") {
                ast_rows.push(child);
            }
        }
    }
    if ast_rows.len() < 2 {
        return None;
    }
    let header_cells = ast_rows[0]["children"].as_array()?;
    let headers: Vec<String> = header_cells
        .iter()
        .map(|cell| {
            text_at(module, span_from(&cell["span"]).unwrap_or((0, 0)))
                .trim()
                .to_string()
        })
        .collect();
    if headers.is_empty() || headers.iter().any(|h| h.is_empty()) {
        return None;
    }
    let expected_cols = headers.len();
    let mut rows = Vec::new();
    for row in ast_rows.iter().skip(1) {
        let raw_cells = row["children"].as_array()?;
        if raw_cells.len() != expected_cols {
            return None;
        }
        let cells = raw_cells
            .iter()
            .map(|cell| {
                let cell_span = span_from(&cell["span"]).unwrap_or((0, 0));
                ContentCell {
                    text: text_at(module, cell_span).trim().to_string(),
                    span: cell_span,
                }
            })
            .collect();
        rows.push(cells);
    }
    if rows.is_empty() {
        return None;
    }
    Some(ContentTable {
        headers,
        rows,
        span,
    })
}

/// Safe projection of the analysis AST inside one source span.
///
/// Only structural kinds are exposed; raw HTML becomes an inert placeholder and
/// link targets remain data for the Preview's protocol allowlist. No Markdown is
/// re-parsed: block text is read from the analysis-provided source by span.
pub fn content_blocks(module: &Module, span: (usize, usize)) -> Vec<ContentBlock> {
    let mut blocks = Vec::new();
    let Some(children) = module.document["children"].as_array() else {
        return blocks;
    };
    for child in children {
        let Some((start, end)) = span_from(&child["span"]) else {
            continue;
        };
        if start < span.0 || end > span.1 {
            continue;
        }
        let kind = match child["kind"].as_str().unwrap_or("") {
            "paragraph" => "paragraph",
            "list" => "list",
            "table" => "table",
            "code_block" => "code",
            "html" | "html_block" => "placeholder",
            "heading" => "heading",
            "block_quote" => "quote",
            other => other,
        };
        let mut links = Vec::new();
        walk_links(child, &mut links);
        let links = links
            .into_iter()
            .filter_map(|link| {
                let span = span_from(&link["span"])?;
                Some(ContentLink {
                    text: text_at(module, span),
                    url: link["url"].as_str()?.to_string(),
                    span,
                })
            })
            .collect();
        let mut text = text_at(module, (start, end));
        if kind == "placeholder" {
            text = format!("[raw HTML as inert text] {text}");
        }
        let table = if kind == "table" {
            extract_content_table(module, child)
        } else {
            None
        };
        blocks.push(ContentBlock {
            kind: kind.to_string(),
            text,
            span: (start, end),
            links,
            table,
        });
    }
    blocks
}

/// Resolve one exact anchor to its unit without imposing the design-component kind.
pub fn any_unit_by_anchor(module: &Module, anchor: &str) -> Result<Unit, Diagnostic> {
    let mut matches = Vec::new();
    for entry in &module.anchors {
        if entry["anchor"].as_str() != Some(anchor) {
            continue;
        }
        if let Some(unit) = entry["unit_id"]
            .as_str()
            .and_then(|unit_id| units(module).into_iter().find(|unit| unit.id == unit_id))
        {
            matches.push(unit);
        }
    }
    match matches.len() {
        0 => Err(Diagnostic::error(
            "web.unit.anchor_missing",
            format!("no unit has the exact anchor {anchor:?}"),
        )
        .with_anchor(anchor)
        .at(module.relative.clone(), None)),
        1 => Ok(matches.remove(0)),
        _ => Err(Diagnostic::error(
            "web.unit.anchor_ambiguous",
            format!("anchor {anchor:?} resolves to more than one unit"),
        )
        .with_anchor(anchor)
        .at(module.relative.clone(), None)),
    }
}

/// Select the Knowledge H2 by its exact anchor, never by label/path guessing.
pub fn knowledge_h2(module: &Module, anchor: &str) -> Result<Unit, Diagnostic> {
    let mut matches = Vec::new();
    for entry in &module.anchors {
        if entry["anchor"].as_str() != Some(anchor) {
            continue;
        }
        let Some(unit_id) = entry["unit_id"].as_str() else {
            continue;
        };
        if let Some(unit) = units(module).into_iter().find(|unit| unit.id == unit_id) {
            matches.push(unit);
        }
    }
    if matches.is_empty() {
        return Err(Diagnostic::error(
            "web.unit.anchor_missing",
            format!("no unit has the exact anchor {anchor:?}"),
        )
        .with_anchor(anchor)
        .at(module.relative.clone(), None));
    }
    if matches.len() > 1 {
        return Err(Diagnostic::error(
            "web.unit.anchor_ambiguous",
            format!("anchor {anchor:?} resolves to more than one unit"),
        )
        .with_anchor(anchor)
        .at(module.relative.clone(), None));
    }
    let unit = matches.remove(0);
    if unit.kind != "knowledge" || unit.level != 2 || unit.mode != "knowledge" {
        return Err(Diagnostic::error(
            "web.unit.not_knowledge_h2",
            format!(
                "design component must be a Knowledge H2 (found kind={} level={} mode={})",
                unit.kind, unit.level, unit.mode
            ),
        )
        .with_anchor(anchor)
        .at(module.relative.clone(), unit.heading_span));
    }
    Ok(unit)
}

/// Direct retained H3 sections under one H2.
pub fn direct_sections(module: &Module, h2: &Unit) -> Vec<Unit> {
    units(module)
        .into_iter()
        .filter(|unit| {
            unit.level == 3
                && unit.kind == "section"
                && unit.parent_id.as_deref() == Some(h2.id.as_str())
        })
        .collect()
}

fn walk_tables<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
    if node["kind"].as_str() == Some("table") {
        out.push(node);
    }
    if let Some(children) = node["children"].as_array() {
        for child in children {
            walk_tables(child, out);
        }
    }
}

fn walk_links<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
    if node["kind"].as_str() == Some("link") {
        out.push(node);
    }
    if let Some(children) = node["children"].as_array() {
        for child in children {
            walk_links(child, out);
        }
    }
}

/// Select the single table with one exact header inside a direct retained H3.
/// `Ok(None)` means the section is absent.
pub fn section_table(
    module: &Module,
    h2: &Unit,
    name: &str,
    header: &[&str],
) -> Result<Option<(Unit, Table)>, Diagnostic> {
    let Some(section) = direct_sections(module, h2)
        .into_iter()
        .find(|section| section.name == name)
    else {
        return Ok(None);
    };
    let mut tables = Vec::new();
    walk_tables(&module.document, &mut tables);
    let mut inside: Vec<&Value> = tables
        .into_iter()
        .filter(|table| {
            span_from(&table["span"])
                .map(|(start, end)| start >= section.span.0 && end <= section.span.1)
                .unwrap_or(false)
        })
        .collect();
    match inside.len() {
        0 => Err(Diagnostic::error(
            "web.table.missing",
            format!("`{name}` section has no GFM table"),
        )
        .at(module.relative.clone(), Some(section.span))),
        1 => {
            let table = parse_table_with_header(module, inside.remove(0), header, name)?;
            Ok(Some((section, table)))
        }
        _ => Err(Diagnostic::error(
            "web.table.multiple",
            format!("`{name}` section must contain exactly one GFM table"),
        )
        .at(module.relative.clone(), Some(section.span))),
    }
}

/// Select the single retained `组件` table inside its direct H3 section.
/// Returns `Ok(None)` when the component declares no component table.
pub fn components_table(module: &Module, h2: &Unit) -> Result<Option<(Unit, Table)>, Diagnostic> {
    let section = direct_sections(module, h2)
        .into_iter()
        .find(|section| section.name == COMPONENTS);
    let Some(section) = section else {
        return Ok(None);
    };
    let mut tables = Vec::new();
    walk_tables(&module.document, &mut tables);
    let mut inside: Vec<&Value> = tables
        .into_iter()
        .filter(|table| {
            span_from(&table["span"])
                .map(|(start, end)| start >= section.span.0 && end <= section.span.1)
                .unwrap_or(false)
        })
        .collect();
    match inside.len() {
        0 => Err(
            Diagnostic::error("web.table.missing", "`组件` section has no GFM table")
                .at(module.relative.clone(), Some(section.span))
                .with_anchor(section.anchor_text().to_string()),
        ),
        1 => Ok(Some((
            section.clone(),
            parse_table_with_header(module, inside.remove(0), &COMPONENTS_HEADER, COMPONENTS)?,
        ))),
        _ => Err(Diagnostic::error(
            "web.table.multiple",
            "`组件` section must contain exactly one GFM table",
        )
        .at(module.relative.clone(), Some(section.span))),
    }
}

fn parse_table_with_header(
    module: &Module,
    table: &Value,
    expected_header: &[&str],
    name: &str,
) -> Result<Table, Diagnostic> {
    let span = span_from(&table["span"]).ok_or_else(|| {
        Diagnostic::error("web.table.span", "table has no source span")
            .at(module.relative.clone(), None)
    })?;
    let mut ast_rows = Vec::new();
    if let Some(children) = table["children"].as_array() {
        for child in children {
            if child["kind"].as_str() == Some("table_row") {
                ast_rows.push(child);
            }
        }
    }
    if ast_rows.len() < 2 {
        return Err(Diagnostic::error(
            "web.table.rows",
            "`组件` table needs a header and at least one component row",
        )
        .at(module.relative.clone(), Some(span)));
    }
    let headers: Vec<String> = ast_rows[0]["children"]
        .as_array()
        .map(|cells| {
            cells
                .iter()
                .map(|cell| {
                    text_at(module, span_from(&cell["span"]).unwrap_or((0, 0)))
                        .trim()
                        .to_string()
                })
                .collect()
        })
        .unwrap_or_default();
    if headers != expected_header {
        return Err(Diagnostic::error(
            "web.table.header",
            format!(
                "`{name}` header must be exactly {:?}, found {:?}",
                expected_header, headers
            ),
        )
        .at(module.relative.clone(), Some(span)));
    }
    let mut rows = Vec::new();
    for row in ast_rows.iter().skip(1) {
        let raw_cells = row["children"].as_array().cloned().unwrap_or_default();
        if raw_cells.len() != expected_header.len() {
            return Err(Diagnostic::error(
                "web.table.columns",
                format!(
                    "`{name}` row must have {} cells, found {}",
                    expected_header.len(),
                    raw_cells.len()
                ),
            )
            .at(module.relative.clone(), span_from(&row["span"])));
        }
        let mut cells = Vec::new();
        for cell in raw_cells {
            let cell_span = span_from(&cell["span"]).unwrap_or((0, 0));
            let mut ast_links = Vec::new();
            walk_links(&cell, &mut ast_links);
            let links = ast_links
                .into_iter()
                .filter_map(|link| {
                    let span = span_from(&link["span"])?;
                    let url = link["url"].as_str()?.to_string();
                    let text = text_at(module, span);
                    Some(Link { url, span, text })
                })
                .collect();
            cells.push(Cell {
                span: cell_span,
                text: text_at(module, cell_span),
                links,
            });
        }
        rows.push(cells);
    }
    Ok(Table {
        span,
        headers,
        rows,
    })
}
