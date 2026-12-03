# Design

## Decisions

- **The matrix sets `fail-fast: false`.** Each leg shows whether it builds and passes tests. A failure of one leg stays visible, and `CI gate` still fails.
- **The macOS leg moves to `aarch64-apple-darwin`.** The runner is arm64, so the target is native and needs no Rosetta. The Intel target is not kept as a second leg: the matrix runs one leg for each operating system.

## Rejected alternatives

- **Keep `x86_64-apple-darwin` and add a second macOS leg.** It adds a leg that runs up to 84 minutes (#43) for a target that no CI step needs.
- **Bump `actions/checkout`.** The three uses already pin v7 on `main`.
