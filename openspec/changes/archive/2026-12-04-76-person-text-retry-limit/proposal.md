# Proposal: #76

## Why

Pull request #75 merged before its review fixes landed (#76). Three texts on main are wrong:

- `AGENTS.md` lists 3 steps that a person keeps. The canon has 7. The body of #75 claims a gate for a login at a provider, and the text has none.
- `AGENTS.md` says "a second agent" without "in a separate session".
- `openspec/config.yaml` says "after 2 failed retries" at lines 7 and 68. The limit of Agent Steps in the SECURITY.md of dan-petty/devops-cli is 1 retry, then stop.

dan-petty/github-workflows#160 (merged) holds the corrected template text, and dan-petty/devops-cli#8322 (merged) holds the corrected `AGENTS.md.j2` sentence.

## What Changes

- Replace the person sentence of `AGENTS.md` with the sentence of `src/devops_cli/templates/AGENTS.md.j2` of dan-petty/devops-cli. A person keeps 7 steps: the merge of a pull request outside homelab, seeing a secret value, work on hardware, a release, the rotation of an exposed credential or of one that needs a provider login, a risk accepted past the 14-day limit, and any edit of `config.yaml`. The second agent works in a separate session. The retry limit is 1.
- Replace `openspec/config.yaml` with `templates/repository/openspec/config.yaml` of dan-petty/github-workflows after #160.
- Leave `.copier-answers.yml` as it is. `_commit` names the last template release, v0.8.13 is older than #160, and no release holds #160 yet. The next Copier update brings the same text and finds no conflict.
- Leave the archived change of #73: an archive is history.
- The change alters no behavior that a consumer observes. It sets `skip_specs: true`.

## Capabilities

None. The change has no spec delta.

## Impact

- A later plan of this repository gives a person 7 named steps and an agent each other step, with 1 retry.

## Feasibility

`git grep -n -E "2 failed retries|a second agent checks" AGENTS.md openspec/config.yaml` lists the old texts on main. `diff` of `openspec/config.yaml` against the template shows no other difference.

## Existing Tool Considered

Copier (MIT) renders the template files. The change builds no code and deletes no internal code.
