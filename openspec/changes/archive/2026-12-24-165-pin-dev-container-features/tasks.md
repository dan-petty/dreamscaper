# Tasks

## 1. The versions of the Features

Kind: config. Changes: `.devcontainer/devcontainer.json`, `.devcontainer/devcontainer-lock.json`.

- [x] 1.1 Each Feature has the exact version of the lock file
  - Verification: `$ npx --yes @devcontainers/cli@0.93.0 outdated --workspace-folder .` prints the same version in the columns Current and Wanted for each Feature

## Workflow follow-up

- After the merge, Renovate opens one pull request with `github-cli` 1.1.3 and `desktop-lite` 1.2.11. It must change both files. When only `devcontainer.json` changes, the CLI finds no lock entry and takes the tag with no digest.
