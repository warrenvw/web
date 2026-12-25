#!/usr/bin/env bash
# Runs the renderer's unit tests, builds the site, and checks what ended up in site/.
set -euo pipefail
cd "$(dirname "$0")"

cargo test --quiet --manifest-path render/Cargo.toml
./build.sh >/dev/null

fail() { echo "FAIL: $*" >&2; exit 1; }

# Pages are rendered where the URL space expects them.
[[ -f site/index.html ]]                           || fail "site/index.html missing"
[[ -f site/warren/index.html ]]                    || fail "site/warren/index.html missing"
[[ -f site/warren/sw/index.html ]]                 || fail "software page missing"
[[ -f site/warren/writing/index.html ]]               || fail "writing page missing"
[[ -f site/warren/writing/learning-is-hard/index.html ]] || fail "first post missing"

# The writing page links to every post.
for post in site/warren/writing/*/index.html; do
  slug="$(basename "$(dirname "$post")")"
  grep -q "href=\"$slug/index.html\"" site/warren/writing/index.html || fail "the writing page does not link to $slug"
done

# No Markdown sources and no template in the published site.
[[ -z "$(find site -name '*.md')" ]]               || fail "a .md file was copied into site/"
[[ ! -e site/_assets/template.html ]]              || fail "template.html was copied into site/"
[[ ! -e site/_assets/template-home.html ]]         || fail "template-home.html was copied into site/"

# Other files are copied unchanged; the stylesheet and fonts are served from /_assets/.
cmp -s public/favicon.ico site/favicon.ico         || fail "favicon.ico not copied unchanged"
cmp -s public/_assets/style.css site/_assets/style.css || fail "style.css not copied unchanged"
[[ -f site/_assets/fonts/SourceSans3-Regular.otf ]] || fail "font missing"

# Every page uses the shared stylesheet and has a real title.
for page in $(find site -name '*.html'); do
  grep -q 'href="/_assets/style.css"' "$page"      || fail "$page does not link the shared stylesheet"
  grep -q '<title>.\+</title>' "$page"             || fail "$page has no title"
  grep -q '{{' "$page"                             && fail "$page has an unfilled placeholder"
done

# Every page except the home page has the site header, with its links, and the site footer.
for page in $(find site -name '*.html'); do
  if [[ "$page" == site/index.html ]]; then
    if grep -q '<footer' "$page"; then fail "the home page has a footer"; fi
    if grep -q '<header' "$page"; then fail "the home page has a header"; fi
  else
    grep -q '<footer class="site">' "$page"        || fail "$page has no footer"
    header="$(sed -n '/<header class="site">/,/<\/header>/p' "$page")"
    for link in /warren/ /warren/sw/ /warren/writing/; do
      grep -q "href=\"$link\"" <<<"$header"       || fail "$page has no header link to $link"
    done
  fi
done

# A page without a # heading fails the build.
mkdir -p /tmp/render-test
printf 'no heading here\n' > /tmp/render-test/bad.md
if render/target/release/render /tmp/render-test/bad.md public/_assets/template.html >/dev/null 2>&1; then
  fail "a page with no heading should be an error"
fi

echo "All checks passed."
