# Tasks

## 1. Text status title

Kind: behavior.

- [ ] 1.1 Add an integration test in `tests/integration_tests.rs` that runs `game_app()` through the user interface, reads the single text status `Text`, and asserts that every character is ASCII or a line break, and that the title contains `Dreamscaper RTS - Genesis Explorer`
  - Verification: `$ cargo test --test integration_tests text_status` reports the new test failing on U+2014 before the source edit
- [ ] 1.2 Replace the em dash U+2014 with the ASCII hyphen `-` (U+002D) in the text status title at `src/game/ui.rs:83`
  - Verification: `$ cargo test --test integration_tests text_status` passes
- [ ] 1.3 Run the full test suite
  - Verification: `$ cargo test` passes
- [ ] 1.4 Run the repository formatting check
  - Verification: `$ cargo fmt --all -- --check` exits 0
- [ ] 1.5 Run the repository lint check
  - Verification: `$ cargo clippy --all-targets --all-features -- -D warnings` exits 0

## Workflow follow-up

- Pending an agent: run `cargo test --test integration_tests text_status` after merge and post one comment that the text status ASCII test passes.
