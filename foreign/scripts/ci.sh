#!/bin/sh
# Independent CI entry for marqdo-ext-foreign.
# Explicit inputs only; never reads the parent repository or a sibling checkout.
set -eu
: "${MARQDO_BIN:?set MARQDO_BIN to the verified marqdo executable}"
: "${MARQDO_STDLIB_DIR:?set MARQDO_STDLIB_DIR to the installed Bundle}"

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

test -f marqdo.yaml
test -f index.mq.md

echo "== cli =="
"$MARQDO_BIN" --version

echo "== static document check =="
"$MARQDO_BIN" check index.mq.md

echo "== runner syntax =="
python3 -m py_compile scripts/run_cases.py

echo "== independent acceptance =="
python3 scripts/run_cases.py
