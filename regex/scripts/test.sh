#!/bin/sh
# Explicit inputs only: a verified CLI binary and the installed Bundle that
# still provides the std: dependencies (if any). Never reads sibling checkouts.
set -eu
: "${MARQDO_BIN:?set MARQDO_BIN to the verified marqdo executable}"
: "${MARQDO_STDLIB_DIR:?set MARQDO_STDLIB_DIR to the installed Bundle}"
exec python3 "$(dirname "$0")/run_cases.py" "$@"
