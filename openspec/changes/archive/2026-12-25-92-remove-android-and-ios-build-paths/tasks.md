# Tasks

## 1. Delete the mobile build paths

Kind: deletion. Changes: `scripts/build.sh`, `Cargo.toml`, `Cargo.lock`.

- [x] 1.1 Delete the `android` and `ios` branches of `scripts/build.sh`
  - Verification: `$ ./scripts/build.sh android` exits with a non-zero code and prints no `build complete` line
- [x] 1.2 Delete the features `android` and `ios`, and update the lock file
  - Verification: `$ cargo metadata --locked --format-version 1` exits 0, and the package `dreamscaper` has the features `default`, `dev`, `wasm` and `webgl2`
- [x] 1.3 Find no other use of the two names
  - Verification: `$ git grep -n -E 'android|ios' -- scripts/build.sh Cargo.toml` prints no line

## 2. Match the README to the manifest

Kind: documents. Changes: `README.md`.

- [x] 2.1 Delete the `android` and `ios` rows of the Cargo features table
  - Verification: `$ git grep -n -E 'build\.sh.*(android|ios|mobile)|^\| .(android|ios). ' -- README.md` prints no line
