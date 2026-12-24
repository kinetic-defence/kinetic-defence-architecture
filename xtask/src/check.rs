//! Checks the notes and the files around them.

use crate::markdown::{anchors, frontmatter, links, prose};
use crate::{Error, run as run_command};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

/// Text files of the repository, by path relative to its root.
type Files = BTreeMap<String, String>;

const FRONTMATTER_KEYS: [&str; 10] = [
    "type", "scope", "subject", "artifact", "status", "owner", "concepts", "tags", "sources",
    "date",
];
const NOTE_STATUSES: [&str; 5] = ["draft", "proposed", "accepted", "built", "verified"];
const ADR_STATUSES: [&str; 5] = [
    "Proposed",
    "Accepted",
    "Rejected",
    "Deprecated",
    "Superseded",
];
const ADR_INDEX: &str = "arc42/09-architecture-decisions.md";
const LOGO_LIST: &str = "assets/logos/README.md";
/// Extensions of programming languages that ADR-0007 does not allow.
const FOREIGN: [&str; 24] = [
    "bash", "c", "cc", "cjs", "cpp", "cs", "fish", "go", "h", "java", "js", "jsx", "kt", "lua",
    "mjs", "php", "pl", "ps1", "py", "rb", "sh", "swift", "ts", "zsh",
];

/// Runs every check and reports all problems at once.
pub fn run(root: &Path) -> Result<String, Error> {
    let files = read(root)?;
    let mut problems = Vec::new();
    notes(&files, &mut problems);
    link_targets(&files, &mut problems);
    requirements(&files, &mut problems);
    decisions(&files, &mut problems);
    logos(&files, &mut problems);
    images(&files, &mut problems);
    languages(&files, &mut problems);
    pins(&files, &mut problems);
    if problems.is_empty() {
        Ok(format!("check: {} files, no problems", files.len()))
    } else {
        problems.sort();
        Err(format!(
            "check: {} problems\n  {}",
            problems.len(),
            problems.join("\n  ")
        ))
    }
}

/// Reads all files that are, or could be, in Git.
fn read(root: &Path) -> Result<Files, Error> {
    let list = run_command(Command::new("git").current_dir(root).args([
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ]))?;
    let mut files = Files::new();
    for name in list.split_terminator('\0') {
        let path = root.join(name);
        if path.is_file() {
            let bytes = std::fs::read(&path).map_err(|error| format!("{name}: {error}"))?;
            files.insert(
                name.to_owned(),
                String::from_utf8_lossy(&bytes).into_owned(),
            );
        }
    }
    Ok(files)
}

fn is_markdown(name: &str) -> bool {
    Path::new(name).extension().is_some_and(|ext| ext == "md")
}

fn markdown(files: &Files) -> impl Iterator<Item = (&String, &String)> {
    files.iter().filter(|(name, _)| is_markdown(name))
}

/// Notes in `arc42/` and `layers/` have complete frontmatter. No note has wikilinks.
fn notes(files: &Files, problems: &mut Vec<String>) {
    for (name, text) in markdown(files) {
        if prose(text).contains("[[") {
            problems.push(format!("{name}: wikilink"));
        }
        if !name.starts_with("arc42/") && !name.starts_with("layers/") {
            continue;
        }
        let Some(front) = frontmatter(text) else {
            problems.push(format!("{name}: no frontmatter"));
            continue;
        };
        for key in FRONTMATTER_KEYS {
            if !front
                .lines()
                .any(|line| line.split_once(':').is_some_and(|(k, _)| k == key))
            {
                problems.push(format!("{name}: frontmatter has no {key}"));
            }
        }
        let status = front.lines().find_map(|line| line.strip_prefix("status: "));
        if status.is_some_and(|status| !NOTE_STATUSES.contains(&status)) {
            problems.push(format!("{name}: unknown status"));
        }
    }
}

/// Relative links point to a file or directory that exists, and to a real heading.
fn link_targets(files: &Files, problems: &mut Vec<String>) {
    for (name, text) in markdown(files) {
        let prose = prose(text);
        for link in links(&prose) {
            if link.contains("://") || link.starts_with("mailto:") {
                continue;
            }
            let (path, anchor) = link.split_once('#').unwrap_or((link, ""));
            let Some(target) = resolve(name, path) else {
                problems.push(format!("{name}: link leaves the repository: {link}"));
                continue;
            };
            let directory = format!("{target}/");
            let exists = files.contains_key(&target)
                || files.keys().any(|file| file.starts_with(&directory));
            if !exists {
                problems.push(format!("{name}: broken link: {link}"));
            } else if !anchor.is_empty()
                && files
                    .get(&target)
                    .is_some_and(|text| !anchors(text).iter().any(|found| found == anchor))
            {
                problems.push(format!("{name}: no such heading: {link}"));
            }
        }
    }
}

/// Resolves a relative path against the file that holds the link.
pub fn resolve(from: &str, path: &str) -> Option<String> {
    if path.is_empty() {
        return Some(from.to_owned());
    }
    if path.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Every requirement is defined once, and every reference has a definition.
fn requirements(files: &Files, problems: &mut Vec<String>) {
    let mut defined = BTreeSet::new();
    for (name, text) in files.iter().filter(|(name, _)| name.starts_with("layers/")) {
        for line in text.lines() {
            let cell = line
                .strip_prefix("| ")
                .and_then(|rest| rest.split(' ').next());
            for id in cell.map(ids).unwrap_or_default() {
                if !defined.insert(id) {
                    problems.push(format!("{name}: {id} is defined twice"));
                }
            }
        }
    }
    let prefixes: BTreeSet<&str> = defined.iter().map(|id| &id[..3]).collect();
    for (name, text) in files {
        if !is_markdown(name) && name != "workspace.dsl" {
            continue;
        }
        for id in ids(text) {
            if prefixes.contains(&id[..3]) && !defined.contains(id) {
                problems.push(format!("{name}: {id} is not defined"));
            }
        }
    }
}

/// Returns words of the form `ABC-12`.
fn ids(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|word| {
            let bytes = word.as_bytes();
            bytes.len() == 6
                && bytes[..3].iter().all(u8::is_ascii_uppercase)
                && bytes[3] == b'-'
                && bytes[4..].iter().all(u8::is_ascii_digit)
        })
        .collect()
}

/// ADRs are numbered without gaps and match the table in section 9.
fn decisions(files: &Files, problems: &mut Vec<String>) {
    let empty = String::new();
    let index = files.get(ADR_INDEX).unwrap_or(&empty);
    let mut rows = 0;
    let records = files.iter().filter_map(|(name, text)| {
        let file = name.strip_prefix("adr/")?;
        (!file.contains('/')).then_some((file, text))
    });
    for (number, (file, text)) in (1..).zip(records) {
        rows += 1;
        let title = text.lines().next().unwrap_or_default();
        let Some(title) = title.strip_prefix(&format!("# {number}. ")) else {
            problems.push(format!("adr/{file}: expected the title of record {number}"));
            continue;
        };
        if !file.starts_with(&format!("{number:04}-")) {
            problems.push(format!("adr/{file}: expected number {number:04}"));
        }
        let status = text
            .split_once("\n## Status\n\n")
            .and_then(|(_, rest)| rest.split_whitespace().next())
            .unwrap_or_default();
        if !ADR_STATUSES.contains(&status) {
            problems.push(format!("adr/{file}: unknown status: {status}"));
        }
        let row = format!("| [{number:04}](../adr/{file}) | {title} | {status} |");
        if !index.lines().any(|line| line == row) {
            problems.push(format!("{ADR_INDEX}: missing or wrong row: {row}"));
        }
    }
    let listed = index
        .lines()
        .filter(|line| line.contains("](../adr/0") && line.starts_with("| ["))
        .count();
    if listed != rows {
        problems.push(format!("{ADR_INDEX}: {listed} rows for {rows} records"));
    }
}

/// Each logo has its source and terms in the list.
fn logos(files: &Files, problems: &mut Vec<String>) {
    let empty = String::new();
    let list = files.get(LOGO_LIST).unwrap_or(&empty);
    let mut present = BTreeSet::new();
    for name in files.keys() {
        let Some(file) = name.strip_prefix("assets/logos/") else {
            continue;
        };
        if name == LOGO_LIST {
            continue;
        }
        present.insert(file);
    }
    let listed: BTreeSet<&str> = list
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split('`').next())
        .collect();
    for file in present.symmetric_difference(&listed) {
        problems.push(format!("{LOGO_LIST}: list and files differ: {file}"));
    }
}

/// Every image is passive, and every drawing of ours describes itself to screen readers.
fn images(files: &Files, problems: &mut Vec<String>) {
    for (name, text) in files {
        if Path::new(name).extension().is_none_or(|ext| ext != "svg") {
            continue;
        }
        let lower = text.to_lowercase();
        if ["<script", "href=\"http", " onload="]
            .iter()
            .any(|active| lower.contains(active))
        {
            problems.push(format!("{name}: active or external content"));
        }
        if name.starts_with("assets/diagrams/")
            && !(text.contains("<title") && text.contains("<desc"))
        {
            problems.push(format!("{name}: needs a title and a description"));
        }
    }
}

/// Our own code is Rust (ADR-0007).
fn languages(files: &Files, problems: &mut Vec<String>) {
    for (name, text) in files {
        let foreign = Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| FOREIGN.contains(&ext));
        // Rust's inner attributes also start with `#!`.
        if foreign || (text.starts_with("#!") && !text.starts_with("#![")) {
            problems.push(format!("{name}: code in another language than Rust"));
        }
    }
}

/// Workflows pin every action to a commit and name its version.
fn pins(files: &Files, problems: &mut Vec<String>) {
    for (name, text) in files {
        if !name.starts_with(".github/workflows/") {
            continue;
        }
        for line in text.lines() {
            let line = line.trim_start().trim_start_matches("- ");
            if line
                .strip_prefix("uses: ")
                .is_some_and(|uses| !pinned(uses))
            {
                problems.push(format!("{name}: not pinned to a commit: {line}"));
            }
        }
    }
}

fn pinned(uses: &str) -> bool {
    let Some((action, version)) = uses.split_once(" # v") else {
        return false;
    };
    !version.is_empty()
        && action.split_once('@').is_some_and(|(_, commit)| {
            commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

#[cfg(test)]
mod tests {
    use super::{
        Files, decisions, ids, images, languages, link_targets, logos, notes, pinned, requirements,
        resolve,
    };

    fn files(list: &[(&str, &str)]) -> Files {
        list.iter()
            .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()))
            .collect()
    }

    fn problems(check: fn(&Files, &mut Vec<String>), list: &[(&str, &str)]) -> Vec<String> {
        let mut found = Vec::new();
        check(&files(list), &mut found);
        found
    }

    #[test]
    fn paths_resolve_inside_the_repository_only() {
        assert_eq!(resolve("a/b.md", "../c.md").as_deref(), Some("c.md"));
        assert_eq!(resolve("a/b.md", "").as_deref(), Some("a/b.md"));
        assert_eq!(resolve("b.md", "../c.md"), None);
        assert_eq!(resolve("b.md", "/c.md"), None);
    }

    #[test]
    fn broken_links_and_headings_are_found() {
        let list = [
            (
                "a.md",
                "[1](b.md) [2](b.md#one) [3](b.md#two) [4](c.md) [5](d/)",
            ),
            ("b.md", "# One"),
            ("d/e.svg", ""),
        ];
        assert_eq!(
            problems(link_targets, &list),
            ["a.md: no such heading: b.md#two", "a.md: broken link: c.md"]
        );
    }

    #[test]
    fn notes_need_frontmatter() {
        assert_eq!(
            problems(notes, &[("arc42/a.md", "# A"), ("README.md", "# B")]),
            ["arc42/a.md: no frontmatter"]
        );
    }

    #[test]
    fn requirement_ids_are_unique_and_defined() {
        assert_eq!(
            ids("EDG-01, ADR-0001 and x-EDG-02 (NET-03)"),
            ["EDG-01", "NET-03"]
        );
        let list = [
            ("layers/a.md", "| EDG-01 | x |\n| EDG-01 | y |"),
            ("b.md", "EDG-01 EDG-02 UTF-16"),
        ];
        assert_eq!(
            problems(requirements, &list),
            [
                "layers/a.md: EDG-01 is defined twice",
                "b.md: EDG-02 is not defined"
            ]
        );
    }

    #[test]
    fn decision_index_matches_the_records() {
        let record = "# 1. Use it\n\n## Status\n\nProposed\n";
        let good = "| [0001](../adr/0001-use-it.md) | Use it | Proposed |";
        let wrong = "| [0001](../adr/0001-use-it.md) | Use it | Accepted |";
        let with = |index| {
            problems(
                decisions,
                &[("adr/0001-use-it.md", record), (super::ADR_INDEX, index)],
            )
        };
        assert_eq!(with(good).len(), 0);
        assert_eq!(with(wrong).len(), 1);
    }

    #[test]
    fn logos_are_listed() {
        let list = [
            ("assets/logos/a.svg", "<svg/>"),
            (super::LOGO_LIST, "| `b.svg` | x |"),
        ];
        assert_eq!(problems(logos, &list).len(), 2);
    }

    #[test]
    fn images_are_passive_and_described() {
        let list = [
            ("assets/logos/a.svg", "<svg><script/></svg>"),
            ("assets/diagrams/b.svg", "<svg><title>B</title></svg>"),
            (
                "assets/diagrams/c.svg",
                "<svg><title>C</title><desc>c</desc></svg>",
            ),
        ];
        assert_eq!(problems(images, &list).len(), 2);
    }

    #[test]
    fn only_rust_code_is_allowed() {
        let list = [
            ("a.py", ""),
            ("b", "#!/bin/sh"),
            ("c.rs", "#![allow(x)]"),
            ("d.yml", ""),
        ];
        assert_eq!(problems(languages, &list).len(), 2);
    }

    #[test]
    fn actions_need_a_commit_and_a_version() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        assert!(pinned(&format!("actions/x@{commit} # v1.0.0")));
        assert!(!pinned(&format!("actions/x@{commit}")));
        assert!(!pinned("actions/x@v1 # v1"));
    }
}
