# Tasks

## 1. Give the project steps to agents

Kind: documents.

- [x] 1.1 Replace the merge sentence of `AGENTS.md` with the sentence of the template
  - Verification: `$ git grep -n "Only a person merges pull requests, sees a secret value or works on hardware" AGENTS.md` prints one line
- [x] 1.2 Replace `openspec/config.yaml` with the template file
  - Verification: `$ git grep -n -i -E "manual check|a person writes|only a person can run" openspec/config.yaml` prints nothing
