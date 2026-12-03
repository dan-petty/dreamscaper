# Tasks

## 1. Report each desktop leg

Kind: workflow.

- [x] 1.1 Set `fail-fast: false` in the matrix strategy of `build-desktop`
  - Verification: `$ actionlint` exits 0
- [x] 1.2 Set the target of the macOS leg to `aarch64-apple-darwin`
  - Verification: `$ zizmor --offline .github/` reports no finding, and the macOS leg of the pull request builds `aarch64-apple-darwin`
