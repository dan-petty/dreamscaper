# Proposal: #73

## Why

The owner decided on 2026-12-03 that an agent does each project management step that a command can do (#73). `AGENTS.md` says "Only a person merges pull requests." and `openspec/config.yaml` gives a person the first line of context and each check that "only a person can run". Both texts come from templates and give such steps to a person.

## What Changes

- Replace the sentence "Only a person merges pull requests." in `AGENTS.md` with the sentence of the template `AGENTS.md.j2` of dan-petty/devops-cli. A person keeps the merge, a secret value that an agent would see, and work on hardware. An agent does each other step that a command can do, with a second agent that checks the result and at most 1 retry.
- Replace `openspec/config.yaml` with the file of `templates/repository/openspec/config.yaml` of dan-petty/github-workflows at its default branch. An agent writes the first line of context from `README.md`, in at most 300 characters, and runs each check that a command can do. A person keeps only a check that needs hardware, a secret value that an agent would see, a login of a person at a provider, or a merge.
- Both files are template-owned. A Copier update brings the same text later and finds no conflict.
- The change alters no behavior that a consumer observes: it changes two documents. It sets `skip_specs: true`.
- The change fits one pull request.

## Capabilities

None. The change has no spec delta.

## Impact

- A later plan of this repository gives an agent each check that a command can do, with a verification command.

## Feasibility

`git grep -n -i -E "only a person|person must|by hand|manual check|pending a person"` on `main` lists the two sentences above, and `git diff --no-index` of the two files against the templates shows no other difference.

## Existing Tool Considered

Copier (MIT) renders the template files and a later `copier update` brings them. The change builds no code and deletes no internal code.
