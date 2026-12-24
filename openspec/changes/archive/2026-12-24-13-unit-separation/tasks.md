# Tasks

## 1. Unit separation

Kind: behavior.

- [x] 1.1 Add the tests of separation, of the 64 units and of an order to a taken point
  - Verification: `$ cargo test --test integration_tests` reports these tests failing with no separation term
- [x] 1.2 Add the separation term, the speed limit and the rule for a taken point to `dispatch_ai_compute`
  - Verification: `$ cargo test --test integration_tests` passes

## 2. Documents

Kind: documents. Changes: `README.md`, `docs/api.md`.

- [x] 2.1 Describe the separation as existing behavior
  - Verification: `$ git grep -n 'issues/13)' -- README.md docs` prints no line
