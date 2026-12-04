# Design

## Decisions

- Copy the template text now. The next Copier update then finds the same text and no conflict arises.
- Keep the placeholder line `Product: <one line: ...>` of `openspec/config.yaml`, because the file is template-owned.
- Write "Agent Steps in SECURITY.md of dan-petty/devops-cli" in `AGENTS.md`. This repository has no SECURITY.md, so a relative link would not resolve.
- Keep `.copier-answers.yml`. No tag of the template holds #160, so a new `_commit` value would name text that this change does not match.

## Rejected alternatives

- Wait for a template release: the old counts stay in force until Renovate opens its pull request.
- Add a SECURITY.md to this repository: the rule text lives in dan-petty/devops-cli, and a copy would drift.
