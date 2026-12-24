# Tasks

## 1. Correct the README

Kind: documents. Changes: `README.md`.

- [x] 1.1 Replace the tagline, the overview and the feature list with "What Runs Today" and "Planned", and move the controls table under "Planned Controls"
  - Verification: `$ grep -n -i -E 'gpu|compute shader' README.md` prints only open entries under "Planned"
- [x] 1.2 Read the Bevy version from `Cargo.toml` in the badge, and state the Rust policy
  - Verification: `$ grep -n -i -E '(bevy|rust) [0-9]+\.[0-9]+' README.md docs/*.md` prints no line
- [x] 1.3 Match the features table and the build section to `Cargo.toml` and CI
  - Verification: `$ cargo metadata --no-deps --format-version 1` shows the same features as the table

## 2. Correct the pages in docs

Kind: documents. Changes: `docs/api.md`, `docs/architecture.md`, `docs/design.md`.

- [x] 2.1 Name only symbols that exist, with their signatures, in `docs/api.md`
  - Verification: `$ git grep -n -E 'AgentComputeBuffer|sync_gpu_agent_transforms' -- docs src` prints no line
- [x] 2.2 Separate the planned systems in `docs/architecture.md`, and mark `docs/design.md` as the target design
  - Verification: `$ grep -n -i -E 'webgpu|wasm-bindgen' README.md docs/*.md` prints no line
- [x] 2.3 Build the site
  - Verification: `$ devops docs site build --renderer vue --strict` exits 0

## 3. Correct the package metadata

Kind: data. Changes: `Cargo.toml`, `src/lib.rs`.

- [x] 3.1 Use the text of the README in the `description` and in the first line of `src/lib.rs`, and delete the keyword `compute-shader`
  - Verification: `$ git grep -n -i 'compute.shader' -- Cargo.toml src/lib.rs` prints no line
