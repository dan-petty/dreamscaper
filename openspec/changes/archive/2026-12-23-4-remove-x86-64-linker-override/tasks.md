# Tasks

## 1. Remove the overrides

Kind: configuration. Changes: `.cargo/config.toml`, `.devcontainer/devcontainer.json`.

- [x] 1.1 Delete the x86_64 linker block of `.cargo/config.toml`
  - Verification: `$ cargo build` exits 0 on x86_64 Linux with the packages of the README and no clang, lld or mold
- [x] 1.2 Delete the `[env]` block of `.cargo/config.toml`
  - Verification: `$ RUST_LOG=bevy_asset=debug cargo run -- --headless --ticks 60` logs `Asset Server using <repo>/assets as its base path.`
- [x] 1.3 Remove `mold` from the package list of the dev container
  - Verification: `$ git grep -n mold -- .devcontainer` prints no line

## 2. Remove clang and lld from CI

Kind: workflow. Changes: `.github/workflows/ci.yml`.

- [x] 2.1 Remove `lld clang` from the two apt lines
  - Verification: `$ actionlint` exits 0, and the Linux jobs of CI pass

## 3. Match the README to the linkers

Kind: documents. Changes: `README.md`.

- [x] 3.1 Add the C toolchain to each Linux list, and add clang and lld for aarch64 hosts only
  - Verification: `$ grep -n 'aarch64 hosts only' README.md` prints one line for each distribution
