//! Renders em.md into template.html and prints the page to stdout.
//!
//! Usage: render <markdown> <template> <sha> <pdf-name> <updated>
//! Placeholders in the template: {{content}} {{sha}} {{pdf}} {{updated}}

use std::{env, fs, process};

use pulldown_cmark::{Options, Parser, html};

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Right-aligns the dates on company/school lines by wrapping them in a span:
///   **Upwork** · Lynden, WA (Remote) · 2023 – Present
/// becomes
///   **Upwork** · Lynden, WA (Remote) <span class="dates">2023 – Present</span>
/// em.typ does the same with #h(1fr).
fn right_align_dates(line: &str) -> Option<String> {
    if !line.starts_with('*') {
        return None;
    }
    let body = line.trim_end_matches('*');
    let stars = &line[body.len()..];
    let (head, dates) = body.rsplit_once(" · ")?;
    let (start, end) = dates.split_once(" – ")?;
    let is_year = |s: &str| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit());
    if !is_year(start) || !(is_year(end) || end == "Present") {
        return None;
    }
    Some(format!(r#"{head}{stars} <span class="dates">{stars}{dates}{stars}</span>"#))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let [markdown, template, sha, pdf, updated] = args.as_slice() else {
        eprintln!("usage: render <markdown> <template> <sha> <pdf-name> <updated>");
        process::exit(2);
    };

    let read = |path: &str| {
        fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("render: cannot read {path}: {e}");
            process::exit(1);
        })
    };

    // Plain CommonMark, same as cmarker in em.typ: no extensions enabled.
    let source: String = read(markdown)
        .lines()
        .map(|l| right_align_dates(l).unwrap_or_else(|| l.to_string()) + "\n")
        .collect();
    let mut content = String::new();
    html::push_html(&mut content, Parser::new_ext(&source, Options::empty()));

    let page = read(template)
        .replace("{{content}}", &content)
        .replace("{{sha}}", &escape(sha))
        .replace("{{pdf}}", &escape(pdf))
        .replace("{{updated}}", &escape(updated));
    print!("{page}");
}
