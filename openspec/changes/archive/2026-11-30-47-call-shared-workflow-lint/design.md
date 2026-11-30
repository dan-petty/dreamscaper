# Design

## Decisions

- **The pin is the commit of `v0.4.0`, the newest release that holds `lint.yml`.** `pr-title.yml` stays at the commit of `v0.3.2`, because each pin has one owner: the update of the template moves the pin of `pr-title.yml`, and Renovate moves the pin of `ci.yml`.
- **The call is a job of `ci.yml`.** `CI gate` can need only a job of its own workflow.
- **The job has no condition and needs no other job.** It runs on each event of the workflow, so its check always has the name `Workflows / Lint`, and the gate names no allowed skip.
- **The job states its grant.** The workflow already declares `permissions: contents: read`, but the grant of the call does not depend on that block.
- **The call sets no input `runs-on`.** Each job of this repository runs on a GitHub-hosted runner, and the empty default selects `ubuntu-26.04`.

## Rejected alternatives

- **Steps for the three linters in the job `check`.** The repository then holds its own install steps and tool versions, which `lint.yml` already holds (rule 3 of `AGENTS.md`).
- **A caller in a new workflow file.** `CI gate` cannot need a job of another workflow.
- **`zizmorcore/zizmor-action`.** It runs only `zizmor`.
