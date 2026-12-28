# Proposal: #184

## Why

The template update to dan-petty/github-workflows v0.28 left two things over (#184, part of dan-petty/github-workflows#345). `.github/workflows/pages.yml` stays at v0.27.1: the template owns this file since dan-petty/github-workflows#344, so Renovate does not move its pin, but `.copier-answers.yml` has no answer `pages_workflow`. A comment of `.github/workflows/ci.yml` names the answer `required_checks`, which the update deleted.

## What Changes

- `.copier-answers.yml` holds the answer `pages_workflow: true`, and `pages.yml` is the render of the template at v0.28.2 with no local change.
- The comment names the ruleset `main` and the OpenTofu root `tf/github/dan-petty` of dan-petty/homelab, which holds it.
- The change alters a workflow pin and a comment, and no behavior of this repository that a spec states. It sets `skip_specs: true`.
- The change fits one pull request.

## Capabilities

None. The change has no spec delta.

## Impact

- The next template update moves the pin of `pages.yml`.
- The build image of the site moves from devtools 1.17.1 to 1.19.9 with the pin.
- `pages.yml` has the inputs `project-review-url`, `runs-on` and `container`. This repository sets none of their variables, so the site builds on the same runner as before.
- A merge changes `pages.yml`, so it starts one deployment of the site.

## Existing Tool Considered

The Copier template of dan-petty/github-workflows renders the file. The change adds no code.
