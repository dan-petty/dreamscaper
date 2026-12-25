# Proposal

## Why

Renovate reports no update of the two dev container Features (#165). `.devcontainer/devcontainer.json` names them as `:1`, so Renovate sees no new version. `github-cli` 1.1.3 and `desktop-lite` 1.2.11 are out, and the lock file holds 1.1.2 and 1.2.10.

## What Changes

- `.devcontainer/devcontainer.json` names the exact versions 1.1.2 and 1.2.10, and the keys of `devcontainer-lock.json` follow.
- The digests in the lock file stay the same, so the dev container does not change.
- The change alters no behavior of the game. It sets `skip_specs: true`.
- The change fits one pull request.

## Impact

- Renovate puts the new versions of the Features into the group `devcontainer features` of the shared preset. A pull request of this group merges itself after the required checks. No check of this repository builds the dev container.
- An update must change both files. Renovate has no code for this lock file, so `devcontainer upgrade` must write it again in the same pull request.

## Feasibility

- A lookup of Renovate 45.51.0 reports nothing for `:1`, and reports 1.1.3 and 1.2.11 for the exact versions.
- The tags 1.1.2 and 1.2.10 of the registry have the digests of the lock file.
- The Dev Containers CLI 0.93.0 finds both entries of the lock file: `devcontainer features resolve-dependencies` reads each Feature by its digest.
- A run of Renovate 45.51.0 on a copy, with the shared preset and a post-upgrade task that runs `devcontainer upgrade`, made one branch that changes both files. A stub took the place of the GitHub API, and local files took the place of the Feature archives.
- Not checked: a start of the dev container.

## Existing Tool Considered

Renovate has a manager for dev containers. The change adds no code.
