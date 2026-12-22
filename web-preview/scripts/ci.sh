#!/usr/bin/env bash
# WEB-02 independent entry: real CLI, installed web Tool, offline artifact & semantic checks.
set -eu
: "${MARQDO_BIN:?set MARQDO_BIN to the verified marqdo executable}"
cd "$(dirname "$0")/.."
cargo fmt --all -- --check
if [ -n "${MARQDO_WEB_DESIGN_OVERRIDE_PATH:-}" ]; then
    lock_backup="$(mktemp)"
    cp Cargo.lock "$lock_backup"
    restore_lock() {
        cp "$lock_backup" "$PWD/Cargo.lock"
        rm -f "$lock_backup"
    }
    trap restore_lock EXIT
    patch_cfg="patch.\"https://github.com/cflmy/marqdo-ext/blob/main/web-design/\".marqdo-web-design.path=\"${MARQDO_WEB_DESIGN_OVERRIDE_PATH}\""
    cargo clippy --all-targets --offline --config "$patch_cfg" -- -D warnings
    cargo test --offline --config "$patch_cfg"
    restore_lock
    trap - EXIT
else
    cargo clippy --all-targets --locked -- -D warnings
    cargo test --locked
fi
scripts/package.sh
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
export MARQDO_TOOL_HOME="$work/tool-home"
cli_before="$(sha256sum "$MARQDO_BIN" | cut -d' ' -f1)"
"$MARQDO_BIN" tool install "$PWD/dist/marqdo-web-preview/tool.json"
"$MARQDO_BIN" web --version | grep -q "marqdo-web-preview"
"$MARQDO_BIN" web check tests/fixture/index.mq.md --unit 工作台
preview="$work/preview"
"$MARQDO_BIN" web preview tests/fixture/index.mq.md --unit 工作台 --out "$preview" --theme light
test -f "$preview/index.html"
grep -q "Content-Security-Policy" "$preview/index.html"
grep -q "default-src 'none'" "$preview/index.html"
grep -q "原型 / 模拟" "$preview/index.html"
grep -q "raw HTML as inert text" "$preview/index.html"
grep -q "模拟保存" "$preview/index.html"
grep -q "data-scenario" "$preview/index.html"
! grep -q "href=\"javascript:" "$preview/index.html"
! grep -q "<script src" "$preview/index.html"
handoff="$work/handoff.md"
"$MARQDO_BIN" web handoff tests/fixture/index.mq.md --unit 工作台 --out "$handoff"
test -s "$handoff"
grep -q "Design handoff" "$handoff"
grep -q "components/nav.mq.md#导航" "$handoff"
python3 - "$handoff" <<'PY'
import pathlib, sys, re
text = pathlib.Path(sys.argv[1]).read_text()
assert "](" in text
for target in re.findall(r"\]\(([^)]+)\)", text):
    assert not target.startswith("/"), target
    assert not target.startswith("file:"), target
print("handoff links are relative")
PY
if "$MARQDO_BIN" web preview tests/fixture/index.mq.md --unit 工作台 --out "$preview" 2>/dev/null; then
    echo "preview overwrote an existing directory" >&2
    exit 1
fi

# Semantic recoverability & experiment-readiness end-to-end checks.
pv_root="../domains/web/examples/product-variants"
if [ -d "$pv_root" ]; then
    audit_json="$work/audit.json"
    "$MARQDO_BIN" web check "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --semantic-audit --format json --timing > "$audit_json"
    python3 - "$audit_json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1]))
assert report["schema"] == "marqdo.web.semantic-report"
by_ext = {s["extractor"]: s for s in report["summaries"]}
assert len(by_ext) == 6, by_ext
assert by_ext["preserved_projection"]["unrecoverable"] == 0, by_ext
assert by_ext["semantic_dom"]["unrecoverable"] == 0, by_ext
assert by_ext["column_flattened"]["unrecoverable"] > 0, by_ext
assert by_ext["css_stripped"]["unrecoverable"] > 0, by_ext
assert report["metrics"]["entity_count"] == 1
assert report["counterfactual_pairs"]
print("semantic audit report verified (6 extractors + metrics + counterfactual pairs)")
PY
    pv_preview="$work/pv-preview"
    "$MARQDO_BIN" web preview "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --out "$pv_preview" --emit-semantic
    test -f "$pv_preview/index.html"
    test -f "$pv_preview/semantic.md"
    test -f "$pv_preview/semantic.json"
    grep -q '<table class="semantic-table"' "$pv_preview/index.html"
    grep -q 'itemprop=' "$pv_preview/index.html"
    grep -q 'data-field=' "$pv_preview/index.html"
    grep -q 'data-record-key=' "$pv_preview/index.html"

    # Artifact drift verification: fresh passes, tampered fails with exit 1.
    "$MARQDO_BIN" web check "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --verify-artifact "$pv_preview/semantic.json"
    "$MARQDO_BIN" web check "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --verify-artifact "$pv_preview/index.html"
    tampered="$work/tampered.json"
    sed 's/¥4499/¥9999/' "$pv_preview/semantic.json" > "$tampered"
    set +e
    "$MARQDO_BIN" web check "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --verify-artifact "$tampered" > /dev/null 2>&1
    drift_rc=$?
    set -e
    test "$drift_rc" -eq 1

    pv_md="$work/pv-semantic.md"
    pv_json="$work/pv-semantic.json"
    pv_jsonld="$work/pv-jsonld.json"
    pv_flat="$work/pv-flat.json"
    pv_bench="$work/pv-benchmark.json"
    pv_abl="$work/pv-ablated.md"
    "$MARQDO_BIN" web handoff "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --out "$pv_md" --semantic-format markdown --query "min:规格价格表:价格:where:库存=有货"
    "$MARQDO_BIN" web handoff "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --out "$pv_json" --semantic-format json --query "lookup:规格价格表:规格=256GB:价格"
    "$MARQDO_BIN" web handoff "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --out "$pv_jsonld" --semantic-format json-ld
    "$MARQDO_BIN" web handoff "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --out "$pv_flat" --semantic-format flat-json
    "$MARQDO_BIN" web handoff "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --out "$pv_bench" --semantic-format benchmark-json --noise-level 2 --query "min:规格价格表:价格:where:库存=有货"
    "$MARQDO_BIN" web handoff "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --out "$pv_abl" --semantic-format markdown --query "min:规格价格表:价格:where:库存=有货" --ablate entity_binding
    grep -q "recoverability_verified" "$pv_md"
    grep -q "marqdo.web.semantic-projection" "$pv_json"
    grep -q "https://schema.org" "$pv_jsonld"
    grep -q "record_key" "$pv_flat"
    grep -q "marqdo.web.experiment-bundle" "$pv_bench"
    grep -q "recoverability_verified: \`false\`" "$pv_abl"

    set +e
    budget_err="$("$MARQDO_BIN" web handoff "$pv_root/index.mq.md" --unit 商品详情页 --root "$pv_root" --out "$work/pv-too-small.md" --semantic-format markdown --query "min:规格价格表:价格:where:库存=有货" --max-bytes 10 2>&1)"
    budget_rc=$?
    set -e
    test "$budget_rc" -eq 1
    printf '%s' "$budget_err" | grep -q "web.semantic.budget_exceeded"
fi

cli_after="$(sha256sum "$MARQDO_BIN" | cut -d' ' -f1)"
test "$cli_before" = "$cli_after"
"$MARQDO_BIN" tool remove web
echo "PASS: marqdo web Tool check/preview/handoff/semantic/experiment/remove"
