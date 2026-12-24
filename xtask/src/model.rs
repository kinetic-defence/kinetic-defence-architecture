//! Validates the C4 model and keeps its diagrams in the arc42 notes current.

use crate::{Error, run as run_command};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

/// Structurizr v2026.09.19, pinned by digest.
const IMAGE: &str = "docker.io/structurizr/structurizr@sha256:4cadb3a52ba0dcca28e31ee0d68325d13bc27a90e067b6b793089eab0fa7dfac";

/// Structurizr draws graphs on white, so a dark page theme would make the labels unreadable.
/// Sequence diagrams have no background of their own, and follow the theme of the page.
const THEME: &str = r#"%%{init: {"theme": "default"}}%%"#;

/// Validates and inspects the model, then updates or compares the diagrams.
pub fn run(root: &Path, check: bool) -> Result<String, Error> {
    let out = root.join("target/model");
    if out.exists() {
        std::fs::remove_dir_all(&out).map_err(|error| format!("{}: {error}", out.display()))?;
    }
    std::fs::create_dir_all(&out).map_err(|error| format!("{}: {error}", out.display()))?;

    let engine = engine()?;
    structurizr(engine, root, &out, &["validate"])?;
    // Without this, findings that workspace.dsl sets to "ignore" still fail the run.
    let severity = ["inspect", "-severity", "error,warning,info"];
    structurizr(engine, root, &out, &severity)?;
    structurizr(
        engine,
        root,
        &out,
        &["export", "-f", "mermaid", "-o", "/out"],
    )?;
    let views = views(&out)?;

    let mut stale = Vec::new();
    let mut used = BTreeSet::new();
    let notes = std::fs::read_dir(root.join("arc42")).map_err(|error| format!("arc42: {error}"))?;
    for entry in notes {
        let path = entry.map_err(|error| format!("arc42: {error}"))?.path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let name = path.display();
        let old = std::fs::read_to_string(&path).map_err(|error| format!("{name}: {error}"))?;
        let new = embed(&old, &views, &mut used).map_err(|error| format!("{name}: {error}"))?;
        if new != old {
            stale.push(name.to_string());
            if !check {
                std::fs::write(&path, new).map_err(|error| format!("{name}: {error}"))?;
            }
        }
    }
    let unused: Vec<&str> = views
        .keys()
        .filter(|key| !used.contains(*key))
        .map(String::as_str)
        .collect();
    if !unused.is_empty() {
        return Err(format!("model: views in no note: {}", unused.join(", ")));
    }
    if check && !stale.is_empty() {
        stale.sort();
        return Err(format!(
            "model: out of date, run `cargo xtask model`:\n  {}",
            stale.join("\n  ")
        ));
    }
    Ok(format!(
        "model: valid, {} diagrams, {} notes {}",
        views.len(),
        stale.len(),
        if check { "out of date" } else { "updated" }
    ))
}

/// Finds a container engine.
pub fn engine() -> Result<&'static str, Error> {
    ["podman", "docker"]
        .into_iter()
        .find(|engine| run_command(Command::new(engine).arg("--version")).is_ok())
        .ok_or_else(|| "model: needs Docker or Podman".to_owned())
}

/// Starts a command that runs a container as the caller, without network access.
pub fn container(engine: &str) -> Result<Command, Error> {
    let id = |flag| run_command(Command::new("id").arg(flag)).map(|id| id.trim().to_owned());
    let mut command = Command::new(engine);
    command.args(["run", "--rm", "--network", "none"]);
    if engine == "podman" {
        command.arg("--userns=keep-id");
    }
    command.args(["--user", &format!("{}:{}", id("-u")?, id("-g")?)]);
    Ok(command)
}

/// Runs Structurizr with the repository read-only.
fn structurizr(engine: &str, root: &Path, out: &Path, args: &[&str]) -> Result<String, Error> {
    let mut command = container(engine)?;
    command
        .args(["-v", &format!("{}:/w:ro,z", root.display())])
        .args(["-v", &format!("{}:/out:z", out.display())])
        .args(["-w", "/w", IMAGE])
        .arg(args[0])
        .args(["-w", "/w/workspace.dsl"])
        .args(&args[1..]);
    run_command(&mut command)
}

/// Reads the exported diagrams, by view key.
fn views(out: &Path) -> Result<BTreeMap<String, String>, Error> {
    let mut views = BTreeMap::new();
    let entries = std::fs::read_dir(out).map_err(|error| format!("{}: {error}", out.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|error| format!("{}: {error}", out.display()))?
            .path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let key = name
            .strip_prefix("structurizr-")
            .and_then(|name| name.strip_suffix(".mmd"));
        // Structurizr exports the key of each diagram as a separate file.
        if let Some(key) = key.filter(|key| !key.ends_with("-key")) {
            let text =
                std::fs::read_to_string(&path).map_err(|error| format!("{name}: {error}"))?;
            views.insert(key.to_owned(), text);
        }
    }
    if views.is_empty() {
        return Err("model: Structurizr exported no views".to_owned());
    }
    Ok(views)
}

/// Replaces the text between `<!-- c4:KEY -->` and `<!-- /c4:KEY -->`.
fn embed(
    note: &str,
    views: &BTreeMap<String, String>,
    used: &mut BTreeSet<String>,
) -> Result<String, Error> {
    let mut out = String::with_capacity(note.len());
    let mut rest = note;
    while let Some(start) = rest.find("<!-- c4:") {
        let key_start = start + "<!-- c4:".len();
        let key = rest[key_start..]
            .split_once(" -->")
            .map(|(key, _)| key)
            .ok_or("marker is not closed")?;
        let view = views.get(key).ok_or_else(|| format!("no view {key}"))?;
        if !used.insert(key.to_owned()) {
            return Err(format!("view {key} is embedded twice"));
        }
        let end_marker = format!("<!-- /c4:{key} -->");
        let end = rest
            .find(&end_marker)
            .ok_or_else(|| format!("no end marker for {key}"))?;
        out.push_str(&rest[..start]);
        let view = view.trim_end();
        let theme = if view.starts_with("sequenceDiagram") {
            String::new()
        } else {
            format!("{THEME}\n")
        };
        // The exporter fills the area under each curve white, which hides labels.
        let view = view.replace(
            "linkStyle default fill:#ffffff",
            "linkStyle default fill:none,stroke:#475569",
        );
        write!(
            out,
            "<!-- c4:{key} -->\n\n```mermaid\n{theme}{view}\n```\n\n{end_marker}"
        )
        .map_err(|error| error.to_string())?;
        rest = &rest[end + end_marker.len()..];
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{THEME, embed};
    use std::collections::{BTreeMap, BTreeSet};

    fn embed_a(note: &str) -> Result<String, String> {
        let views = BTreeMap::from([("A".to_owned(), "graph TB\n".to_owned())]);
        embed(note, &views, &mut BTreeSet::new())
    }

    #[test]
    fn embedding_fills_the_block_and_is_stable() {
        let filled = embed_a("x\n<!-- c4:A -->\n<!-- /c4:A -->\ny").unwrap();
        assert_eq!(
            filled,
            format!("x\n<!-- c4:A -->\n\n```mermaid\n{THEME}\ngraph TB\n```\n\n<!-- /c4:A -->\ny")
        );
        assert_eq!(embed_a(&filled).unwrap(), filled);
    }

    #[test]
    fn sequence_diagrams_follow_the_page_theme() {
        let views = BTreeMap::from([("A".to_owned(), "sequenceDiagram\n".to_owned())]);
        let filled = embed(
            "<!-- c4:A -->\n<!-- /c4:A -->",
            &views,
            &mut BTreeSet::new(),
        )
        .unwrap();
        assert!(!filled.contains(THEME));
    }

    #[test]
    fn unknown_repeated_or_open_blocks_fail() {
        assert!(embed_a("<!-- c4:B -->\n<!-- /c4:B -->").is_err());
        assert!(embed_a("<!-- c4:A -->").is_err());
        let block = "<!-- c4:A -->\n<!-- /c4:A -->\n";
        assert!(embed_a(&block.repeat(2)).is_err());
    }
}
