#!/usr/bin/env bash
# Build the installable marqdo web Tool bundle.
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked
version="$(cargo pkgid --locked | sed 's/.*#.*@//;s/.*#//')"
dist="$PWD/dist/marqdo-web-preview"
rm -rf "$dist"
mkdir -p "$dist/bin"
cp target/release/marqdo-web-preview "$dist/bin/marqdo-web-preview"
chmod 0755 "$dist/bin/marqdo-web-preview"
cat > "$dist/tool.json" <<JSON
{
  "schema": "marqdo.cli-tool",
  "name": "cflmy.marqdo-web-preview",
  "version": "$version",
  "command": "web",
  "entrypoint": "bin/marqdo-web-preview",
  "requires": {
    "protocols": {
      "marqdo.analysis": {
        "features": [
          "marqdo.analysis.document_ast",
          "marqdo.analysis.function_signature"
        ]
      }
    }
  }
}
JSON
echo "tool bundle: $dist"
