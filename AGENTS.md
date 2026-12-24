# AGENTS.md

Rules for every person and agent that writes in this repository.

## Content

- **Say what exists.** Mark each part as proposed, built or verified. Never claim a test that was not run.
- **Nothing private.** No secrets, real addresses, host names, personal data or details of a real environment. This repository is public.
- **One layer per component.** Use the seven names and the numbers 1–7.
- **One source of truth per item.** The ownership table in [Intent](layers/intent.md#ownership) applies.
- **Requirements** have fixed IDs, such as `EDG-01`, and a way to verify them. Never reuse an ID.
- **Facts from outside need a source.** Label assumptions, and write **Gap** where content is missing.

## Projects and code

- **Reuse before writing** ([ADR-0006](adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md)). A new project needs a layer, a purpose and an OSI-approved licence. Another licence needs its own ADR.
- **Our own code is Rust** ([ADR-0007](adr/0007-write-our-own-code-only-in-rust.md)), scripts included.
- **Logos** need published terms that allow the use. Record the source and terms in [the logo list](assets/logos/README.md).

## Decisions and diagrams

- **ADRs** are made with `adr new` and listed in [section 9](arc42/09-architecture-decisions.md). Only the maintainer accepts one. Once accepted, it is superseded, not rewritten.
- **Diagrams of the system** come from `workspace.dsl`. Never edit the text between `c4:` markers by hand. Mermaid written by hand is for simple explanations only.
- **Pictures** in `assets/diagrams/` are SVG with their own background, so that they work on light and dark pages. Give each a `<title>` and a `<desc>`, and never let colour alone carry meaning.
- **Matching pictures.** `threats-by-layer.svg`, `risk-matrix.svg`, `what-keeps-working.svg`, `build-phases.svg`, `runway.svg` and `integration-heatmap.svg` repeat tables in sections 6, 7, 8 and 11. Change both together.
- **Website.** It is built from the notes and the model, never edited. After a change to a title, link or picture, run `cargo xtask site`.

## Reader

The `arc42/` notes are for a reader with little prior knowledge. Say what each section teaches, explain a term before you use it or link to [the ideas, explained](arc42/08-concepts-explained.md), and add new terms to the glossary.

## Form

- Notes in `arc42/` and `layers/` need frontmatter.
- British English, plain and direct. Relative Markdown links, no wikilinks.
- Pin every GitHub Action to a commit, with its version in a comment. The organisation allows GitHub's own actions only.

## Before you report a change as done

```bash
cargo fmt --all --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked
```

```bash
cargo xtask check && cargo xtask model --check
```

Branch, sign and sign off your commits, and open a pull request. An agent does not sign off for a person.
