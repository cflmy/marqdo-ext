#!/bin/sh
# Optional real-model smoke for marqdo-ext-ai.
#
# Requires explicit maintainer configuration and network authorization:
#   MARQDO_BIN, MARQDO_STDLIB_DIR
#   MARQDO_AI_CREDENTIAL_ENV  name of an environment variable holding the credential
#                             (default CFLMY_API_KEY); the value is never printed
#   MARQDO_AI_MODEL_ENDPOINT  host:port (default llm.cflmy.cn:443)
#   MARQDO_AI_MODEL           model id (default deepseek-flash)
#   MARQDO_AI_OUT             optional evidence directory
#
# Without a credential this script exits 2 and the smoke stays UNVERIFIED in
# STATUS. It never writes the credential to disk, logs or the evidence file.
set -eu
: "${MARQDO_BIN:?set MARQDO_BIN to the verified marqdo executable}"
: "${MARQDO_STDLIB_DIR:?set MARQDO_STDLIB_DIR to the installed Bundle}"
CRED_ENV=${MARQDO_AI_CREDENTIAL_ENV:-CFLMY_API_KEY}
ENDPOINT=${MARQDO_AI_MODEL_ENDPOINT:-llm.cflmy.cn:443}
MODEL=${MARQDO_AI_MODEL:-deepseek-flash}

eval "credential=\${$CRED_ENV:-}"
if [ -z "$credential" ]; then
  echo "UNVERIFIED: $CRED_ENV is empty; real model smoke not run" >&2
  exit 2
fi
unset credential
HOST=${ENDPOINT%:*}

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
TMP=$(mktemp -d "${TMPDIR:-/tmp}/mq-ai-smoke-XXXXXX")
trap 'rm -rf "$TMP"' EXIT INT TERM

mkdir -p "$TMP/consumer/deps" "$TMP/consumer/tests"
cp -R "$ROOT" "$TMP/consumer/deps/ai"
rm -rf "$TMP/consumer/deps/ai/.git" "$TMP/consumer/deps/ai/.marqdo"
cat > "$TMP/consumer/marqdo.yaml" <<EOF
project:
  name: ai-real-model-smoke
  version: 0.0.0
  marqdo: ">=3.0.0-beta.1,<4.0.0"
dependencies:
  ai:
    path: ./deps/ai
EOF
cat > "$TMP/consumer/tests/smoke.mq.md" <<EOF
---
import:
  ai: "@ai"
---

# @exec smoke

## main

\`params()\`

**配置 = {endpoint: "$ENDPOINT", transport: "tls", model: "$MODEL", credential_env: "$CRED_ENV"}**

**选项 = {config: 配置, limits: {max_tokens: 512}}**

**上下文 = [{kind: "rule", text: "只允许回答给定两个标签之一。"}]**

**输入 = {text: "宇宙的答案是不是 42？"}**

\`return ai.classify(上下文, 输入, ["是", "否"], 选项)\`
EOF

cd "$TMP/consumer"
"$MARQDO_BIN" lock >/dev/null
"$MARQDO_BIN" call tests/smoke.mq.md main \
  --mode project \
  --allow-net "$HOST" \
  --allow-env "$CRED_ENV" \
  --output json > "$TMP/observation.json"

OUT=${MARQDO_AI_OUT:-}
python3 - "$TMP/observation.json" "$ENDPOINT" "$MODEL" "$OUT" <<'PY'
import json
import os
import sys

observation, endpoint, model, out = sys.argv[1:5]
report = json.load(open(observation, encoding="utf-8"))
events = report.get("events") or []
terminal = [event for event in events if event.get("kind") in {"run.completed", "run.failed"}]
if not terminal:
    print("FAIL: no terminal event", file=sys.stderr)
    sys.exit(1)
payload = terminal[-1]["payload"]
if report.get("run", {}).get("status") != "ok" or payload.get("status") != "ok":
    print("FAIL: run did not complete", file=sys.stderr)
    sys.exit(1)


def normalize(value):
    if value.get("type") == "map":
        return {key: normalize(item) for key, item in value.get("entries", {}).items()}
    if value.get("type") == "text":
        return value.get("value")
    if value.get("type") == "bool":
        return value.get("value")
    return value


value = normalize(payload["value"])
if not value.get("ok"):
    print(f"FAIL: model call returned {value.get('code')}", file=sys.stderr)
    sys.exit(1)
label = (value.get("value") or {}).get("label")
if label not in {"是", "否"}:
    print(f"FAIL: unexpected label {label!r}", file=sys.stderr)
    sys.exit(1)
meta = value.get("meta") or {}
summary = {
    "status": "PASS",
    "endpoint": endpoint,
    "configured_model": model,
    "reported_model": meta.get("model"),
    "finish": meta.get("finish"),
    "label_validated_local": True,
    "credential_recorded": False,
}
print(json.dumps(summary, ensure_ascii=False))
if out:
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "real-model-smoke.json"), "w", encoding="utf-8") as handle:
        json.dump(summary, handle, ensure_ascii=False, indent=2)
        handle.write("\n")
PY
