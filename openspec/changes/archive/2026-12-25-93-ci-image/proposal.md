# Proposal: #93

## Why

`.github/workflows/ci.yml` installs the Linux libraries of Bevy with apt in two jobs and the Rust toolchain in three jobs (#93). A workflow of this owner installs packages only when it builds and publishes a container image, and takes its tools from an image. The devtools image is no source for these jobs, because it holds no Rust toolchain. This change carries out option A of the issue: a CI image of this repository.

## What Changes

- `ci/Dockerfile` defines the image: the Docker Official Image `rust` with the Linux libraries of Bevy, `git`, `zstd`, and one `stable` toolchain with `clippy`, `rustfmt` and the target `wasm32-unknown-unknown`.
- `.github/workflows/ci-image.yml` builds the image, tests it with no network, and pushes it to `ghcr.io/dan-petty/dreamscaper-ci`. It runs on a push that changes the Dockerfile or the workflow, each Sunday, and by hand.
- The jobs `check`, `build-wasm` and `build-linux` of `ci.yml` run in that image, by tag and digest. They install nothing.
- `build-linux` is the Linux leg of the desktop matrix as a job of its own, and the CI gate needs it.
- The Windows and macOS legs use the Rust of the runner image.
- The README names the two new files and gives the steps to change the image.
- The change alters workflows and documents, and no behavior of the game. It sets `skip_specs: true`.
- The change fits one pull request.

## Impact

- A new stable Rust reaches the Linux jobs in a pull request of Renovate, not in the next run of each pull request. A lint of a new Clippy fails that pull request, and no other one.
- The Windows and macOS legs can build with a Rust that is some days older than the newest stable.

## Feasibility

- The log of `ci-image.yml` shows that `rustup toolchain install stable` installs Rust 1.101.0 on the base image, whose own toolchain is 1.100.1. The step `Test` then lists one toolchain, `stable-x86_64-unknown-linux-gnu (active, default)`.
- rustup updates an installed toolchain when a component or a target of `rust-toolchain.toml` is missing (`ensure_installed` in `src/config.rs`). `RUSTUP_TOOLCHAIN` has precedence over that file, so the hosted legs set it.
- `actions/cache` compresses with gzip when `zstd` is not on `PATH` (`getCompressionMethod` in `packages/cache/src/internal/cacheUtils.ts` of actions/toolkit). The `rust` image does not hold `zstd`.
- `.cargo/config.toml` names `clang` and `lld` for aarch64 only, so the image, which is for x86_64, does not hold them.
- GHCR serves the package without a login. The jobs still log in with the job token, so they do not depend on the visibility of the package.

## Existing Tool Considered

The Docker Official Image `rust` gives rustup and the C toolchain, `container:` of GitHub Actions runs a job in the image, and the managers `dockerfile` and `github-actions` of Renovate update the two pins. The change adds no script. It deletes two apt steps and three uses of `dtolnay/rust-toolchain`.
