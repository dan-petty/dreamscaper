# Tasks

## 1. Publish the image

Kind: workflow. Changes: `ci/Dockerfile`, `.github/workflows/ci-image.yml`.

- [x] 1.1 Add the Dockerfile and the workflow that builds, tests and pushes the image
  - Verification: `$ devops gh run list -R dan-petty/dreamscaper --workflow ci-image.yml --limit 1 --json conclusion --jq '.[0].conclusion'` prints `success`

## 2. Run the Linux jobs in the image

Kind: workflow. Changes: `.github/workflows/ci.yml`.

- [x] 2.1 Give `check`, `build-wasm` and the new job `build-linux` the image by tag and digest, and delete their install steps
  - Verification: `$ grep -rlE 'apt-get|dtolnay/rust-toolchain' .github/workflows/` prints no file, and `$ yq '.jobs[] | select(.container != null) | .container.image' .github/workflows/ci.yml` prints three lines with a digest
- [x] 2.2 Add `build-linux` to the needs of the CI gate
  - Verification: `$ yq '.jobs["ci-gate"].needs' .github/workflows/ci.yml` names `build-linux`, and `$ actionlint` exits 0
- [x] 2.3 Build the Windows and macOS legs with the Rust of the runner image
  - Verification: a manual run of `ci.yml` passes, and the logs of the two legs hold no line `info: downloading`

## 3. Document the image

Kind: documents. Changes: `README.md`.

- [x] 3.1 Name the new files and give the steps to change the image
  - Verification: `$ grep -n 'ci-image.yml' README.md` prints the line of the layout and the section "CI Image"

## Workflow follow-up

- Pending an agent: 7 to 30 days after the merge, run `devops gh run list -R dan-petty/dreamscaper --workflow ci-image.yml --event schedule --limit 1 --json conclusion --jq '.[0].conclusion'` and post one comment on #93 with the result, which is `success`.
