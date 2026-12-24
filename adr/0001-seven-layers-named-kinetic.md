# 1. Defence in depth is organised as seven layers named KINETIC

Date: 2026-12-24

## Status

Accepted

## Context

The starting material described the same architecture three times, with different layers and numbers. Work cannot be divided, or gaps found, without one structure.

## Decision

**KINETIC has seven layers: Kernel, Identity, Network, Edge, Telemetry, Intent and Control.**

1. Each layer has one document in [`layers/`](../layers/README.md), with numbered requirements.
2. Layer numbers 1–7 follow a typical request and stay in diagrams.
3. A new component belongs to exactly one layer.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Seven layers, KINETIC | One name and one checklist | Letters do not follow the numbers |
| Six planes, as in the starting material | Already described | Hides authorisation and recovery |
| NIST CSF functions | Widely known | Describes activities, not where a control sits |

## Consequences

**Easier:** Finding gaps, dividing work, and explaining the design.

**Harder:** Changing the number of layers, because the name depends on it.

## Verification

Every component in `workspace.dsl` belongs to one layer group.
