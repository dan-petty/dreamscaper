# Design

## Decisions

- **Put "What Runs Today" and "Planned" at the top of the README.** A reader sees the state and the vision of the project before the build steps. The two sections replace the feature list and the roadmap, so each fact has one place.
- **List unit movement as planned.** The steering system exists, but units stay in their cell at normal frame rates. #3 owns the fix and moves the entry.
- **Read the Bevy version from `Cargo.toml` in the badge.** Renovate changes only the manifest and the lock file.
- **State "latest stable Rust".** `rust-toolchain.toml` selects the `stable` channel.
- **Keep the `android` and `ios` rows of the features table.** The table must match `[features]`. #92 removes the features and the rows.

## Rejected alternatives

- **Delete the features that are not built.** The project loses the record of its direction.
- **Say that steering runs on the CPU, with no other word.** A reader expects units that move.
- **Add `rust-version` to `Cargo.toml`.** Each Bevy update would need a manual edit of the value.
- **A test that reads the documents.** It checks words and not behavior, and the project must maintain it.
