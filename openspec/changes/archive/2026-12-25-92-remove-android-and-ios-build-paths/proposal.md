# Proposal: #92

## Why

`scripts/build.sh` offers an `android` target and an `ios` target, and `Cargo.toml` offers a feature for each (#92). Neither makes a mobile app. The crate has no `cdylib` library that an Android app can load and no `#[bevy_main]` entry, the feature `ios` is empty, and CI builds neither target. A user who runs one of them expects an app and gets none.

## What Changes

- `scripts/build.sh` has no branch for Android and no branch for iOS. The branches `wasm`, `host`, `dev` and the default stay as they are.
- `[features]` in `Cargo.toml` holds `default`, `dev`, `webgl2` and `wasm`.
- `Cargo.lock` loses the dependency of `android-activity` on `simd_cesu8`, which only `bevy/android-game-activity` selects. No package and no version changes.
- The Cargo features table of the README lists `dev`, `wasm` and `webgl2`.
- The README and `docs/architecture.md` keep Android and iOS apps as a planned entry.
- The change alters build configuration and documents, and no behavior of the game. It sets `skip_specs: true`.
- The change fits one pull request.

## Impact

- `./scripts/build.sh android` and `./scripts/build.sh ios` stop with the error of `rustc` that the target does not exist.
- `cargo build --features android` and `cargo build --features ios` stop, because the package has no such feature.

## Feasibility

- `git grep -n bevy_main` prints no line in `src/`, and `Cargo.toml` has no `[lib]` section.
- The mobile example of Bevy 0.20.1 sets `crate-type = ["lib", "cdylib"]` in `examples/mobile/Cargo.toml` and has `#[bevy_main]` in `examples/mobile/src/lib.rs`. `examples/README.md` packages Android with cargo-ndk and Gradle, and iOS with an Xcode project.
- `./scripts/build.sh android` exits 101 with `could not find specification for target "android"` and prints no `build complete` line.

## Existing Tool Considered

The change only deletes code, so it needs no tool. It deletes the two branches of `scripts/build.sh` and the two features. The layout of `examples/mobile` in Bevy, with cargo-ndk, covers a mobile app when the project plans one.
