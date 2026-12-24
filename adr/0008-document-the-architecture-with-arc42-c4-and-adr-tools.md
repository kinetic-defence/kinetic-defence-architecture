# 8. Document the architecture with arc42, C4 and adr-tools

Date: 2026-12-24

## Status

Accepted

## Context

The first draft had an overview, layer documents, a model and decision records, but no common structure. A reader could not see what was missing, such as quality goals or a glossary. The maintainer asked on 2026-12-24 for the documentation method of another of their projects, [Linux Hello](https://github.com/LinuxHello/linux-hello-architecture): arc42, C4 and adr-tools.

## Decision

**The documentation follows the twelve arc42 sections, the model is C4 in Structurizr DSL, and decisions are kept with adr-tools.**

1. `arc42/` has one note per section. A section without content says **Gap**. Nothing is invented to fill it.
2. `workspace.dsl` is the only source of C4 diagrams. The arc42 notes embed them as generated Mermaid, which GitHub draws. Nobody edits a generated block by hand.
3. `adr/` uses the plain adr-tools format, with no frontmatter, so that every `adr` command and Structurizr's ADR import read the records.
4. The template starts a record as Proposed, because only the maintainer accepts one. adr-tools itself would start it as Accepted.
5. `layers/` stays: one document per KINETIC layer, as the detail behind section 5.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| arc42, C4 and adr-tools | Known structure, and gaps are visible | A change can touch several notes |
| The first draft's own structure | No work | Gaps stay hidden, and contributors must learn it |
| Rendered SVG images instead of Mermaid | Structurizr's own drawing style | Needs a browser and scripts to render, and images to compare |

## Consequences

**Easier:** Finding a subject, seeing gaps, and checking that diagrams match the model exactly.

**Harder:** Large views are crowded in Mermaid. Section names become a convention to keep.

## Verification

`cargo xtask check` and `cargo xtask model --check` pass.

## Sources

- [arc42: overview](https://arc42.org/overview)
- [C4 model](https://c4model.com/)
- [adr-tools](https://github.com/npryce/adr-tools)
- [Structurizr: ADRs in the DSL](https://docs.structurizr.com/dsl/adrs)
