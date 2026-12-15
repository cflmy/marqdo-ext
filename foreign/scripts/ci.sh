#!/bin/sh
# Independent CI entry for marqdo-ext-foreign.
# Explicit inputs only; never reads the parent repository or a sibling checkout.
set -eu
: "${MARQDO_BIN:?set MARQDO_BIN to the verified marqdo executable}"
: "${MARQDO_STDLIB_DIR:?set MARQDO_STDLIB_DIR to the installed Bundle}"
PYTHON=${PYTHON:-python3}
if ! command -v "$PYTHON" >/dev/null 2>&1; then
  echo "missing prerequisite: Python 3 for the acceptance runner; set PYTHON or install python3" >&2
  exit 2
fi

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

test -f marqdo.yaml
test -f index.mq.md

echo "== cli =="
"$MARQDO_BIN" --version

echo "== static document check =="
"$MARQDO_BIN" check index.mq.md

echo "== runner syntax =="
"$PYTHON" -c 'from pathlib import Path; compile(Path("scripts/run_cases.py").read_text(encoding="utf-8"), "scripts/run_cases.py", "exec")'

echo "== independent acceptance =="
"$PYTHON" scripts/run_cases.py
