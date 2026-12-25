#!/usr/bin/env bash
# Builds the published site into site/ from public/:
#   public/**/*.md                -> site/**/*.html, rendered into public/_assets/template.html
#   public/index.md               -> the same, but into template-home.html (no header or footer)
#   public/_assets/template*.html -> not copied (they are only page templates)
#   everything else in public/    -> copied as-is (images, icons, the stylesheet, fonts)
# Netlify publishes only site/. Runs the same way locally and on Netlify.
set -euo pipefail
cd "$(dirname "$0")"

TEMPLATE="public/_assets/template.html"
HOME_TEMPLATE="public/_assets/template-home.html"

# Rust version is pinned in rust-toolchain.toml; rustup installs it if needed.
cargo build --quiet --release --manifest-path render/Cargo.toml

rm -rf site
mkdir site

find public -type f ! -path "$TEMPLATE" ! -path "$HOME_TEMPLATE" -print0 | while IFS= read -r -d '' src; do
  rel="${src#public/}"
  if [[ "$src" == *.md ]]; then
    out="site/${rel%.md}.html"
    mkdir -p "$(dirname "$out")"
    template="$TEMPLATE"
    if [[ "$rel" == index.md ]]; then template="$HOME_TEMPLATE"; fi
    render/target/release/render "$src" "$template" > "$out"
  else
    mkdir -p "site/$(dirname "$rel")"
    cp "$src" "site/$rel"
  fi
done

echo "Built site/"
