# Tasks

- [x] Name `pre-commit run --all-files` in the three scenarios
  - Verification: `$ grep -c 'WHEN.*pre-commit run --all-files' openspec/specs/commit-hooks/spec.md` prints 3
  - Verification: `$ grep -c 'devops ci' openspec/specs/commit-hooks/spec.md` prints 0
  - Verification: `$ pre-commit run --all-files` exits 0 on the branch
