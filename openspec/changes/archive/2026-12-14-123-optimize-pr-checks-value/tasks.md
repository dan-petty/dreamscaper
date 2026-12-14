# Tasks

## 1. Workflow optimization

Kind: workflows.

- [x] 1.1 Update `.github/workflows/ci.yml` with `changes.yml` path filtering, merged Linux `dev`-profile lint/test in `check`, parallel `wasm32` `cargo check` on PRs, non-PR `build-desktop` cross-OS and `--release` verification with weekly `schedule` and `workflow_dispatch`, and `allowed-skips` in `ci-gate`
  - Verification: `$ yq '.jobs["ci-gate"].steps[0].with["allowed-skips"]' .github/workflows/ci.yml`
- [x] 1.2 Validate `.github/workflows/ci.yml` with `actionlint`, `zizmor`, and `pre-commit`
  - Verification: `$ actionlint .github/workflows/ci.yml && zizmor --offline .github/workflows/ci.yml`
