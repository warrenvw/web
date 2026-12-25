# vanwinckel.com (web repo)

Warren's public personal website. Netlify runs `./build.sh` and publishes `site/`.
The GitHub repo `warrenvw/web` is **public**.

## Hard rules

- **Nothing private goes in this repo.**
- **Never push unless asked.**
- Global `~/.claude/CLAUDE.md` rules also apply: small commits, work on a branch, and ask before changing `master`.

## Layout

```
public/                      everything Warren writes; mirrors the site's URLs
  index.md                   -> /
  warren/index.md            -> /warren/ (bio)
  warren/sw/index.md         -> /warren/sw/ (software; netlify.toml redirects the old /sw/ here)
  warren/writing/index.md    -> /warren/writing/ (list of posts, newest first, edited by hand)
  warren/writing/<slug>/index.md -> /warren/writing/<slug>/ (one post, with its images beside it)
  warren/*.md                -> /warren/<name>.html
  _assets/template.html      page template ({{title}} and {{content}}), with the header and footer
  _assets/template-home.html the same without them, used only for /
  _assets/style.css          the one shared stylesheet, served at /_assets/style.css
  _assets/fonts/             Source Sans 3 (OFL license is LICENSE.txt, not .md)
  favicon*, site.webmanifest, ...  copied as-is
render/                      Rust program: render <markdown> <template> > page.html
build.sh                     public/ -> site/
test.sh                      renderer unit tests, then builds and checks site/
site/                        build output, gitignored
```

## Writing pages

- **All source is Markdown.** Do not add hand-written `.html` pages. Raw HTML tags inside Markdown, such as `<img>`, are fine.
- Every page needs a `# heading`. It becomes the page `<title>`, and the build fails without one.
- Link to other pages as `[text](other.md)` or `[text](dir/other.md)`. The renderer rewrites them to `.html`. External URLs, `#anchors`, and `mailto:` links are left alone.
- Plain CommonMark only, with no extensions. Bare URLs do not become links, so write `<https://example.com>`.
- Posts put the date on its own line under the `# heading`. Add each new post to `warren/writing/index.md`; `test.sh` fails if one is missing.
- Put images next to the page that uses them. The site must not load assets from third parties.
- Do not put `.md` files in `public/_assets/`. They would be rendered as pages.
- All pages share one stylesheet, `public/_assets/style.css`. Style changes go there. Do not add per-page CSS.

## Build and test

- `./test.sh` runs the renderer tests, builds the site, and checks the output. Run it before landing anything.
- `./build.sh` builds `site/`. `./watch.sh` rebuilds it on every save and needs `brew install watchexec`.
- The Rust toolchain is pinned in `rust-toolchain.toml`, and `pulldown-cmark` is pinned in `render/Cargo.toml`. Ask before changing either.

## State to know about

- This was `~/web` and moved to `~/code/web`. Nothing refers to the old path.
- Warren owns the look and the content. The bio on `/warren/` was approved as written, and it intentionally has no Upwork figures.
