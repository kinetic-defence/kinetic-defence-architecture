//! The little Markdown reading that the checks need.

/// Returns the text with fenced blocks, inline code and comments blanked out.
pub fn prose(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced && !line.trim_start().starts_with("<!--") {
            for (index, part) in line.split('`').enumerate() {
                if index % 2 == 0 {
                    out.push_str(part);
                }
            }
        }
        out.push('\n');
    }
    out
}

/// Returns the targets of Markdown links and of HTML `href`, `src` and `srcset`.
pub fn links(prose: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for (open, close) in [
        ("](", ')'),
        ("href=\"", '"'),
        ("src=\"", '"'),
        ("srcset=\"", '"'),
    ] {
        let mut rest = prose;
        while let Some(start) = rest.find(open) {
            rest = &rest[start + open.len()..];
            if let Some(end) = rest.find(close) {
                found.push(&rest[..end]);
                rest = &rest[end..];
            }
        }
    }
    found
}

/// Returns the anchors that GitHub gives to the headings of a note.
pub fn anchors(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in prose_with_code(text) {
        let title = line.trim_start_matches('#');
        if title.len() == line.len() || !title.starts_with(' ') {
            continue;
        }
        let base = slug(title.trim());
        let mut anchor = base.clone();
        let mut count = 0;
        while found.contains(&anchor) {
            count += 1;
            anchor = format!("{base}-{count}");
        }
        found.push(anchor);
    }
    found
}

/// Returns the lines outside fenced blocks, with inline code kept.
fn prose_with_code(text: &str) -> Vec<&str> {
    let mut fenced = false;
    text.lines()
        .filter(|line| {
            let fence = line.trim_start().starts_with("```");
            fenced ^= fence;
            !fenced && !fence
        })
        .collect()
}

fn slug(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// Returns the lines between the `---` markers at the start of a note.
pub fn frontmatter(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("---\n")?;
    rest.find("\n---\n").map(|end| &rest[..end])
}

#[cfg(test)]
mod tests {
    use super::{anchors, frontmatter, links, prose};

    #[test]
    fn prose_drops_code_and_comments() {
        let text = "a `b` c\n```\n[x](y)\n```\n<!-- z -->\nd";
        assert_eq!(prose(text), "a  c\n\n\n\n\nd\n");
    }

    #[test]
    fn links_come_from_markdown_and_html() {
        let text =
            r#"[a](b.md#c) <a href="https://x"><source srcset="d.svg"><img src="i.svg"></a>"#;
        assert_eq!(links(text), ["b.md#c", "https://x", "i.svg", "d.svg"]);
    }

    #[test]
    fn unclosed_link_does_not_loop() {
        assert_eq!(links("[a](b").len(), 0);
    }

    #[test]
    fn anchors_match_github() {
        let text = "# 4.3 Reuse, and connect\n```\n# no\n```\n## Same\n## Same\n#tag";
        assert_eq!(anchors(text), ["43-reuse-and-connect", "same", "same-1"]);
    }

    #[test]
    fn frontmatter_needs_both_markers() {
        assert_eq!(frontmatter("---\na: b\n---\ntext"), Some("a: b"));
        assert_eq!(frontmatter("---\na: b\n"), None);
        assert_eq!(frontmatter("text"), None);
    }
}
