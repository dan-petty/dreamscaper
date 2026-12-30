# Proposal

## Why

`README.md` and `docs/architecture.md` repeat one drawing as text characters. The table and the list below them name the same modules with their work, and a screen reader reads each line and corner as a character (#198). Nine headings of the README start with an emoji, which a screen reader reads before the heading.

## What Changes

- The two text drawings are gone. One sentence of the README says that `src/main.rs` starts the plugins of the two layers.
- The nine headings have no emoji.

The change fits one pull request. It alters documents only, so it has no spec delta. It deletes no internal code.

## Impact

- `README.md`, `docs/architecture.md`

## Feasibility

`src/main.rs` adds `EnginePlugin` and `GamePlugin`. No link of the repository points to one of the nine headings.

## Existing Tool Considered

A Mermaid flowchart repeats the table, and the Pages site of this repository does not load the Mermaid library. The change needs no tool.
