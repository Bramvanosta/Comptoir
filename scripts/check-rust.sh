#!/bin/sh
# The format check, the lint and the tests of the Rust workspace, src-tauri/, with the Rust of
# rust-toolchain.toml (rustup installs it on first use). Stops at the first that fails. Without
# the default features: the desktop shell, behind the feature `desktop`, is built by
# `pnpm check:desktop` (scripts/check-desktop.sh), which needs WebKit. The binary of the journeys'
# shell is linted as the journeys build it, with its feature alone, and `comptoir-mcp` as it ships,
# with no feature: `--all-targets` and the tests turn on the features of the crate's
# dev-dependency on itself, which would hide code the binary reaches behind one of them. The tests
# run through scripts/rust-tests.sh: under cargo-nextest when it is installed, as in CI.
cd src-tauri || exit 1
cargo fmt --check &&
  cargo clippy --workspace --all-targets --locked --no-default-features -- -D warnings &&
  cargo clippy --locked --no-default-features --features journeys --bin comptoir-journeys -- -D warnings &&
  cargo clippy --locked --no-default-features --bin comptoir-mcp -- -D warnings &&
  sh ../scripts/rust-tests.sh --no-default-features
