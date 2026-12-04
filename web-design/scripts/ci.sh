#!/usr/bin/env bash
# WEB-01 independent entry: explicit verified CLI, real Analysis contract tests.
set -eu
: "${MARQDO_BIN:?set MARQDO_BIN to the verified marqdo executable}"
export MARQDO_BIN
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
