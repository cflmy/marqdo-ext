#!/usr/bin/env bash
# Build the installable marqdo web Tool bundle.
set -eu
cd "$(dirname "$0")/.."
if [ -n "${MARQDO_WEB_DESIGN_OVERRIDE_PATH:-}" ]; then
    lock_backup="$(mktemp)"
    cp Cargo.lock "$lock_backup"
    trap 'cp "$lock_backup" "$PWD/Cargo.lock"; rm -f "$lock_backup"' EXIT
    patch_cfg="patch.\"https://github.com/cflmy/marqdo-ext/blob/main/web-design/\".marqdo-web-design.path=\"${MARQDO_WEB_DESIGN_OVERRIDE_PATH}\""
    cargo build --release --offline --config "$patch_cfg"
else
    cargo build --release --locked
fi
version="$(cargo pkgid --offline 2>/dev/null || cargo pkgid --locked)"
version="$(printf '%s' "$version" | sed 's/.*#.*@//;s/.*#//')"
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
