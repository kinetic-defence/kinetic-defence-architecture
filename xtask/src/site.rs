//! Builds the architecture website with structurizr-site-generatr.
//!
//! The generator cannot read the notes as they are: it takes frontmatter for a heading, and it
//! reads every relative link as a path from the root of the site. So it gets a staged copy, in
//! which frontmatter is gone and each link leads to the page that the generator makes.

use crate::markdown::frontmatter;
use crate::{Error, model, run as run_command};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// structurizr-site-generatr 1.6.0, pinned by digest.
const IMAGE: &str = "ghcr.io/avisi-cloud/structurizr-site-generatr@sha256:2eebdc64f109b0b308e11a821bf2a8f40dd4e5a777cf8b7a2123342e62cf2d5c";
/// The path of the site on GitHub Pages, which is the name of the repository.
const BASE: &str = "/kinetic-defence-architecture/";
const GITHUB: &str = "https://github.com/kinetic-defence/kinetic-defence-architecture";

/// The browser libraries that the generator's pages load: name and version, SHA-512 of the npm
/// package, and the files to keep. The generator would load them from a public CDN. We host them,
/// so that a visitor makes no third-party requests. The versions are those of the generator.
const LIBRARIES: [(&str, &str, &[&str]); 5] = [
    (
        "bulma@1.0.4",
        "15f6fa6065c3899617ddcaaf49b1d6a90f3e2e45fab55a13719b95077966f77b1b0155e53b40fa42539332757a835f2020ba405ea906db3f617fdcf88428f3da",
        &["LICENSE", "css/bulma.min.css"],
    ),
    (
        "lunr@2.3.9",
        "cd35370da65a17746df6b84ddee04c1900f7743dbfbc542a9ef6420efe1d97988ecead88650a93c6ef74af813927e9cfef42778a5a950ab6e1a3679669e5bc3b",
        &["LICENSE", "lunr.min.js"],
    ),
    (
        "lunr-languages@1.20.0",
        "dcb56013b7a4597b74e0d05c8bf8639be3572715d97915eec8294bd240341ce37204e8f184fdd9424b9620ce0e937a5b7a9b545bfae3dd7709709b8954fc0f60",
        &["LICENSE", "min/lunr.stemmer.support.min.js"],
    ),
    (
        "mermaid@11.15.0",
        "a5331b71fdeb59db4b8981a99a84e31c4a5e63cb1e8b2eac47ef670fb2ceb3c29f51b1c4e25394029ad346a440716490e8c429757f9812cc5286d1ac20db4fb7",
        &[
            "LICENSE",
            "dist/mermaid.esm.min.mjs",
            "dist/chunks/mermaid.esm.min",
        ],
    ),
    (
        "svg-pan-zoom@3.6.2",
        "2709ef4567d52b0fd7cdf7ba8eb885c9f7b2fe55892eae1b521da3c284790a1590b90a0e1fc14487597f6c4a78ea21c7287109588c852444db6b3adac4d5840a",
        &["LICENSE", "dist/svg-pan-zoom.min.js"],
    ),
];

/// What stands before a link in a page. The generator writes the last one in every page.
const LINKS: [&str; 4] = [
    " href=\"",
    " xlink:href=\"",
    " src=\"",
    "import mermaid from '",
];

/// Extends the model for the website only. The colours are those of the brand kit.
const SITE_DSL: &str = r##"workspace extends workspace.dsl {
    !docs docs
    !adrs adr
    views {
        properties {
            // AnchorLink gives each heading an id, so that links to a section work.
            "generatr.markdown.flexmark.extensions" "Tables,AnchorLink,GfmStrikethrough"
            // This exporter keeps the colours that workspace.dsl gives to each kind of element.
            "generatr.site.exporter" "structurizr"
            "generatr.site.cdn" "/kinetic-defence-architecture/vendor"
            "generatr.style.colors.primary" "#162436"
            "generatr.style.colors.secondary" "#ffffff"
            "generatr.style.logoPath" "logo.svg"
            "generatr.style.faviconPath" "favicon-32.png"
            "generatr.style.customStylesheet" "site.css"
        }
    }
}
"##;

/// A note that becomes a page.
struct Page {
    /// Its address on the site, with a slash at both ends.
    url: String,
    /// Its file name in the staged copy. The generator orders the menu by it.
    staged: String,
    text: String,
}

/// Pages by the path of their note in the repository.
type Pages = BTreeMap<String, Page>;

/// Builds the site in `target/site` and checks its links.
pub fn run(root: &Path) -> Result<String, Error> {
    let stage = root.join("target/site-stage");
    let site = root.join("target/site").join(BASE.trim_matches('/'));
    for directory in [&stage, &root.join("target/site")] {
        if directory.exists() {
            fs::remove_dir_all(directory).map_err(|error| in_file(directory, &error))?;
        }
    }
    fs::create_dir_all(&site).map_err(|error| in_file(&site, &error))?;

    let dsl = read(&root.join("workspace.dsl"))?;
    let pages = pages(root)?;
    for (path, page) in &pages {
        let text = rewrite(path, page, &pages, &dsl, root)?;
        write(&stage.join(&page.staged), &text)?;
    }
    // The site lists the records for the whole workspace. Without this they would appear twice.
    let (before, after) = dsl
        .split_once("!adrs adr\n")
        .ok_or("site: workspace.dsl has no `!adrs adr`")?;
    write(&stage.join("workspace.dsl"), &format!("{before}\n{after}"))?;
    write(&stage.join("site.dsl"), SITE_DSL)?;
    copy(&root.join("site"), &stage.join("assets"))?;
    for images in ["diagrams", "logos"] {
        let from = root.join("assets").join(images);
        copy(&from, &stage.join("assets").join(images))?;
    }

    let mut generator = model::container(model::engine()?)?;
    generator
        .args(["-e", "HOME=/tmp"])
        .args(["-v", &format!("{}:/w:ro,z", stage.display())])
        .args(["-v", &format!("{}:/out:z", site.display())])
        .args([IMAGE, "generate-site", "--workspace-file", "/w/site.dsl"])
        .args(["--assets-dir", "/w/assets", "--output-dir", "/out"])
        .args(["--default-branch", "main", "--branches", "main"]);
    run_command(&mut generator)?;
    libraries(root, &site.join("vendor"))?;

    let (count, problems) = check(&site)?;
    if problems.is_empty() {
        Ok(format!("site: {count} pages in {}", site.display()))
    } else {
        Err(format!(
            "site: {} problems\n  {}",
            problems.len(),
            problems.into_iter().collect::<Vec<_>>().join("\n  ")
        ))
    }
}

fn in_file(path: &Path, error: &dyn std::fmt::Display) -> Error {
    format!("{}: {error}", path.display())
}

fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|error| in_file(path, &error))
}

fn write(path: &Path, text: &str) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| in_file(parent, &error))?;
    }
    fs::write(path, text).map_err(|error| in_file(path, &error))
}

/// Returns the entries of a directory in name order.
fn list(directory: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut paths = fs::read_dir(directory)
        .and_then(|entries| {
            entries
                .map(|entry| Ok(entry?.path()))
                .collect::<Result<Vec<_>, std::io::Error>>()
        })
        .map_err(|error| in_file(directory, &error))?;
    paths.sort();
    Ok(paths)
}

/// Copies a directory and everything in it.
fn copy(from: &Path, to: &Path) -> Result<(), Error> {
    fs::create_dir_all(to).map_err(|error| in_file(to, &error))?;
    for path in list(from)? {
        let target = to.join(path.file_name().unwrap_or_default());
        if path.is_dir() {
            copy(&path, &target)?;
        } else {
            fs::copy(&path, &target).map_err(|error| in_file(&path, &error))?;
        }
    }
    Ok(())
}

/// Reads the notes, and works out the page of each.
fn pages(root: &Path) -> Result<Pages, Error> {
    let mut pages = Pages::new();
    for directory in ["arc42", "layers", "adr"] {
        for path in list(&root.join(directory))? {
            if path.extension().is_none_or(|ext| ext != "md") {
                continue;
            }
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            let text = read(&path)?;
            let page = page(directory, &file, &text).map_err(|error| in_file(&path, &error))?;
            pages.insert(format!("{directory}/{file}"), page);
        }
    }
    Ok(pages)
}

fn page(directory: &str, file: &str, text: &str) -> Result<Page, Error> {
    let body = frontmatter(text).map_or(text, |front| &text[front.len() + "---\n\n---\n".len()..]);
    if directory == "adr" {
        let number: u32 = file
            .split('-')
            .next()
            .and_then(|number| number.parse().ok())
            .ok_or("no record number")?;
        return Ok(Page {
            url: format!("/decisions/{number}/"),
            staged: format!("adr/{file}"),
            text: body.to_owned(),
        });
    }
    let title = body
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .ok_or("no title")?;
    let mut text = body.to_owned();
    let (url, staged) = match (directory, file) {
        // The first note in name order becomes the start page.
        ("arc42", "README.md") => ("/".to_owned(), "docs/00-index.md".to_owned()),
        ("arc42", _) => (address(title), format!("docs/{file}")),
        (_, "README.md") => (address(title), "docs/20-layers.md".to_owned()),
        _ => {
            // "K — Kernel" sorts and reads badly in a menu. "Layer 5: Kernel" does not.
            let number = body
                .split_once("**Layer ")
                .and_then(|(_, rest)| rest.split(':').next())
                .ok_or("no layer number")?;
            let name = title.rsplit(' ').next().unwrap_or(title);
            let new = format!("Layer {number}: {name}");
            text = body.replacen(&format!("# {title}"), &format!("# {new}"), 1);
            (address(&new), format!("docs/2{number}-{file}"))
        }
    };
    Ok(Page { url, staged, text })
}

/// The address that the generator gives to a page with this title (`StringUtilities.kt`).
fn address(title: &str) -> String {
    let name = title.to_lowercase();
    let name = name.split_whitespace().collect::<Vec<_>>().join("-");
    format!("/{}/", name.replace(|c| "|\\?*<\":>+[]/'".contains(c), ""))
}

/// Returns the note as the generator needs it: links to pages, and diagrams from the model.
fn rewrite(
    path: &str,
    page: &Page,
    pages: &Pages,
    dsl: &str,
    root: &Path,
) -> Result<String, Error> {
    let mut out = String::with_capacity(page.text.len());
    let mut fenced = false;
    let text = embed(&page.text, dsl)?;
    for line in text.lines() {
        let fence = line.trim_start().starts_with("```");
        fenced ^= fence;
        // The site is light only, so it needs no pictures for a dark page.
        if fenced || fence {
            out.push_str(line);
        } else {
            let line = without_dark(line);
            for (index, part) in line.split('`').enumerate() {
                if index > 0 {
                    out.push('`');
                }
                if index % 2 == 0 {
                    let part = links(part, "](", ')', |link| target(link, path, pages, root))?;
                    // The generator leaves HTML alone, so these links must be relative already.
                    let up = "../".repeat(page.url.matches('/').count() - 1);
                    let html = |link: &str| {
                        target(link, path, pages, root).map(|to| match to.strip_prefix('/') {
                            Some(to) => format!("{up}{to}"),
                            None => to,
                        })
                    };
                    let part = links(&part, "src=\"", '"', html)?;
                    out.push_str(&links(&part, "href=\"", '"', html)?);
                } else {
                    out.push_str(part);
                }
            }
        }
        out.push('\n');
    }
    Ok(out)
}

/// Removes `<source …>`, the picture for a dark page.
fn without_dark(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once("<source ") {
        out.push_str(before);
        rest = after.split_once('>').map_or("", |(_, after)| after);
    }
    out + rest
}

/// Replaces every link between `open` and `close`.
fn links(
    text: &str,
    open: &str,
    close: char,
    replace: impl Fn(&str) -> Result<String, Error>,
) -> Result<String, Error> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(open) {
        let (before, after) = rest.split_at(start + open.len());
        let Some(end) = after.find(close) else { break };
        out.push_str(before);
        out.push_str(&replace(&after[..end])?);
        rest = &after[end..];
    }
    Ok(out + rest)
}

/// Turns a link of a note into an address on the site, or on GitHub if the site has no such page.
fn target(link: &str, from: &str, pages: &Pages, root: &Path) -> Result<String, Error> {
    if link.contains("://") || link.starts_with("mailto:") || link.starts_with("embed:") {
        return Ok(link.to_owned());
    }
    let (path, anchor) = link.split_once('#').unwrap_or((link, ""));
    let path = crate::check::resolve(from, path)
        .ok_or_else(|| format!("{from}: link leaves the repository: {link}"))?;
    let hash = if anchor.is_empty() { "" } else { "#" };
    if let Some(page) = pages.get(&path) {
        // GitHub keeps `_` in the anchor of a heading. The generator makes it `-`.
        return Ok(format!("{}{hash}{}", page.url, anchor.replace('_', "-")));
    }
    let svg = Path::new(&path).extension().is_some_and(|ext| ext == "svg");
    if let Some(image) = path.strip_prefix("assets/").filter(|_| svg) {
        return Ok(format!("/{image}"));
    }
    let kind = if root.join(&path).is_dir() {
        "tree"
    } else {
        "blob"
    };
    Ok(format!("{GITHUB}/{kind}/main/{path}{hash}{anchor}"))
}

/// Lets the generator draw the structure diagrams, with links into the model.
///
/// Sequence diagrams stay Mermaid, because the generator would draw them as boxes and arrows.
fn embed(text: &str, dsl: &str) -> Result<String, Error> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("<!-- c4:") {
        let (key, after) = after.split_once(" -->").ok_or("marker is not closed")?;
        let (block, after) = after
            .split_once(&format!("<!-- /c4:{key} -->"))
            .ok_or_else(|| format!("no end marker for {key}"))?;
        out.push_str(before);
        if block.contains("```mermaid\nsequenceDiagram") {
            out.push_str(block);
        } else {
            let caption = dsl
                .split_once(&format!("\"{key}\" \""))
                .and_then(|(_, rest)| rest.split('"').next())
                .ok_or_else(|| format!("workspace.dsl does not describe view {key}"))?;
            out.push_str("![");
            out.push_str(caption);
            out.push_str("](embed:");
            out.push_str(key);
            out.push(')');
        }
        rest = after;
    }
    Ok(out + rest)
}

/// Downloads the browser libraries, or takes them from the cache, and unpacks what the site needs.
fn libraries(root: &Path, vendor: &Path) -> Result<(), Error> {
    let cache = root.join("target/npm");
    fs::create_dir_all(&cache).map_err(|error| in_file(&cache, &error))?;
    for (library, sum, keep) in LIBRARIES {
        let (name, version) = library.split_once('@').ok_or("no version")?;
        let package = format!("{name}-{version}.tgz");
        let archive = cache.join(&package);
        if !archive.exists() {
            let url = format!("https://registry.npmjs.org/{name}/-/{package}");
            run_command(
                Command::new("curl")
                    .args(["--fail", "--silent", "--show-error", "--location"])
                    .args(["--proto", "=https", "--retry", "5", "--output"])
                    .args([&archive, Path::new(&url)]),
            )?;
        }
        let found = run_command(Command::new("sha512sum").arg(&archive))?;
        if found.split(' ').next() != Some(sum) {
            fs::remove_file(&archive).map_err(|error| in_file(&archive, &error))?;
            return Err(format!("site: {package} has the wrong checksum"));
        }
        let to = vendor.join(library);
        fs::create_dir_all(&to).map_err(|error| in_file(&to, &error))?;
        run_command(
            Command::new("tar")
                .arg("-xzf")
                .arg(&archive)
                .arg("-C")
                .arg(&to)
                .arg("--strip-components=1")
                .args(keep.iter().map(|file| format!("package/{file}"))),
        )?;
        // Source maps are larger than the code, and only of use to the library's developers.
        remove_maps(&to)?;
    }
    Ok(())
}

fn remove_maps(directory: &Path) -> Result<(), Error> {
    for path in list(directory)? {
        if path.is_dir() {
            remove_maps(&path)?;
        } else if path.extension().is_some_and(|ext| ext == "map") {
            fs::remove_file(&path).map_err(|error| in_file(&path, &error))?;
        }
    }
    Ok(())
}

/// Checks that every link inside the site leads to a page and a heading, and that no page loads
/// anything from another site. Returns the number of pages and the problems.
fn check(site: &Path) -> Result<(usize, BTreeSet<String>), Error> {
    let site = &site.canonicalize().map_err(|error| in_file(site, &error))?;
    let mut html = BTreeMap::new();
    collect(site, &mut html)?;
    let mut problems = BTreeSet::new();
    for (path, text) in &html {
        let name = path.strip_prefix(site).unwrap_or(path).display();
        for link in attributes(text, &LINKS) {
            if link.contains("://")
                || ["//", "mailto:", "data:"]
                    .iter()
                    .any(|start| link.starts_with(start))
            {
                continue;
            }
            let (file, anchor) = link.split_once('#').unwrap_or((link, ""));
            let file = file.split('?').next().unwrap_or(file);
            let mut to = match file.strip_prefix(BASE) {
                Some(file) => site.join(file),
                None if file.is_empty() => path.clone(),
                None => path.parent().unwrap_or(site).join(file),
            };
            if to.is_dir() {
                to.push("index.html");
            }
            match to.canonicalize() {
                Ok(to) if to.starts_with(site) => {
                    let found = |text: &String| {
                        attributes(text, &[" id=\"", " name=\""]).any(|id| id == anchor)
                    };
                    if !anchor.is_empty() && !html.get(&to).is_some_and(found) {
                        problems.insert(format!("{name}: no such heading: {link}"));
                    }
                }
                _ => {
                    problems.insert(format!("{name}: broken link: {link}"));
                }
            }
        }
        for tag in text.split('<') {
            let tag = tag.split('>').next().unwrap_or(tag);
            let loads = tag.starts_with("link ") || tag.contains(" src=\"");
            if loads && (tag.contains("=\"http") || tag.contains("=\"//")) {
                problems.insert(format!("{name}: loads from another site: <{tag}>"));
            }
        }
    }
    Ok((html.len(), problems))
}

/// Reads all pages below a directory.
fn collect(directory: &Path, html: &mut BTreeMap<PathBuf, String>) -> Result<(), Error> {
    for path in list(directory)? {
        if path.is_dir() {
            collect(&path, html)?;
        } else if path.extension().is_some_and(|ext| ext == "html") {
            let text = read(&path)?.replace("&amp;", "&");
            html.insert(path, text);
        }
    }
    Ok(())
}

/// Returns what stands between each opening and the quote that closes it.
fn attributes<'a>(text: &'a str, openings: &'a [&str]) -> impl Iterator<Item = &'a str> {
    openings.iter().flat_map(move |open| {
        let quote = if open.ends_with('\'') { '\'' } else { '"' };
        text.split(open)
            .skip(1)
            .filter_map(move |rest| rest.split(quote).next())
    })
}

#[cfg(test)]
mod tests {
    use super::{BASE, Pages, address, check, embed, page, rewrite, without_dark, write};
    use std::path::Path;

    fn site(notes: &[(&str, &str, &str)]) -> Pages {
        notes
            .iter()
            .map(|(directory, file, text)| {
                let page = page(directory, file, text).unwrap();
                (format!("{directory}/{file}"), page)
            })
            .collect()
    }

    fn staged(pages: &Pages, path: &str) -> String {
        rewrite(path, &pages[path], pages, "", Path::new("/nowhere")).unwrap()
    }

    #[test]
    fn addresses_match_the_generator() {
        assert_eq!(
            address("8. The ideas, explained"),
            "/8.-the-ideas,-explained/"
        );
        assert_eq!(address("Layer 1: Edge"), "/layer-1-edge/");
    }

    #[test]
    fn frontmatter_goes_and_layers_get_a_number() {
        let pages = site(&[(
            "layers",
            "edge.md",
            "---\na: b\n---\n\n# E — Edge\n\n**Layer 1: X.**",
        )]);
        let page = &pages["layers/edge.md"];
        assert_eq!(page.text, "\n# Layer 1: Edge\n\n**Layer 1: X.**");
        assert_eq!(page.url, "/layer-1-edge/");
        assert_eq!(page.staged, "docs/21-edge.md");
    }

    #[test]
    fn links_lead_to_pages_files_and_other_sites() {
        let pages = site(&[
            (
                "arc42",
                "a.md",
                "# A\n[1](b.md#x_y) [2](../adr/0003-c.md) [`3`](../LICENSE) [4](https://x.y) `[5](b.md)`\n```\n[6](b.md)\n```",
            ),
            ("arc42", "b.md", "# 2. B"),
            ("adr", "0003-c.md", "# 3. C"),
        ]);
        assert_eq!(
            staged(&pages, "arc42/a.md"),
            "# A\n[1](/2.-b/#x-y) [2](/decisions/3/) [`3`](https://github.com/kinetic-defence/kinetic-defence-architecture/blob/main/LICENSE) [4](https://x.y) `[5](b.md)`\n```\n[6](b.md)\n```\n"
        );
    }

    #[test]
    fn images_are_relative_in_html_only() {
        let pages = site(&[(
            "arc42",
            "a.md",
            "# A\n![i](../assets/diagrams/i.svg) <img src=\"../assets/logos/l.svg\">",
        )]);
        assert_eq!(
            staged(&pages, "arc42/a.md"),
            "# A\n![i](/diagrams/i.svg) <img src=\"../logos/l.svg\">\n"
        );
    }

    #[test]
    fn dark_pictures_go() {
        let line = r#"<picture><source media="x" srcset="d.svg"><img src="l.svg"></picture>"#;
        assert_eq!(
            without_dark(line),
            r#"<picture><img src="l.svg"></picture>"#
        );
    }

    #[test]
    fn structure_is_embedded_and_sequences_stay() {
        let block = |body: &str| {
            format!("a\n<!-- c4:K -->\n\n```mermaid\n{body}\n```\n\n<!-- /c4:K -->\nb")
        };
        let dsl = "container x \"K\" \"What it shows.\" {";
        assert_eq!(
            embed(&block("graph TB"), dsl).unwrap(),
            "a\n![What it shows.](embed:K)\nb"
        );
        assert!(
            embed(&block("sequenceDiagram"), dsl)
                .unwrap()
                .contains("sequenceDiagram")
        );
        assert!(embed(&block("graph TB"), "").is_err());
        assert!(embed("<!-- c4:K -->", dsl).is_err());
    }

    #[test]
    fn broken_links_and_foreign_files_are_found() {
        let site = std::env::temp_dir().join(format!("kinetic-site-{}", std::process::id()));
        let good = format!(
            "<h1 id=\"top\">A</h1><a href=\"b/#x\">1</a><a xlink:href=\"b\">2</a><a href=\"{BASE}b/\">3</a>\
             <a href=\"#top\">4</a><a href=\"https://x.y\">5</a><img src=\"i.svg\">"
        );
        write(&site.join("index.html"), &good).unwrap();
        write(&site.join("b/index.html"), "<p id=\"x\">").unwrap();
        write(&site.join("i.svg"), "").unwrap();
        let clean = check(&site).unwrap();
        let bad = "<a href=\"none/\"><a href=\"b/#no\"><a xlink:href=\"c/\"><a href=\"../../\">\
                   <script src=\"https://x.y/z.js\"><link rel=\"stylesheet\" href=\"//x.y/z.css\">\
                   <script>import mermaid from '/kinetic-defence-architecture/vendor/m.mjs';";
        write(&site.join("index.html"), bad).unwrap();
        let broken = check(&site).unwrap();
        std::fs::remove_dir_all(&site).unwrap();
        assert_eq!((clean.0, clean.1.len()), (2, 0));
        assert_eq!(broken.1.len(), 7, "{:#?}", broken.1);
    }
}
