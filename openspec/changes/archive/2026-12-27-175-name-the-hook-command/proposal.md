# Proposal: #175

## Why

Three scenarios of the spec `commit-hooks` tell the reader to run `uv run devops ci --check --only pre-commit`. devops-cli has no command `devops ci` (dan-petty/devops-cli#8578 deleted it), so nobody can check the scenarios. The check `claims` of the weekly `docs-audit` reports the three lines.

## What Changes

- The three scenarios name `pre-commit run --all-files`, the command that the last requirement names already.
- They run it on a topic branch, because the hook `no-commit-to-branch` fails on `main`.

## Capabilities

### Modified Capabilities

- `commit-hooks`: the scenarios name a command that exists.

## Impact

- Text only. No hook and no workflow changes.

## Existing Tool Considered

`pre-commit` runs the hooks, and `devops openspec` validates and archives the delta. No code is new.
