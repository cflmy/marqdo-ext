//! Contract tests for Web semantic recoverability detection, provenance,
//! E1/E2/E3/E4 experiment export, ablations, artifact drift verification, and
//! cost-constrained projection against the real verified CLI (`MARQDO_BIN`).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use marqdo_web_design::{
    audit_recoverability, audit_report_json, derive_default_queries, export_experiment_bundle,
    extract_semantics, load, parse_ablation, parse_extractor, parse_query, project_semantics,
    semantic_flat_json, semantic_html_fragment, semantic_json, semantic_json_ld, semantic_markdown,
    verify_artifact_consistency, AblationConfig, AblationFlag, Error, ExperimentOptions,
    ExtractorKind, LoadConfig, SemanticScope, UnverifiableKind,
};

static UNIQUE: AtomicU64 = AtomicU64::new(0);

fn cli() -> PathBuf {
    PathBuf::from(
        std::env::var("MARQDO_BIN")
            .expect("set MARQDO_BIN to the verified marqdo executable for semantic tests"),
    )
}

struct TempProject {
    path: PathBuf,
}

impl TempProject {
    fn new() -> Self {
        let unique = UNIQUE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "marqdo-web-semantic-test-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.path.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn config(&self, entry: &str, unit: &str) -> LoadConfig {
        LoadConfig::new(cli(), self.path.join(entry), unit, self.path.clone())
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn product_project() -> TempProject {
    let project = TempProject::new();
    project.write(
        "index.mq.md",
        r#"# 商品页

## @knowledge 商品详情页

### 组件

| 行 | 槽 | 组件 | 宽度 |
| --- | --- | --- | --- |
| 1 | variants | [规格价格卡](components/variants.mq.md#规格价格卡) | 2fr |
| 1 | status | [购买状态栏](components/status.mq.md#购买状态栏) | 1fr |
"#,
    );
    project.write(
        "components/variants.mq.md",
        r#"# 规格与价格

## @knowledge 规格价格卡

### 内容

#### 规格价格表

| 规格 | 价格 | 库存 |
| --- | --- | --- |
| 128GB | ¥3999 | 缺货 |
| 256GB | ¥4499 | 有货 |
| 512GB | ¥5299 | 有货 |

#### 保修与备注

这是一段自由散文描述，不包含结构化字段绑定。

<div class="stock-dot">●</div>

```js
console.log("unverifiable dynamic stock script");
```
"#,
    );
    project.write(
        "components/status.mq.md",
        r#"# 购买状态

## @knowledge 购买状态栏

### 场景

| 状态 | 内容 | 初始 |
| --- | --- | --- |
| in_stock | [有货提示](#有货样例) | true |
| out_of_stock | [缺货提示](#缺货样例) | false |

### 交互

| 当前 | 事件 | 下一状态 |
| --- | --- | --- |
| in_stock | 切换缺货 | out_of_stock |
| out_of_stock | 恢复有货 | in_stock |

## @knowledge 有货样例

当前规格有货，可加入购物车（原型模拟）。

## @knowledge 缺货样例

当前规格暂时缺货（原型模拟）。
"#,
    );
    project
}

fn design_code(error: Error) -> &'static str {
    match error {
        Error::Design(items) => items[0].code,
        Error::Engine(items) => panic!("expected design error, got engine: {items:?}"),
    }
}

#[test]
fn detects_counterfactual_collision_across_six_extractors_with_metrics() {
    let project = product_project();
    let design = load(&project.config("index.mq.md", "商品详情页")).expect("load product design");
    let graph = extract_semantics(&design);
    assert_eq!(graph.entities.len(), 1);
    let entity = &graph.entities[0];
    assert_eq!(entity.name, "规格价格表");
    assert_eq!(entity.key_column, "规格");
    assert_eq!(entity.records.len(), 3);
    assert_eq!(entity.records[1].record_key, "256GB");
    assert_eq!(entity.records[1].field_value("价格"), Some("¥4499"));
    assert_eq!(entity.records[1].field_value("库存"), Some("有货"));

    let q_min = parse_query("min:规格价格表:价格:where:库存=有货").expect("parse min query");
    let report = audit_recoverability(&design, &[q_min]).expect("audit recoverability");
    assert_eq!(report.summaries.len(), 6);
    assert_eq!(report.metrics.entity_count, 1);
    assert_eq!(report.metrics.record_count, 3);
    assert_eq!(report.metrics.field_fact_count, 9);
    assert_eq!(report.metrics.scenario_component_count, 1);
    assert_eq!(report.counterfactual_pairs.len(), 1);

    let by_ext = |ext: ExtractorKind| {
        report
            .summaries
            .iter()
            .find(|s| s.extractor == ext)
            .unwrap()
    };
    assert_eq!(by_ext(ExtractorKind::ColumnFlattened).unrecoverable, 1);
    assert_eq!(by_ext(ExtractorKind::CssStripped).unrecoverable, 1);
    assert_eq!(by_ext(ExtractorKind::NaiveHtmlStrip).unrecoverable, 1);
    assert_eq!(by_ext(ExtractorKind::HtmlToMarkdown).unrecoverable, 0);
    assert_eq!(by_ext(ExtractorKind::SemanticDom).unrecoverable, 0);
    assert_eq!(by_ext(ExtractorKind::PreservedProjection).unrecoverable, 0);

    let matrix = &report.counterfactual_pairs[0].recoverable_by_extractor;
    assert_eq!(matrix.get("column_flattened"), Some(&false));
    assert_eq!(matrix.get("html_to_markdown"), Some(&true));
    assert_eq!(matrix.get("semantic_dom"), Some(&true));
    assert_eq!(matrix.get("preserved_projection"), Some(&true));

    let json = audit_report_json(&report).expect("serialize report json");
    assert!(json.contains("marqdo.web.semantic-report"));
    assert!(json.contains("counterfactual_pairs"));
    assert!(json.contains("4499"));
    assert!(json.contains("3999"));
}

#[test]
fn detects_scenario_collision_in_html_to_markdown_and_naive_extractors() {
    let project = product_project();
    let design = load(&project.config("index.mq.md", "商品详情页")).expect("load");
    let q_scene = parse_query("scenario:购买状态栏").expect("parse scenario query");
    let report = audit_recoverability(&design, &[q_scene]).expect("audit");

    for weak in [
        ExtractorKind::ColumnFlattened,
        ExtractorKind::CssStripped,
        ExtractorKind::NaiveHtmlStrip,
        ExtractorKind::HtmlToMarkdown,
    ] {
        let summary = report
            .summaries
            .iter()
            .find(|s| s.extractor == weak)
            .unwrap();
        assert_eq!(summary.unrecoverable, 1, "expected collision for {weak}");
    }
    for strong in [
        ExtractorKind::SemanticDom,
        ExtractorKind::PreservedProjection,
    ] {
        let summary = report
            .summaries
            .iter()
            .find(|s| s.extractor == strong)
            .unwrap();
        assert_eq!(
            summary.unrecoverable, 0,
            "expected recoverable for {strong}"
        );
        assert_eq!(summary.recoverable, 1);
    }
}

#[test]
fn derives_default_queries_and_marks_unverifiable_regions() {
    let project = product_project();
    let design = load(&project.config("index.mq.md", "商品详情页")).expect("load");
    let graph = extract_semantics(&design);
    let defaults = derive_default_queries(&graph);
    assert!(defaults
        .iter()
        .any(|q| q.to_string().starts_with("min:") && q.to_string().contains("有货")));
    assert!(defaults
        .iter()
        .any(|q| q.to_string().starts_with("scenario:")));

    assert!(graph
        .unverifiable_regions
        .iter()
        .any(|r| r.kind == UnverifiableKind::RawHtml));
    assert!(graph
        .unverifiable_regions
        .iter()
        .any(|r| r.kind == UnverifiableKind::CodeFence));
    assert!(graph
        .unverifiable_regions
        .iter()
        .any(|r| r.kind == UnverifiableKind::UnstructuredProse));
    for region in &graph.unverifiable_regions {
        assert!(region.preview_excerpt.chars().count() <= 83);
        assert!(region.provenance.span.end >= region.provenance.span.start);
    }
}

#[test]
fn exports_e1_experiment_bundle_and_e2_baselines_deterministically() {
    let project = product_project();
    let design = load(&project.config("index.mq.md", "商品详情页")).expect("load");
    let q = parse_query("min:规格价格表:价格:where:库存=有货").unwrap();
    let bundle = export_experiment_bundle(&design, &[q], &ExperimentOptions { noise_level: 2 })
        .expect("export bundle");
    assert_eq!(bundle.schema, "marqdo.web.experiment-bundle");
    assert_eq!(bundle.ground_truth.len(), 1);
    assert_eq!(bundle.ground_truth[0].answer_s1, "4499");
    assert_eq!(bundle.ground_truth[0].answer_s2.as_deref(), Some("3999"));

    let by_name = |name: &str| bundle.variants.iter().find(|v| v.variant == name).unwrap();
    let a = by_name("A");
    let b = by_name("B");
    let c = by_name("C");
    assert!(b.token_multiset_preserved);
    assert!(c.bytes > a.bytes);
    assert!(by_name("D_json_ld").content.contains("https://schema.org"));
    assert!(by_name("D_flat_json")
        .content
        .contains("\"record_key\": \"256GB\""));
    assert!(by_name("D_semantic_html").content.contains("itemprop="));

    let proj = project_semantics(&design, &SemanticScope::default()).expect("project");
    assert!(proj.cost.source_bytes > 0);
    assert!(proj.cost.source_lines > 0);
    assert_eq!(proj.cost.extra_semantic_declarations, 0);
    assert!(proj.cost.json_ld_bytes > 0);
    assert!(proj.cost.flat_json_bytes > 0);
    assert!(proj.cost.html_bytes > 0);
    assert!(semantic_json_ld(&proj).unwrap().contains("@graph"));
    assert!(semantic_flat_json(&proj).unwrap().contains("¥4499"));
    assert!(semantic_html_fragment(&proj).contains("data-record-key=\"256GB\""));
}

#[test]
fn supports_ablations_and_artifact_drift_detection() {
    let project = product_project();
    let design = load(&project.config("index.mq.md", "商品详情页")).expect("load");
    let q = parse_query("min:规格价格表:价格:where:库存=有货").unwrap();

    let mut abl = AblationConfig::default();
    abl.apply(parse_ablation("provenance").unwrap());
    abl.apply(parse_ablation("entity_binding").unwrap());
    abl.apply(parse_ablation("unverifiable_markers").unwrap());
    let ablated = project_semantics(
        &design,
        &SemanticScope {
            queries: vec![q.clone()],
            max_bytes: None,
            include_unverifiable_markers: true,
            ablations: abl,
        },
    )
    .expect("ablated projection");
    assert!(!ablated.recoverability_verified);
    let md = semantic_markdown(&ablated);
    assert!(!md.contains("sha256:"));
    assert!(md.contains("binding: `ablated`"));
    assert!(!md.contains("## Unverifiable Regions"));

    assert_eq!(parse_ablation("scoping").unwrap(), AblationFlag::Scoping);
    let scoped_abl = project_semantics(
        &design,
        &SemanticScope {
            queries: vec![q],
            max_bytes: None,
            include_unverifiable_markers: false,
            ablations: AblationConfig {
                no_scoping: true,
                ..AblationConfig::default()
            },
        },
    )
    .expect("scoping ablated");
    assert_eq!(scoped_abl.scope_mode, "full");

    let full_proj = project_semantics(&design, &SemanticScope::default()).expect("full proj");
    let fresh_json = semantic_json(&full_proj).expect("json");
    let fresh_report = verify_artifact_consistency(&design, &fresh_json);
    assert!(fresh_report.consistent);
    assert!(fresh_report.design_id_matched);

    let stale_json = fresh_json.replace("¥4499", "¥9999");
    let stale_report = verify_artifact_consistency(&design, &stale_json);
    assert!(!stale_report.consistent);
    assert!(!stale_report.missing_fields.is_empty());

    let html = semantic_html_fragment(&full_proj);
    let html_report = verify_artifact_consistency(&design, &html);
    assert!(!html_report.consistent); // fragment lacks source sha256 footer markers
}

#[test]
fn rejects_budget_overflow_and_invalid_queries() {
    let project = product_project();
    let design = load(&project.config("index.mq.md", "商品详情页")).expect("load");

    let tight_scope = SemanticScope {
        queries: vec![parse_query("min:规格价格表:价格:where:库存=有货").unwrap()],
        max_bytes: Some(10),
        include_unverifiable_markers: false,
        ablations: AblationConfig::default(),
    };
    let err = project_semantics(&design, &tight_scope).unwrap_err();
    assert_eq!(design_code(err), "web.semantic.budget_exceeded");

    let bad_col = parse_query("min:规格价格表:不存在列:where:库存=有货").unwrap();
    let err = audit_recoverability(&design, &[bad_col]).unwrap_err();
    assert_eq!(design_code(err), "web.semantic.query_invalid");

    assert_eq!(
        parse_query("bogus:syntax").unwrap_err().code,
        "web.semantic.query_invalid"
    );
    assert_eq!(parse_extractor("all").unwrap(), None);
    assert_eq!(
        parse_extractor("html_to_markdown").unwrap(),
        Some(ExtractorKind::HtmlToMarkdown)
    );
    assert_eq!(
        parse_extractor("nope").unwrap_err().code,
        "web.semantic.query_invalid"
    );
    assert_eq!(
        parse_ablation("unknown").unwrap_err().code,
        "web.semantic.query_invalid"
    );
}
