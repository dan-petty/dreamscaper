# Tasks

## 1. Remove the unused dependencies

Kind: manifest.

- [x] 1.1 Remove `log`, `env_logger`, `wasm-bindgen`, `js-sys`, `web-sys` and `assert_approx_eq` from `Cargo.toml`, set `wasm = ["webgl2"]`, and refresh `Cargo.lock`
  - Verification: `$ cargo metadata --locked --features wasm --format-version 1` exits 0, and `$ cargo build && cargo test && cargo build --target wasm32-unknown-unknown --features wasm` pass in the jobs of CI
- [x] 1.2 Describe the feature `wasm` in the table of Cargo features of `README.md`
  - Verification: `$ git grep -n 'wasm-bindgen' README.md` prints nothing
