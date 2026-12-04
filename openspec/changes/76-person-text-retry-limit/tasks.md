# Tasks

## 1. Apply the 7-step person list and 1 retry

Kind: documents.

- [x] 1.1 Replace the person sentence of `AGENTS.md` with the template sentence
  - Verification: `$ git grep -n -c -E "a risk accepted past the 14-day limit.*in a separate session.*retry at most 1 time" AGENTS.md` prints `AGENTS.md:1`
- [x] 1.2 Replace `openspec/config.yaml` with the template file
  - Verification: `$ git grep -n -E "2 failed retries" -- AGENTS.md openspec/config.yaml` prints nothing
