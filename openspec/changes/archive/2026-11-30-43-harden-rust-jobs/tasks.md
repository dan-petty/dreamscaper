# Tasks

## 1. Harden the CI workflow

Kind: workflow.

- [x] 1.1 Declare the permissions, the time limits and the concurrency group, and set `persist-credentials: false`
  - Verification: `$ zizmor --offline .github/` reports no finding
- [x] 1.2 Pin `dtolnay/rust-toolchain` to a commit of `master` with the input `toolchain: stable`
  - Verification: `$ actionlint` exits 0, and each job of the pull request installs the toolchain
- [x] 1.3 Add the job `CI gate`
  - Verification: `$ actionlint` exits 0, and `CI gate` passes on the pull request

## 2. Declare the gate

Kind: settings.

- [x] 2.1 Set the answer `required_checks` to `CI gate` with `uvx copier@9.19.1 update --vcs-ref=:current: --data required_checks='CI gate' --skip-answered --defaults`
  - Verification: `$ uvx copier@9.19.1 update --vcs-ref=:current: --skip-answered --defaults` changes no file (`git status --short` prints nothing)

## Workflow follow-up

- Pending a person: apply the ruleset of `github/repository.yaml` on GitHub, only after each open pull request reports `CI gate`.
- `fail-fast: false` and the `aarch64-apple-darwin` target of the desktop matrix: #2.
