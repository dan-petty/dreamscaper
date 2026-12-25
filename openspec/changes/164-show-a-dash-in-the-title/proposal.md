# Proposal: #164

## Why

The title of the text status in the window shows an empty box instead of a dash (`Dreamscaper RTS [] Genesis Explorer`) because it writes U+2014, which the built-in Bevy font does not contain (#164). The window must show a readable ASCII dash and a test must reject any future non-ASCII character in the text status.

## What Changes

- Replace the em dash U+2014 in the text status title at `src/game/ui.rs:83` with the ASCII hyphen `-` (U+002D). The title becomes `Dreamscaper RTS - Genesis Explorer`.
- Add an integration test in `tests/integration_tests.rs` that runs the game user interface, reads the text status, and asserts that every character is ASCII or a line break. The test fails before the source edit because the title holds U+2014.
- The em dash occurrences in `src/main.rs` stay unchanged: they go to terminal output and the window title, which do not use the Bevy text font.
- No font file is added and no other text changes.
- The change fits one pull request.

## Capabilities

### New Capabilities

- `text-status`: the ASCII-only content contract of the window's text status and its title.

### Modified Capabilities

None.

## Impact

- `src/game/ui.rs` one character in the text status title.
- `tests/integration_tests.rs` one new integration test.
- No dependency, public API, asset or document change.

## Feasibility

**Premise verdict:** holds

At `e8bf2cc`, `git show e8bf2cc:src/game/ui.rs` line 81 writes U+2014 in the text status title; at the current tree the same text is at `src/game/ui.rs:83`. `Cargo.lock` pins `bevy_text` 0.20.1, whose built-in `FiraMono-subset.ttf` holds only ASCII characters, and the issue records a software-rendered window showing an empty box for that character. The text status is spawned by `UiPlugin` through `GamePlugin`, so the existing `game_app()` harness in `tests/integration_tests.rs` can run the UI headlessly and read the `Text` component.

## Existing Tool Considered

The alternatives check of 2026-12-25 in the issue records verdict none: no open, maintained tool or library covers this need. The change builds no library; it edits one character and adds one plain Rust test assertion. Its cost to build, keep and fix is under 1k tokens and under 10 minutes.

Internal code deleted: none.
