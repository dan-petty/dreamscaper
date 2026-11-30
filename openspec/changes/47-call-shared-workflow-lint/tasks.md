# Tasks

## 1. Call the shared workflow lint

Kind: workflow.

- [ ] 1.1 Add the job `workflows` that calls `lint.yml` at the commit of `v0.4.0`
  - Verification: `$ actionlint -ignore 'label "ubuntu-26.04" is unknown'` exits 0, `$ zizmor --offline .github/` reports no finding, and `Workflows / Lint` passes on the pull request
- [ ] 1.2 Add `workflows` to the `needs` of the job `ci-gate`
  - Verification: `$ actionlint -ignore 'label "ubuntu-26.04" is unknown'` exits 0, and `CI gate` passes on the pull request
