# Design

## Context

See `proposal.md` - Why. `UiPlugin` spawns one `Text` entity and updates its string in `update_hud_text` (`src/game/ui.rs:42`). The title line is written at `src/game/ui.rs:83` with U+2014. `GamePlugin` registers `UiPlugin`, so `game_app()` in `tests/integration_tests.rs` already constructs the UI without a window or GPU.

## Goals / Non-Goals

**Goals:**

- The text status title shows an ASCII dash in Bevy's built-in font.
- A headless integration test fails when any character of the text status is outside ASCII and is not a line break.

**Non-Goals:**

- Adding a font asset or a font loader.
- Changing the em dashes in terminal output or the window title in `src/main.rs`.
- Changing the layout, content or update rate of the text status.

## Decisions

- **Use `-` (U+002D) for the title separator.** It is present in the built-in `FiraMono-subset.ttf` of `bevy_text` 0.20.1 and matches the issue's proposed remedy. Alternative rejected: adding a font file with U+2014, because the issue rules out an extra asset for one glyph and it adds loading and packaging work. Alternative rejected: another Unicode dash such as U+2013, because it also falls outside the ASCII font subset and fails the new contract.
- **Query the `Text` component in a new test in `tests/integration_tests.rs`.** The test builds `game_app()`, runs two updates so the `Startup` spawn and the `Update` text refresh have run, and collects the `Text` components. It asserts there is one text status and that every character satisfies `c.is_ascii() || c == '\n'`. Alternative rejected: a separate windowed test, because the UI plugin needs no renderer to produce its text and the existing integration harness runs without a display or GPU.

## Risks / Trade-offs

- A new non-text `Text` entity would make the test see more than one entity and fail → the test asserts one `Text` entity and names the text status in its failure message, so the next author updates the selector deliberately.
- The test checks the string content, not glyph rendering → it directly enforces the ASCII-only font constraint that caused the visible box, so it covers the root cause.

## Open Questions

None.
