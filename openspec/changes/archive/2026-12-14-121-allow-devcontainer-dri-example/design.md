# Design

## Decision

Use an inline `// gitleaks:allow` comment on the commented-out GPU passthrough example line in `.devcontainer/devcontainer.json`.

## Rejected Alternatives

- Deleting the commented GPU passthrough instructions: removes helpful WSLg/Linux setup guidance for developers.
- Adding a repo-local `.gitleaks.toml` for one commented line: unnecessary maintenance overhead compared to an inline `gitleaks:allow` annotation.
