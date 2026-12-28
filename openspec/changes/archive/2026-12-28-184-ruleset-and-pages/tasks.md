# Tasks

## 1. Give the file to the template

Kind: workflow. Changes: `.copier-answers.yml`, `.github/workflows/pages.yml`.

- [x] 1.1 Set `pages_workflow: true` and render the template at v0.28.2 with Copier 9.19.2
  - Verification: `$ copier update --skip-answered --defaults --vcs-ref v0.28.2 --data pages_workflow=true .` in a clean copy changes no file

## 2. Correct the comment

Kind: workflow. Changes: `.github/workflows/ci.yml`.

- [x] 2.1 Name the ruleset `main` and its OpenTofu root
  - Verification: `$ git grep -nE 'github/repository\.yaml|required_checks' -- ':!openspec/changes'` prints nothing
