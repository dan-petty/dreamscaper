# Tasks

## 1. Move the dev container

Kind: configuration. Changes: `.devcontainer/Dockerfile`, `.devcontainer/devcontainer.json`,
`.devcontainer/devcontainer-lock.json`, `README.md`.

- [x] 1.1 Write the `Dockerfile` and use it in `devcontainer.json`.
  - Verification: `$ devcontainer build --workspace-folder .`
- [x] 1.2 Remove the Feature `github-cli` from the lock file.
  - Verification: `$ devcontainer upgrade --workspace-folder . --dry-run`
- [x] 1.3 Name the image in the README.
  - Verification: `$ grep -c "devtools" README.md`
