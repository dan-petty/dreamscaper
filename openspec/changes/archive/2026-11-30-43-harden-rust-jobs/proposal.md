# Proposal: #43

## Why

`.github/workflows/ci.yml` declares no permissions, no time limit and no concurrency, and each checkout keeps the job token. Its pin of `dtolnay/rust-toolchain` is not in the history of `master`, so GitHub can delete the commit and the workflow then fails. No single check reports the result of the Rust jobs, so a ruleset cannot require them with one stable name (#43).

## What Changes

- The workflow declares `permissions: contents: read`, and each checkout sets `persist-credentials: false`.
- `check` and `build-wasm` stop after 60 minutes, and each leg of `build-desktop` stops after 120 minutes.
- A new run of a pull request cancels the older run of that pull request. The concurrency group of a run of a push to `main` is its own, so no newer run cancels it, and the group never makes it wait.
- Each use of `dtolnay/rust-toolchain` pins the commit `df2a88e9fe4098bad09cb42c3dec7187f15861fc` of `master`, with `# master` in the comment and the input `toolchain: stable`.
- The new job `CI gate` runs after `check`, `build-desktop` and `build-wasm`, also when one of them fails, and succeeds only when each one succeeds.
- The answer `required_checks` of `.copier-answers.yml` is `CI gate`, so `github/repository.yaml` lists it as a required check.
- The change alters no behavior that a consumer of the game observes: it changes a CI workflow and a settings file. It sets `skip_specs: true`.
- The change fits one pull request.

## Impact

- `CI gate` is a new check. Each other check keeps its name.
- The settings file declares `CI gate`, and the change writes no setting on GitHub. A person applies the ruleset only after each open pull request reports `CI gate`, because a pull request with no such check cannot merge.

## Feasibility

- `zizmor --offline .github/` (1.33.1) reports 7 medium findings on `main`: 3 `artipacked` and 4 `excessive-permissions`. It reports none with this change, and `actionlint` exits 0.
- `GET /repos/dtolnay/rust-toolchain/compare/master...39008827e6b4319a349e9a42dfc90579dd25f1ca` returns `ahead_by: 1`: the old pin is the head of the branch `stable`. The README of the action says that a commit outside the history of `master` is garbage-collected.
- The old pin and `df2a88e9fe4098bad09cb42c3dec7187f15861fc` differ only in the input `toolchain` of `action.yml`: `stable` sets the default `stable`, and `master` requires a value. So `toolchain: stable` selects the same toolchain.
- Renovate reads a one-word comment after a commit pin as the ref, and looks up the digest of that ref (`parse.ts` and `extract.ts` of its `github-actions` manager). So the comment `# master` keeps later updates on `master`.
- Renovate also reads the input `toolchain: stable` as the dependency `rust` (`known-actions/rust-version.ts`). A lookup dry run of Renovate 44.239.1 on this change, with `rangeStrategy: bump` as in the preset that `.github/renovate.json` extends, proposes no update of it.
- The commit `b5b5b37504aa4183270bd3d855c52a67f212be35` is the tag `v1.3.0` of `re-actors/alls-green`. Its `job_outcome.py` accepts only `success` for a job that no allow-list names.
- In the 59 runs of `ci.yml` up to 2026-11-30, the longest successful jobs took 5.6 minutes (`check`), 13.4 minutes (`build-wasm`) and 83.9 minutes (macOS leg of `build-desktop`, run 45740494651). 17 of 43 successful macOS legs took more than 39 minutes.
- On 2026-11-30 the ruleset `main` on GitHub requires only `PR title / Semantic PR title`.
- The template v0.2.0 writes each name of `required_checks` into `github/repository.yaml`: `copier update` of Copier 9.19.1 changes only the two files of the answer.

## Existing Tool Considered

`re-actors/alls-green` (BSD-3-Clause, maintained) decides the result of the gate. The `concurrency` and `timeout-minutes` keys of GitHub Actions cancel and stop the runs. Copier (MIT, maintained) writes the settings file, and Renovate (AGPL-3.0, maintained) updates the pins. The change builds no code and deletes no internal code.
