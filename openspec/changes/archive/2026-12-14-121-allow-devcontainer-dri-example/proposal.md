# Proposal

## Why

Issue #121: `Private-data guard / Scan` fails on `.devcontainer/devcontainer.json:17` because the commented-out GPU passthrough example matches the shared `device-path` rule.

## What Changes

- `.devcontainer/devcontainer.json`: add `// gitleaks:allow` on the commented GPU device example line so gitleaks ignores that commented documentation hint.
- No spec delta (`skip_specs: true`): the change edits only a commented devcontainer example and alters no runtime behavior. Fits one pull request.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None.

## Impact

`Private-data guard / Scan` passes on pull requests targeting `main`.

## Feasibility

Confirmed on 2026-12-14 on `origin/main` (`866af44`): GitHub Actions run `49212129912` reported 1 finding (`RuleID: device-path`, `.devcontainer/devcontainer.json:17`). `dan-petty/github-workflows` README documents that gitleaks honors inline `gitleaks:allow` comments.

## Existing Tool Considered

gitleaks (MIT), which the guard already runs. Its inline `gitleaks:allow` marker suppresses the single commented-out example line with no new config file and no new code.
