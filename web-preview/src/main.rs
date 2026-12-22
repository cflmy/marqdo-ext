//! `marqdo web` — the unique Web Tool: offline preview, check and handoff.
//!
//! The tool consumes only the public `marqdo-web-design` crate (fixed git
//! revision) and the CLI Analysis the design layer produces. It never parses
//! Markdown, never calls document `@exec` business functions, never opens the
//! network and never starts a server. Output is a static `file://` artifact with
//! a strict CSP, an inert prototype banner, escaped semantic HTML tables with
//! Microdata bindings, and deterministic staging→rename publication.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use marqdo_web_design::{
    audit_recoverability, audit_report_json, audit_report_text, export_experiment_bundle,
    handoff_relative_to, load, parse_ablation, parse_extractor, parse_query, project_semantics,
    semantic_flat_json, semantic_json, semantic_json_ld, semantic_markdown,
    verify_artifact_consistency, AblationConfig, ComponentDef, ContentBlock, Design, Error,
    ExperimentOptions, ExtractorKind, Instance, LoadConfig, Scenario, SemanticQuery, SemanticScope,
    Width,
};

const CSS: &str = r#"
:root{color-scheme:light dark}
*{box-sizing:border-box}
body{margin:0;font-family:system-ui,-apple-system,"Noto Sans CJK SC",sans-serif;background:#f7f7f8;color:#1d1d1f}
body[data-theme="dark"]{background:#151517;color:#e8e8ea}
header{position:sticky;top:0;background:#fff8e1;color:#5b4500;border-bottom:1px solid #e0c56b;padding:.6rem 1rem;font-weight:600}
body[data-theme="dark"] header{background:#3a2f00;color:#ffe08a;border-color:#6b5600}
main{padding:1rem;max-width:1200px;margin:0 auto}
.component{border:1px dashed #b9b9c0;border-radius:8px;padding:.75rem;margin:.5rem 0;background:rgba(255,255,255,.6);min-width:0;overflow-wrap:anywhere;word-break:break-word}
body[data-theme="dark"] .component{background:rgba(255,255,255,.04);border-color:#4a4a52}
.source{min-width:0;overflow-wrap:anywhere;word-break:break-word}
.grid{display:grid;gap:.75rem}
.content p,.content pre{margin:.4rem 0}
.table-wrap{overflow-x:auto;margin:.5rem 0;max-width:100%}
.semantic-table{width:100%;border-collapse:collapse;font-size:.95rem}
.semantic-table th,.semantic-table td{border:1px solid #c5c5cc;padding:.35rem .55rem;text-align:left;vertical-align:top}
.semantic-table th{background:#ededf2;font-weight:600}
body[data-theme="dark"] .semantic-table th,body[data-theme="dark"] .semantic-table td{border-color:#4a4a52}
body[data-theme="dark"] .semantic-table th{background:#25252c}
pre{overflow:auto;background:#f0f0f4;padding:.6rem;border-radius:6px;max-height:24rem;max-width:100%}
body[data-theme="dark"] pre{background:#232329}
button{margin:.25rem .35rem .25rem 0;padding:.35rem .7rem;border-radius:6px;border:1px solid #888;background:#fff;cursor:pointer}
body[data-theme="dark"] button{background:#2a2a31;color:#eee;border-color:#666}
.badge{display:inline-block;font-size:.75rem;padding:.1rem .45rem;border-radius:999px;background:#ffe08a;color:#3a2f00;margin-right:.4rem}
.summary{font-size:.8rem;color:#555;margin-top:2rem;border-top:1px solid #ccc;padding-top:.75rem;min-width:0;overflow-wrap:anywhere;word-break:break-word}
.summary ul{padding-left:1.25rem}
body[data-theme="dark"] .summary{color:#aaa;border-color:#444}
.hidden{display:none}
"#;

const CSS_MEDIA: &str =
    "@media (max-width:768px){.grid{grid-template-columns:minmax(0,1fr) !important}}\n";

const SCRIPT: &str = r#"
(function(){
  function setup(root){
    var panels = root.querySelectorAll('[data-scenario-panel]');
    function show(state){
      panels.forEach(function(panel){
        panel.classList.toggle('hidden', panel.getAttribute('data-scenario-panel') !== state);
      });
      root.setAttribute('data-current-state', state);
    }
    root.querySelectorAll('button[data-next]').forEach(function(button){
      button.addEventListener('click', function(){
        show(button.getAttribute('data-next'));
      });
    });
    var reset = root.querySelector('button[data-reset]');
    if(reset){ reset.addEventListener('click', function(){ show(root.getAttribute('data-initial-state')); }); }
  }
  document.querySelectorAll('[data-scenario]').forEach(setup);
})();
"#;

enum CliAction {
    Version,
    Run(Box<Args>),
}

struct Args {
    command: String,
    entry: String,
    unit: String,
    root: Option<String>,
    out: Option<String>,
    theme: String,
    semantic_audit: bool,
    emit_semantic: bool,
    queries: Vec<String>,
    extractor: String,
    fail_on_loss: bool,
    format: String,
    semantic_format: String,
    max_bytes: Option<usize>,
    ablations: Vec<String>,
    noise_level: u8,
    timing: bool,
    verify_artifact: Option<String>,
}

fn require_value(rest: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    *index += 1;
    rest.get(*index)
        .cloned()
        .ok_or_else(|| format!("{flag} requires a value"))
}

fn parse_args_from(items: impl IntoIterator<Item = String>) -> Result<CliAction, String> {
    let mut argv = items.into_iter();
    let Some(command) = argv.next() else {
        return Err(
            "usage: web <check|preview|handoff> ENTRY --unit ANCHOR [--root DIR] [--out PATH]"
                .into(),
        );
    };
    if matches!(command.as_str(), "--version" | "-V") {
        return Ok(CliAction::Version);
    }
    if !matches!(command.as_str(), "check" | "preview" | "handoff") {
        return Err(format!(
            "unknown web subcommand {command:?}; expected check|preview|handoff|--version"
        ));
    }
    let mut entry = None;
    let mut unit = None;
    let mut root = None;
    let mut out = None;
    let mut theme = "light".to_string();
    let mut semantic_audit = false;
    let mut emit_semantic = false;
    let mut queries = Vec::new();
    let mut extractor = "all".to_string();
    let mut fail_on_loss = false;
    let mut format = "text".to_string();
    let mut semantic_format = "handoff".to_string();
    let mut max_bytes = None;
    let mut ablations = Vec::new();
    let mut noise_level = 1u8;
    let mut timing = false;
    let mut verify_artifact = None;

    let rest: Vec<String> = argv.collect();
    let mut index = 0;
    while index < rest.len() {
        let item = rest[index].as_str();
        match item {
            "--unit" => unit = Some(require_value(&rest, &mut index, "--unit")?),
            "--root" => root = Some(require_value(&rest, &mut index, "--root")?),
            "--out" => out = Some(require_value(&rest, &mut index, "--out")?),
            "--theme" => theme = require_value(&rest, &mut index, "--theme")?,
            "--semantic-audit" => semantic_audit = true,
            "--emit-semantic" => emit_semantic = true,
            "--query" => queries.push(require_value(&rest, &mut index, "--query")?),
            "--extractor" => extractor = require_value(&rest, &mut index, "--extractor")?,
            "--fail-on-loss" => fail_on_loss = true,
            "--format" => format = require_value(&rest, &mut index, "--format")?,
            "--semantic-format" => {
                semantic_format = require_value(&rest, &mut index, "--semantic-format")?
            }
            "--ablate" => ablations.push(require_value(&rest, &mut index, "--ablate")?),
            "--noise-level" => {
                let raw = require_value(&rest, &mut index, "--noise-level")?;
                let parsed: u8 = raw
                    .parse()
                    .map_err(|_| format!("--noise-level must be 0, 1 or 2, got {raw:?}"))?;
                if parsed > 2 {
                    return Err("--noise-level must be 0, 1 or 2".into());
                }
                noise_level = parsed;
            }
            "--timing" => timing = true,
            "--verify-artifact" => {
                verify_artifact = Some(require_value(&rest, &mut index, "--verify-artifact")?)
            }
            "--max-bytes" => {
                let raw = require_value(&rest, &mut index, "--max-bytes")?;
                let parsed: usize = raw
                    .parse()
                    .map_err(|_| format!("--max-bytes must be a positive integer, got {raw:?}"))?;
                if parsed == 0 {
                    return Err("--max-bytes must be greater than 0".into());
                }
                max_bytes = Some(parsed);
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option {other:?}"));
            }
            other => {
                if entry.is_some() {
                    return Err("exactly one ENTRY is required".into());
                }
                entry = Some(other.to_string());
            }
        }
        index += 1;
    }
    if !matches!(theme.as_str(), "light" | "dark") {
        return Err("--theme must be light or dark".into());
    }
    if !matches!(format.as_str(), "text" | "json") {
        return Err("--format must be text or json".into());
    }
    if !matches!(
        semantic_format.as_str(),
        "handoff" | "markdown" | "json" | "json-ld" | "flat-json" | "benchmark-json"
    ) {
        return Err(
            "--semantic-format must be handoff, markdown, json, json-ld, flat-json or benchmark-json"
                .into(),
        );
    }
    Ok(CliAction::Run(Box::new(Args {
        command,
        entry: entry.ok_or("missing ENTRY")?,
        unit: unit.ok_or("--unit ANCHOR is required")?,
        root,
        out,
        theme,
        semantic_audit,
        emit_semantic,
        queries,
        extractor,
        fail_on_loss,
        format,
        semantic_format,
        max_bytes,
        ablations,
        noise_level,
        timing,
        verify_artifact,
    })))
}

fn hex_escape(value: &str) -> String {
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

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut value = 0u32;
        for (index, byte) in chunk.iter().enumerate() {
            value |= u32::from(*byte) << (16 - 8 * index);
        }
        out.push(ALPHABET[((value >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((value >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn csp_hash(content: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    sha256_b64(content.as_bytes()).unwrap_or_else(|| {
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        format!("sha256-{}", hasher.finish())
    })
}

fn sha256_b64(bytes: &[u8]) -> Option<String> {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = bytes.to_vec();
    let bit_len = (bytes.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in message.chunks(64) {
        let mut w = [0u32; 64];
        for index in 0..16 {
            w[index] = u32::from_be_bytes([
                chunk[4 * index],
                chunk[4 * index + 1],
                chunk[4 * index + 2],
                chunk[4 * index + 3],
            ]);
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7)
                ^ w[index - 15].rotate_right(18)
                ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17)
                ^ w[index - 2].rotate_right(19)
                ^ (w[index - 2] >> 10);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut digest = Vec::new();
    for word in h {
        digest.extend_from_slice(&word.to_be_bytes());
    }
    Some(base64(&digest))
}

fn render_blocks(blocks: &[ContentBlock], source_path: &str, source_anchor: &str) -> String {
    let mut out = String::new();
    let mut current_heading: Option<String> = None;
    let mut table_index = 0usize;
    for block in blocks {
        let text = hex_escape(&block.text);
        match block.kind.as_str() {
            "paragraph" => out.push_str(&format!("<p>{text}</p>\n")),
            "heading" => {
                let cleaned = block
                    .text
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_start_matches('#')
                    .trim();
                if !cleaned.is_empty() {
                    current_heading = Some(cleaned.to_string());
                }
                out.push_str(&format!("<h3>{text}</h3>\n"));
            }
            "table" => {
                if let Some(table) = &block.table {
                    table_index += 1;
                    let entity_name = current_heading
                        .clone()
                        .unwrap_or_else(|| format!("{source_anchor}.table_{table_index}"));
                    out.push_str(&format!(
                        "<div class=\"table-wrap\"><table class=\"semantic-table\" data-entity=\"{}\" data-source=\"{}\" data-anchor=\"{}\" itemscope itemtype=\"https://schema.org/Dataset\"><thead><tr>",
                        hex_escape(&entity_name),
                        hex_escape(source_path),
                        hex_escape(source_anchor)
                    ));
                    for header in &table.headers {
                        out.push_str(&format!("<th scope=\"col\">{}</th>", hex_escape(header)));
                    }
                    out.push_str("</tr></thead><tbody>");
                    for row in &table.rows {
                        let record_key = row.first().map(|c| c.text.as_str()).unwrap_or("");
                        out.push_str(&format!(
                            "<tr data-record-key=\"{}\" itemscope itemtype=\"https://schema.org/Thing\">",
                            hex_escape(record_key)
                        ));
                        for (header, cell) in table.headers.iter().zip(row.iter()) {
                            let h_esc = hex_escape(header);
                            out.push_str(&format!(
                                "<td data-field=\"{h_esc}\" itemprop=\"{h_esc}\">{}</td>",
                                hex_escape(&cell.text)
                            ));
                        }
                        out.push_str("</tr>");
                    }
                    out.push_str("</tbody></table></div>\n");
                } else {
                    out.push_str(&format!("<pre>{text}</pre>\n"));
                }
            }
            "list" | "code" | "quote" => out.push_str(&format!("<pre>{text}</pre>\n")),
            _ => out.push_str(&format!("<p class=\"inert\">{text}</p>\n")),
        }
    }
    out
}

fn slot_columns(definition: &ComponentDef, row: u32) -> String {
    definition
        .slots
        .iter()
        .filter(|slot| slot.row == row)
        .map(|slot| match slot.width {
            Width::Auto => "minmax(0,auto)".to_string(),
            Width::Fr(value) => format!("minmax(0,{value}fr)"),
            Width::Px(value) => format!("minmax(0,{value}px)"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn register_grid_class(grid_rules: &mut Vec<String>, columns: String) -> String {
    if let Some(idx) = grid_rules.iter().position(|existing| existing == &columns) {
        format!("grid-c{idx}")
    } else {
        let idx = grid_rules.len();
        grid_rules.push(columns);
        format!("grid-c{idx}")
    }
}

fn render_instance(
    design: &Design,
    instance: &Instance,
    instance_by_id: &BTreeMap<String, &Instance>,
    grid_rules: &mut Vec<String>,
    depth: usize,
) -> Result<String, String> {
    if depth > 40 {
        return Err("instance rendering depth exceeded".into());
    }
    let definition = design
        .definitions
        .get(&instance.definition)
        .ok_or_else(|| format!("missing definition {}", instance.definition))?;
    let mut out = format!(
        "<section class=\"component\" data-instance=\"{}\" data-definition=\"{}\" data-source=\"{}\" data-anchor=\"{}\">\n",
        hex_escape(&instance.id),
        hex_escape(&definition.key),
        hex_escape(&definition.source.path),
        hex_escape(&definition.source.anchor)
    );
    out.push_str(&format!(
        "<div class=\"source\"><span class=\"badge\">原型</span>{}#{} </div>\n",
        hex_escape(&definition.source.path),
        hex_escape(&definition.source.anchor)
    ));
    if !definition.content.is_empty() {
        out.push_str("<div class=\"content\">");
        out.push_str(&render_blocks(
            &definition.content,
            &definition.source.path,
            &definition.source.anchor,
        ));
        out.push_str("</div>\n");
    }
    let rows: Vec<u32> = {
        let mut rows: Vec<u32> = definition.slots.iter().map(|slot| slot.row).collect();
        rows.sort_unstable();
        rows.dedup();
        rows
    };
    for row in rows {
        let columns = slot_columns(definition, row);
        let grid_class = register_grid_class(grid_rules, columns);
        out.push_str(&format!("<div class=\"grid {grid_class}\">\n"));
        for slot in definition.slots.iter().filter(|slot| slot.row == row) {
            let child_id = format!("{}/{}", instance.id, slot.slot);
            let child = instance_by_id
                .get(&child_id)
                .ok_or_else(|| format!("missing child instance {child_id}"))?;
            out.push_str(&render_instance(
                design,
                child,
                instance_by_id,
                grid_rules,
                depth + 1,
            )?);
        }
        out.push_str("</div>\n");
    }
    if let Some(scenario_markup) = render_scenarios(instance, definition) {
        out.push_str(&scenario_markup);
    }
    out.push_str("</section>\n");
    Ok(out)
}

fn render_scenarios(instance: &Instance, definition: &ComponentDef) -> Option<String> {
    if definition.scenarios.is_empty() {
        return None;
    }
    let initial = definition
        .scenarios
        .iter()
        .find(|scene| scene.initial)
        .map(|scene| scene.state.clone())
        .unwrap_or_default();
    let mut out = format!(
        "<div class=\"scenario\" data-scenario data-initial-state=\"{}\" data-current-state=\"{}\">\n",
        hex_escape(&initial),
        hex_escape(&initial)
    );
    for scene in &definition.scenarios {
        let hidden = if scene.state == initial {
            ""
        } else {
            " hidden"
        };
        out.push_str(&format!(
            "<div class=\"scenario-panel{hidden}\" data-scenario-panel=\"{}\">\n",
            hex_escape(&scene.state)
        ));
        out.push_str(&render_blocks(
            &scene.content_blocks,
            &scene.content.path,
            &scene.content.anchor,
        ));
        for interaction in definition
            .interactions
            .iter()
            .filter(|interaction| interaction.current == scene.state)
        {
            out.push_str(&format!(
                "<button type=\"button\" data-next=\"{}\">模拟：{}</button>\n",
                hex_escape(&interaction.next),
                hex_escape(&interaction.event)
            ));
        }
        out.push_str("</div>\n");
    }
    out.push_str("<button type=\"button\" data-reset>重置原型</button>\n");
    let _ = instance;
    out.push_str("</div>\n");
    Some(out)
}

fn render(design: &Design, theme: &str) -> Result<String, String> {
    let mut instance_by_id: BTreeMap<String, &Instance> = BTreeMap::new();
    for instance in &design.instances {
        instance_by_id.insert(instance.id.clone(), instance);
    }
    let root = instance_by_id
        .get("root")
        .ok_or_else(|| "design has no root instance".to_string())?;
    let mut grid_rules = Vec::new();
    let mut body = render_instance(design, root, &instance_by_id, &mut grid_rules, 0)?;
    let mut summary =
        String::from("<div class=\"summary\">\n<strong>本轮构建摘要</strong>\n<ul>\n");
    summary.push_str(&format!("<li>root: {}</li>\n", hex_escape(&design.root)));
    for source in &design.sources {
        summary.push_str(&format!(
            "<li>{} sha256:{}</li>\n",
            hex_escape(&source.path),
            hex_escape(&source.source_digest)
        ));
    }
    summary.push_str("</ul>\n<p>原型 / 模拟：不连接网络、不执行文档 @exec 业务函数、不代表生产站点。</p>\n</div>\n");
    body.push_str(&summary);
    let mut full_css = String::from(CSS);
    for (idx, columns) in grid_rules.iter().enumerate() {
        full_css.push_str(&format!(
            ".grid-c{idx}{{grid-template-columns:{columns}}}\n"
        ));
    }
    full_css.push_str(CSS_MEDIA);
    let style_hash = csp_hash(&full_css);
    let script_hash = csp_hash(SCRIPT);
    let csp = format!(
        "default-src 'none'; style-src 'sha256-{style_hash}'; script-src 'sha256-{script_hash}'; img-src 'self'; connect-src 'none'; form-action 'none'; base-uri 'none'"
    );
    Ok(format!(
        "<!DOCTYPE html>\n<html lang=\"zh-CN\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><meta http-equiv=\"Content-Security-Policy\" content=\"{csp}\"><title>Marqdo Web 原型预览</title><style>{full_css}</style></head><body data-theme=\"{theme}\"><header>原型 / 模拟：本地离线预览，不连接网络，不代表生产站点</header><main>{body}</main><script>{SCRIPT}</script></body></html>\n"
    ))
}

fn diagnostic_text(error: &Error) -> (u8, String) {
    let (code, diagnostics) = match error {
        Error::Engine(items) => (2u8, items),
        Error::Design(items) => (1u8, items),
    };
    let mut text = String::new();
    for diagnostic in diagnostics {
        text.push_str(&format!(
            "{} [{:?}] {}",
            diagnostic.code, diagnostic.severity, diagnostic.message
        ));
        if let Some(path) = &diagnostic.path {
            text.push_str(&format!(" at {path}"));
        }
        if let Some(span) = &diagnostic.span {
            text.push_str(&format!(" [{}..{}]", span.start, span.end));
        }
        text.push('\n');
    }
    (code, text)
}

fn parse_queries(raw: &[String]) -> Result<Vec<SemanticQuery>, (u8, String)> {
    let mut out = Vec::with_capacity(raw.len());
    for spec in raw {
        match parse_query(spec) {
            Ok(q) => out.push(q),
            Err(diag) => return Err(diagnostic_text(&Error::Design(vec![diag]))),
        }
    }
    Ok(out)
}

fn parse_ablations(raw: &[String]) -> Result<AblationConfig, (u8, String)> {
    let mut cfg = AblationConfig::default();
    for name in raw {
        match parse_ablation(name) {
            Ok(flag) => cfg.apply(flag),
            Err(diag) => return Err(diagnostic_text(&Error::Design(vec![diag]))),
        }
    }
    Ok(cfg)
}

fn design_load(args: &Args) -> Result<Design, (u8, String)> {
    let cli = std::env::var("MARQDO_BIN")
        .map(PathBuf::from)
        .map_err(|_| {
            (
                2u8,
                "MARQDO_BIN must name the verified marqdo executable\n".to_string(),
            )
        })?;
    let entry = PathBuf::from(&args.entry);
    let root = args
        .root
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| entry.parent().unwrap_or(Path::new(".")).to_path_buf());
    let config = LoadConfig::new(cli, entry, args.unit.clone(), root);
    load(&config).map_err(|error| diagnostic_text(&error))
}

fn staging_for(out: &Path) -> Result<PathBuf, String> {
    let parent = out
        .parent()
        .ok_or_else(|| "output path has no parent".to_string())?;
    if !parent.is_dir() {
        return Err(format!(
            "output parent is not a directory: {}",
            parent.display()
        ));
    }
    if out.exists() {
        return Err(format!("output already exists: {}", out.display()));
    }
    if out
        .symlink_metadata()
        .map(|meta| meta.file_type().is_symlink())
        .unwrap_or(false)
    {
        return Err(format!("output is a symbolic link: {}", out.display()));
    }
    let staging = parent.join(format!(".web-staging-{}", std::process::id()));
    if staging.exists() {
        fs::remove_dir_all(&staging).map_err(|error| format!("cannot reset staging: {error}"))?;
    }
    fs::create_dir(&staging).map_err(|error| format!("cannot create staging: {error}"))?;
    Ok(staging)
}

fn publish(staging: &Path, out: &Path) -> Result<(), String> {
    fs::rename(staging, out).map_err(|error| format!("cannot publish artifact: {error}"))
}

fn run_check(args: &Args) -> ExitCode {
    let t_start = Instant::now();
    let design = match design_load(args) {
        Ok(design) => design,
        Err((code, text)) => {
            eprint!("{text}");
            return ExitCode::from(code);
        }
    };
    let load_us = t_start.elapsed().as_micros();

    if let Some(artifact_path) = &args.verify_artifact {
        let content = match fs::read_to_string(artifact_path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("web check: error: cannot read artifact {artifact_path:?}: {error}");
                return ExitCode::from(2);
            }
        };
        let report = verify_artifact_consistency(&design, &content);
        if args.format == "json" {
            match serde_json::to_string_pretty(&report) {
                Ok(json) => println!("{json}"),
                Err(error) => {
                    eprintln!("web check: error: cannot serialize drift report: {error}");
                    return ExitCode::from(2);
                }
            }
        } else {
            println!(
                "artifact-drift kind={} consistent={} design_id_matched={} missing_entities={} missing_records={} missing_fields={}",
                report.artifact_kind,
                report.consistent,
                report.design_id_matched,
                report.missing_entities.len(),
                report.missing_records.len(),
                report.missing_fields.len()
            );
            for diag in &report.diagnostics {
                eprintln!("{} [{:?}] {}", diag.code, diag.severity, diag.message);
            }
        }
        if args.timing {
            eprintln!(
                "timing_us: load={load_us} verify={}",
                t_start.elapsed().as_micros().saturating_sub(load_us)
            );
        }
        return if report.consistent {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }

    if !args.semantic_audit {
        println!(
            "design {} definitions={} instances={} sources={}",
            design.root,
            design.definitions.len(),
            design.instances.len(),
            design.sources.len()
        );
        if args.timing {
            eprintln!("timing_us: load={load_us}");
        }
        return ExitCode::SUCCESS;
    }

    let queries = match parse_queries(&args.queries) {
        Ok(q) => q,
        Err((code, text)) => {
            eprint!("{text}");
            return ExitCode::from(code);
        }
    };
    let selected_extractor = match parse_extractor(&args.extractor) {
        Ok(ext) => ext,
        Err(diag) => {
            let (code, text) = diagnostic_text(&Error::Design(vec![diag]));
            eprint!("{text}");
            return ExitCode::from(code);
        }
    };
    let t_audit = Instant::now();
    let report = match audit_recoverability(&design, &queries) {
        Ok(report) => report,
        Err(error) => {
            let (code, text) = diagnostic_text(&error);
            eprint!("{text}");
            return ExitCode::from(code);
        }
    };
    let audit_us = t_audit.elapsed().as_micros();
    let output = if args.format == "json" {
        match audit_report_json(&report) {
            Ok(json) => json,
            Err(error) => {
                let (code, text) = diagnostic_text(&error);
                eprint!("{text}");
                return ExitCode::from(code);
            }
        }
    } else {
        audit_report_text(&report)
    };
    print!("{output}");
    if !output.ends_with('\n') {
        println!();
    }
    if args.timing {
        eprintln!("timing_us: load={load_us} audit={audit_us}");
    }

    let preserved_or_dom_loss = report.summaries.iter().any(|s| {
        matches!(
            s.extractor,
            ExtractorKind::PreservedProjection | ExtractorKind::SemanticDom
        ) && s.unrecoverable > 0
    });
    let selected_loss = args.fail_on_loss
        && report.summaries.iter().any(|s| {
            selected_extractor.map(|e| s.extractor == e).unwrap_or(true) && s.unrecoverable > 0
        });
    if preserved_or_dom_loss || selected_loss {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn run_preview(args: &Args) -> ExitCode {
    let Some(out) = &args.out else {
        return ExitCode::from(2);
    };
    let design = match design_load(args) {
        Ok(design) => design,
        Err((code, text)) => {
            eprint!("{text}");
            return ExitCode::from(code);
        }
    };
    let semantic_artifacts = if args.emit_semantic {
        let queries = match parse_queries(&args.queries) {
            Ok(q) => q,
            Err((code, text)) => {
                eprint!("{text}");
                return ExitCode::from(code);
            }
        };
        let ablations = match parse_ablations(&args.ablations) {
            Ok(a) => a,
            Err((code, text)) => {
                eprint!("{text}");
                return ExitCode::from(code);
            }
        };
        let scope = SemanticScope {
            queries,
            max_bytes: args.max_bytes,
            include_unverifiable_markers: true,
            ablations,
        };
        let projection = match project_semantics(&design, &scope) {
            Ok(proj) => proj,
            Err(error) => {
                let (code, text) = diagnostic_text(&error);
                eprint!("{text}");
                return ExitCode::from(code);
            }
        };
        let md = semantic_markdown(&projection);
        let json = match semantic_json(&projection) {
            Ok(j) => j,
            Err(error) => {
                let (code, text) = diagnostic_text(&error);
                eprint!("{text}");
                return ExitCode::from(code);
            }
        };
        if md.len() > 4 * 1024 * 1024 || json.len() > 4 * 1024 * 1024 {
            eprintln!("web preview: error: semantic artifact exceeds the 4 MiB budget");
            return ExitCode::from(2);
        }
        Some((md, json))
    } else {
        None
    };

    let html = match render(&design, &args.theme) {
        Ok(html) => html,
        Err(error) => {
            eprintln!("web preview: error: {error}");
            return ExitCode::from(2);
        }
    };
    if html.len() > 4 * 1024 * 1024 {
        eprintln!("web preview: error: rendered HTML exceeds the 4 MiB budget");
        return ExitCode::from(2);
    }
    let out = PathBuf::from(out);
    let staging = match staging_for(&out) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("web preview: error: {error}");
            return ExitCode::from(2);
        }
    };
    if let Err(error) = fs::write(staging.join("index.html"), html) {
        eprintln!("web preview: error: cannot write index.html: {error}");
        let _ = fs::remove_dir_all(&staging);
        return ExitCode::from(2);
    }
    if let Some((md, json)) = semantic_artifacts {
        if let Err(error) = fs::write(staging.join("semantic.md"), md) {
            eprintln!("web preview: error: cannot write semantic.md: {error}");
            let _ = fs::remove_dir_all(&staging);
            return ExitCode::from(2);
        }
        if let Err(error) = fs::write(staging.join("semantic.json"), json) {
            eprintln!("web preview: error: cannot write semantic.json: {error}");
            let _ = fs::remove_dir_all(&staging);
            return ExitCode::from(2);
        }
    }
    if let Err(error) = publish(&staging, &out) {
        eprintln!("web preview: error: {error}");
        let _ = fs::remove_dir_all(&staging);
        return ExitCode::from(2);
    }
    println!("preview {} (theme {})", out.display(), args.theme);
    ExitCode::SUCCESS
}

fn run_handoff(args: &Args) -> ExitCode {
    let Some(out) = &args.out else {
        return ExitCode::from(2);
    };
    let design = match design_load(args) {
        Ok(design) => design,
        Err((code, text)) => {
            eprint!("{text}");
            return ExitCode::from(code);
        }
    };
    let out = PathBuf::from(out);
    let base = out
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let base = base.canonicalize().unwrap_or(base);
    let text = match args.semantic_format.as_str() {
        "handoff" => handoff_relative_to(&design, &base),
        "benchmark-json" => {
            let queries = match parse_queries(&args.queries) {
                Ok(q) => q,
                Err((code, text)) => {
                    eprint!("{text}");
                    return ExitCode::from(code);
                }
            };
            let bundle = match export_experiment_bundle(
                &design,
                &queries,
                &ExperimentOptions {
                    noise_level: args.noise_level,
                },
            ) {
                Ok(b) => b,
                Err(error) => {
                    let (code, text) = diagnostic_text(&error);
                    eprint!("{text}");
                    return ExitCode::from(code);
                }
            };
            match serde_json::to_string_pretty(&bundle) {
                Ok(json) => json,
                Err(error) => {
                    eprintln!("web handoff: error: cannot serialize benchmark bundle: {error}");
                    return ExitCode::from(2);
                }
            }
        }
        "markdown" | "json" | "json-ld" | "flat-json" => {
            let queries = match parse_queries(&args.queries) {
                Ok(q) => q,
                Err((code, text)) => {
                    eprint!("{text}");
                    return ExitCode::from(code);
                }
            };
            let ablations = match parse_ablations(&args.ablations) {
                Ok(a) => a,
                Err((code, text)) => {
                    eprint!("{text}");
                    return ExitCode::from(code);
                }
            };
            let scope = SemanticScope {
                queries,
                max_bytes: args.max_bytes,
                include_unverifiable_markers: true,
                ablations,
            };
            let projection = match project_semantics(&design, &scope) {
                Ok(proj) => proj,
                Err(error) => {
                    let (code, text) = diagnostic_text(&error);
                    eprint!("{text}");
                    return ExitCode::from(code);
                }
            };
            let res = match args.semantic_format.as_str() {
                "markdown" => Ok(semantic_markdown(&projection)),
                "json" => semantic_json(&projection),
                "json-ld" => semantic_json_ld(&projection),
                "flat-json" => semantic_flat_json(&projection),
                _ => return ExitCode::from(2),
            };
            match res {
                Ok(content) => content,
                Err(error) => {
                    let (code, text) = diagnostic_text(&error);
                    eprint!("{text}");
                    return ExitCode::from(code);
                }
            }
        }
        _ => return ExitCode::from(2),
    };
    if text.len() > 4 * 1024 * 1024 {
        eprintln!("web handoff: error: handoff exceeds the 4 MiB budget");
        return ExitCode::from(2);
    }
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            eprintln!("web handoff: error: output parent is not a directory");
            return ExitCode::from(2);
        }
    }
    if out.exists() {
        eprintln!(
            "web handoff: error: output already exists: {}",
            out.display()
        );
        return ExitCode::from(2);
    }
    let staging = match staging_for(&out) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("web handoff: error: {error}");
            return ExitCode::from(2);
        }
    };
    let staging_file = staging.join("handoff.md");
    if let Err(error) = fs::write(&staging_file, text) {
        eprintln!("web handoff: error: cannot write handoff: {error}");
        let _ = fs::remove_dir_all(&staging);
        return ExitCode::from(2);
    }
    if let Err(error) = fs::rename(&staging_file, &out) {
        eprintln!("web handoff: error: cannot publish handoff: {error}");
        let _ = fs::remove_dir_all(&staging);
        return ExitCode::from(2);
    }
    let _ = fs::remove_dir_all(&staging);
    println!("handoff {}", out.display());
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let action = match parse_args_from(std::env::args().skip(1)) {
        Ok(action) => action,
        Err(error) => {
            eprintln!("web: {error}");
            return ExitCode::from(2);
        }
    };
    match action {
        CliAction::Version => {
            println!("marqdo-web-preview {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        CliAction::Run(args) => match args.command.as_str() {
            "check" => run_check(&args),
            "preview" => run_preview(&args),
            "handoff" => run_handoff(&args),
            _ => ExitCode::from(2),
        },
    }
}

#[allow(dead_code)]
fn _scenario_state(scenario: &Scenario) -> String {
    scenario.state.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use marqdo_web_design::{ContentCell, ContentTable};

    #[test]
    fn parses_version_and_experiment_flags() {
        let ver = parse_args_from(["--version".to_string()]).expect("version flag");
        assert!(matches!(ver, CliAction::Version));

        let ver_short = parse_args_from(["-V".to_string()]).expect("short version flag");
        assert!(matches!(ver_short, CliAction::Version));

        let action = parse_args_from([
            "handoff".into(),
            "index.mq.md".into(),
            "--unit".into(),
            "商品详情页".into(),
            "--semantic-format".into(),
            "benchmark-json".into(),
            "--noise-level".into(),
            "2".into(),
            "--ablate".into(),
            "provenance".into(),
            "--timing".into(),
        ])
        .expect("parse experiment args");
        let CliAction::Run(args) = action else {
            panic!("expected Run");
        };
        assert_eq!(args.semantic_format, "benchmark-json");
        assert_eq!(args.noise_level, 2);
        assert_eq!(args.ablations, vec!["provenance"]);
        assert!(args.timing);

        assert!(parse_args_from([
            "handoff".into(),
            "index.mq.md".into(),
            "--unit".into(),
            "a".into(),
            "--noise-level".into(),
            "5".into(),
        ])
        .is_err());
    }

    #[test]
    fn escapes_html_and_renders_semantic_table_with_microdata() {
        assert_eq!(hex_escape("<script>\"'&"), "&lt;script&gt;&quot;&#39;&amp;");
        let blocks = vec![
            ContentBlock {
                kind: "heading".into(),
                text: "#### 规格价格表".into(),
                span: (0, 20),
                links: Vec::new(),
                table: None,
            },
            ContentBlock {
                kind: "table".into(),
                text: "| 规格 | 价格 |".into(),
                span: (21, 60),
                links: Vec::new(),
                table: Some(ContentTable {
                    headers: vec!["规格".into(), "价格".into()],
                    rows: vec![vec![
                        ContentCell {
                            text: "256GB".into(),
                            span: (0, 5),
                        },
                        ContentCell {
                            text: "¥4499".into(),
                            span: (6, 12),
                        },
                    ]],
                    span: (21, 60),
                }),
            },
        ];
        let html = render_blocks(&blocks, "variants.mq.md", "规格价格卡");
        assert!(html.contains("class=\"semantic-table\""));
        assert!(html.contains("itemscope itemtype=\"https://schema.org/Dataset\""));
        assert!(html.contains("data-entity=\"规格价格表\""));
        assert!(html.contains("data-record-key=\"256GB\""));
        assert!(html.contains("itemprop=\"价格\""));
        assert!(html.contains("¥4499"));
    }

    #[test]
    fn renders_grid_classes_without_inline_styles_and_valid_csp_hash() {
        use marqdo_web_design::diagnostic::Span;
        use marqdo_web_design::{ChildSlot, SourceRef};
        let make_source = |path: &str, anchor: &str| SourceRef {
            path: path.into(),
            module_id: path.into(),
            unit_id: anchor.into(),
            unit_path: vec![anchor.into()],
            anchor: anchor.into(),
            source_digest: "abc".into(),
            span: Span { start: 0, end: 1 },
        };
        let mut definitions = BTreeMap::new();
        definitions.insert(
            "root".to_string(),
            ComponentDef {
                key: "root".into(),
                source: make_source("index.mq.md", "页"),
                slots: vec![
                    ChildSlot {
                        row: 1,
                        slot: "a".into(),
                        target: "leaf".into(),
                        width: Width::Fr(2),
                        span: Span { start: 0, end: 1 },
                    },
                    ChildSlot {
                        row: 1,
                        slot: "b".into(),
                        target: "leaf".into(),
                        width: Width::Fr(1),
                        span: Span { start: 0, end: 1 },
                    },
                ],
                content: Vec::new(),
                inputs: Vec::new(),
                events: Vec::new(),
                scenarios: Vec::new(),
                interactions: Vec::new(),
                dependencies: Vec::new(),
                acceptance: None,
            },
        );
        definitions.insert(
            "leaf".to_string(),
            ComponentDef {
                key: "leaf".into(),
                source: make_source("leaf.mq.md", "叶"),
                slots: Vec::new(),
                content: Vec::new(),
                inputs: Vec::new(),
                events: Vec::new(),
                scenarios: Vec::new(),
                interactions: Vec::new(),
                dependencies: Vec::new(),
                acceptance: None,
            },
        );
        let design = Design {
            root: "index.mq.md".into(),
            root_dir: PathBuf::from("."),
            definitions,
            instances: vec![
                Instance {
                    id: "root".into(),
                    definition: "root".into(),
                },
                Instance {
                    id: "root/a".into(),
                    definition: "leaf".into(),
                },
                Instance {
                    id: "root/b".into(),
                    definition: "leaf".into(),
                },
            ],
            sources: Vec::new(),
        };
        let html = render(&design, "light").expect("render html");
        assert!(
            !html.contains(" style=\""),
            "must not emit inline style attr"
        );
        assert!(html.contains("class=\"grid grid-c0\""));
        assert!(html.contains(".grid-c0{grid-template-columns:minmax(0,2fr) minmax(0,1fr)}"));
        assert!(html.contains("overflow-wrap:anywhere"));
        let style_start = html.find("<style>").unwrap() + "<style>".len();
        let style_end = html[style_start..].find("</style>").unwrap() + style_start;
        let css_body = &html[style_start..style_end];
        let expected_hash = csp_hash(css_body);
        assert!(html.contains(&format!("style-src 'sha256-{expected_hash}'")));
    }
}
