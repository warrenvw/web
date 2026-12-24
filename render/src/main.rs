//! Renders one Markdown page into the site template and prints it to stdout.
//!
//! Usage: render <markdown> <template>
//! Placeholders in the template: {{title}} {{content}}
//!
//! The title is the first `# heading`; a page without one is an error.
//! Relative links to other `.md` files are rewritten to `.html`.

use std::{env, fs, process};

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Rewrites a link to another Markdown page so it points at the rendered page:
/// `b.md` -> `b.html`, `d/c.md#x` -> `d/c.html#x`. Absolute URLs (anything with
/// a scheme such as https: or mailto:), `#anchors` and non-Markdown paths are
/// left alone.
fn rewrite_link(url: &str) -> String {
    let (path, rest) = match url.find(['#', '?']) {
        Some(i) => url.split_at(i),
        None => (url, ""),
    };
    let has_scheme = path
        .split_once(':')
        .is_some_and(|(scheme, _)| !scheme.is_empty() && !scheme.contains('/'));
    match path.strip_suffix(".md") {
        Some(stem) if !has_scheme && !path.starts_with("//") => format!("{stem}.html{rest}"),
        _ => url.to_string(),
    }
}

/// Renders Markdown to an HTML fragment and returns it with the page title,
/// the text of the first level-1 heading.
fn render_page(markdown: &str) -> Result<(String, String), String> {
    let events: Vec<Event> = Parser::new_ext(markdown, Options::empty())
        .map(|event| match event {
            Event::Start(Tag::Link { link_type, dest_url, title, id }) => Event::Start(Tag::Link {
                link_type,
                dest_url: CowStr::from(rewrite_link(&dest_url)),
                title,
                id,
            }),
            other => other,
        })
        .collect();

    let mut title: Option<String> = None;
    let mut in_h1 = false;
    for event in &events {
        match event {
            Event::Start(Tag::Heading { level: HeadingLevel::H1, .. }) if title.is_none() => {
                in_h1 = true;
                title = Some(String::new());
            }
            Event::End(TagEnd::Heading(_)) => in_h1 = false,
            Event::Text(t) | Event::Code(t) | Event::InlineHtml(t) if in_h1 => {
                if let Some(title) = title.as_mut() {
                    title.push_str(t);
                }
            }
            _ => {}
        }
    }
    let title = title
        .filter(|t| !t.trim().is_empty())
        .ok_or("no `# heading` to use as the title")?;

    let mut content = String::new();
    html::push_html(&mut content, events.into_iter());
    Ok((title, content))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let [markdown, template] = args.as_slice() else {
        eprintln!("usage: render <markdown> <template>");
        process::exit(2);
    };

    let read = |path: &str| {
        fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("render: cannot read {path}: {e}");
            process::exit(1);
        })
    };

    let (title, content) = render_page(&read(markdown)).unwrap_or_else(|e| {
        eprintln!("render: {markdown}: {e}");
        process::exit(1);
    });

    let page = read(template)
        .replace("{{title}}", &escape(&title))
        .replace("{{content}}", &content);
    print!("{page}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_first_h1_text() {
        let (title, _) = render_page("intro\n\n# Hi & <you>\n\n# Second\n").unwrap();
        assert_eq!(title, "Hi & <you>");
    }

    #[test]
    fn title_includes_inline_code() {
        let (title, _) = render_page("# The `render` tool\n").unwrap();
        assert_eq!(title, "The render tool");
    }

    #[test]
    fn missing_heading_is_an_error() {
        assert!(render_page("## Only a level two\n\ntext\n").is_err());
        assert!(render_page("").is_err());
    }

    #[test]
    fn markdown_links_become_html_links() {
        assert_eq!(rewrite_link("b.md"), "b.html");
        assert_eq!(rewrite_link("d/c.md#x"), "d/c.html#x");
        assert_eq!(rewrite_link("../up.md?q=1"), "../up.html?q=1");
    }

    #[test]
    fn other_links_are_left_alone() {
        for url in [
            "https://x/y.md",
            "http://x/y.md#z",
            "//cdn.example/y.md",
            "mailto:a@b.c",
            "#top",
            "warren/",
            "pic.png",
            "notes.md.txt",
        ] {
            assert_eq!(rewrite_link(url), url, "{url}");
        }
    }

    #[test]
    fn links_in_pages_are_rewritten() {
        let (_, html) = render_page("# T\n\n[a](b.md) and [c](https://x/y.md)\n").unwrap();
        assert!(html.contains(r#"<a href="b.html">a</a>"#), "{html}");
        assert!(html.contains(r#"<a href="https://x/y.md">c</a>"#), "{html}");
    }

    #[test]
    fn raw_html_passes_through() {
        let (_, html) = render_page("# T\n\n<img src=\"a.png\" width=\"96\">\n").unwrap();
        assert!(html.contains(r#"<img src="a.png" width="96">"#), "{html}");
    }
}
