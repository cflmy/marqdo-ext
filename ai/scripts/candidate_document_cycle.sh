#!/bin/sh
# Candidate-input AI-U1 closed-loop case.
#
# Requires a CLI candidate that provides `document.outline`/`document.read`
# (marqdo-cli#24, merged as afea4f9) and the matching Bundle. The default
# component CI image still ships an older CLI, so this case is a separate
# candidate lane: it never runs implicitly from `scripts/ci.sh` and never turns
# an unavailable capability into a default-suite failure.
set -eu
: "${MARQDO_BIN:?set MARQDO_BIN to the CLI candidate with document.* builtins}"
: "${MARQDO_STDLIB_DIR:?set MARQDO_STDLIB_DIR to the verified Bundle}"
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
MARQDO_AI_CASES_DIR="$ROOT/tests/cases-candidate"
export MARQDO_AI_CASES_DIR
exec python3 "$ROOT/scripts/run_cases.py" "$@"
