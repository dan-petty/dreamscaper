# Design

## Decisions

- **The desktop matrix has a limit of 120 minutes, and the other jobs 60.** A macOS leg that passed took 83.9 minutes: 21.6 minutes to build and 61.2 minutes to test (run 45740494651). 120 minutes is 1.4 times that value, and a third of the default limit of 360 minutes. The gate has a limit of 5 minutes.
- **The concurrency group of a push to `main` holds the run ID.** GitHub keeps only one pending run in a group, and cancels an older pending run also when `cancel-in-progress` is false. A group of its own for each push run cancels and delays no run of `main`. The group of a pull request run holds the pull request number.
- **The comment of the toolchain pin is `# master`.** Renovate updates the digest of the ref that the comment names. With `# stable`, an update moves the pin out of the history of `master` again.
- **The gate names no allowed skip.** Each job that it needs runs on each event of the workflow. `build-desktop` and `build-wasm` are skipped only when `check` does not succeed, and then the gate must fail.
- **The gate has `permissions: {}`.** It reads only the `needs` context.

## Rejected alternatives

- **A limit of 60 minutes on the desktop matrix.** It stops the macOS leg of run 45740494651, which passed. `Swatinem/rust-cache` saves its cache only after a job that succeeds (`post-if` of its `action.yml`), so the next run does not start with a better cache.
- **Require the check of each job.** A skipped matrix job reports one check with the name `Desktop Matrix (${{ matrix.os }})` (run 45730559070), and a change of the matrix changes the names.
- **A shell step that reads the results of the `needs` context.** It also needs only one list of jobs, but it is code of this repository for a decision that `re-actors/alls-green` already makes (rule 3 of `AGENTS.md`).
