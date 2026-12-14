# Tasks

## 1. Suppress the commented GPU device example

Kind: documents. Changes: `.devcontainer/devcontainer.json`.

- [x] 1.1 Add `// gitleaks:allow` to the commented GPU device line in `.devcontainer/devcontainer.json`.
  - Verification: `$ gitleaks dir . --config .workflow-source/.gitleaks.toml --redact --no-banner` exits 0
