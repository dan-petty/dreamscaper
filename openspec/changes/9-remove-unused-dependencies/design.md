# Design

## Decisions

- **The feature `wasm` stays, with the value `["webgl2"]`.** `scripts/build.sh`, the README and the job `build-wasm` name it, so removing it breaks them. It now selects the one thing that the web target needs from this crate.
- **`serde_json` stays.** The terrain-config item (#5) needs it, and removing it now means adding it again.

## Rejected alternatives

- **Remove the feature `wasm`.** The build script and the CI job pass `--features wasm`, so each would change and the feature `webgl2` would carry the meaning twice.
- **Add `cargo machete` to CI.** The issue says no new CI step is needed: one confirmation is enough.
