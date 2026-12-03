# Proposal: #2

## Why

The `build-desktop` matrix of `.github/workflows/ci.yml` sets no `fail-fast`, so GitHub applies the default `true`. One failing leg cancels the other legs, and their results stay unknown. The macOS leg uses the runner `macos-latest`, which is arm64, but it builds the target `x86_64-apple-darwin`. CI builds an Intel binary and runs its tests under Rosetta. It never builds the native target `aarch64-apple-darwin` (#2).

## What Changes

- The matrix `strategy` of `build-desktop` sets `fail-fast: false`. Each leg reports its own result.
- The macOS leg builds and tests `aarch64-apple-darwin`. The cache key and the toolchain target follow `matrix.target`.
- The change adds no step and no job. `CI gate` still succeeds only when each job succeeds, so a failing leg still blocks a merge.
- Two parts of #2 are already on `main`: the three uses of `actions/checkout` pin v7 (Node.js 24), and the Windows build passes (`windows` 0.62.2 is the only version in `Cargo.lock`, and #1 is closed). The change does not touch them.
- The change alters no behavior that a consumer of the game observes: it changes a CI workflow. It sets `skip_specs: true`.
- The change fits one pull request.

## Impact

- The legs run to the end when another leg fails. A failed run costs more runner minutes.
- The macOS leg builds a native binary. Its run time is not measured: the last Intel legs took 84 minutes at most (#43). The pull request reports the time of the new leg. The limit of 120 minutes stays.

## Feasibility

- `actionlint` exits 0 and `zizmor --offline .github/` reports no finding on the changed workflow.
- The runner `macos-latest` is arm64 (`Image: macos-26-arm64` in the job log that #2 cites), so `aarch64-apple-darwin` is its native target.
- `fail-fast` is a key of `jobs.<job_id>.strategy` in the syntax of GitHub Actions. `re-actors/alls-green` accepts only `success` for each job, so the gate works with `fail-fast: false`.

## Existing Tool Considered

The `strategy.fail-fast` key of GitHub Actions covers the need. The change builds no code and deletes no internal code.
