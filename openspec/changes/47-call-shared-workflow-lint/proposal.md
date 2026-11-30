# Proposal: #47

## Why

No job of `.github/workflows/ci.yml` and no hook of `.pre-commit-config.yaml` runs `actionlint`, `shellcheck` or `zizmor`. A change that breaks a workflow or a shell script can thus pass `CI gate` (#47).

## What Changes

- The new job `workflows` (name `Workflows`) calls the reusable workflow `lint.yml` of `dan-petty/github-workflows` at the commit of the release `v0.4.0`, with the tag in a comment. The job grants `contents: read`.
- `CI gate` also needs `workflows`, so it succeeds only when the lint succeeds.
- The change alters no behavior that a consumer of the game observes: it changes a CI workflow. It sets `skip_specs: true`.
- The change fits one pull request.

## Impact

- `Workflows / Lint` is a new check, and `CI gate` covers it. Each other check keeps its name.
- The change edits no ruleset. On 2026-11-30 the ruleset `main` on GitHub requires only `PR title / Semantic PR title`, so a failure of the lint blocks a merge only after a person requires `CI gate` (#43).

## Feasibility

- `v0.4.0` is the newest release of `dan-petty/github-workflows` on 2026-11-30. Its tag is the commit `7af43311163a85115014ed2cefa152470f5b1cce`, and `git ls-tree` of that commit lists `.github/workflows/lint.yml`.
- `lint.yml` has one job with the name `Lint`, the permission `contents: read` and a limit of 10 minutes. Its README says that the calling job must grant `contents: read`.
- The tools of the `mise.lock` of that commit, installed with `mise install --locked`, are `actionlint` 1.7.12, `shellcheck` 0.11.0 and `zizmor` 1.33.1. With them, the three commands of `lint.yml` exit 0 on `main` (`943641f`): `actionlint` over 2 workflows, `shellcheck` over the 3 tracked `*.sh` files and `zizmor --offline .github/`.
- This repository and `dan-petty/github-workflows` are public, the setting `allowed_actions` of this repository is `all`, and `pr-title.yml` already calls a reusable workflow of that repository.
- The preset `renovate/base` of `dan-petty/infra`, which `.github/renovate.json` extends, stops the `github-actions` updates of `dan-petty/github-workflows` only in `pr-title.yml` and `release.yml`. So Renovate updates the pin in `ci.yml`.

## Existing Tool Considered

The reusable workflow `lint.yml` of `dan-petty/github-workflows`, the maintained workflow library of the same owner, covers the need. It runs `actionlint` (MIT), `shellcheck` (GPL-3.0) and `zizmor` (MIT), each maintained. The change builds no code and deletes no internal code.
