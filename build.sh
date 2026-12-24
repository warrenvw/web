#!/usr/bin/env bash
# Builds the published site into site/: everything in public/, copied as-is.
# Netlify publishes only site/. Runs the same way locally and on Netlify.
set -euo pipefail
cd "$(dirname "$0")"

rm -rf site
mkdir site
cp -R public/. site/

echo "Built site/"
