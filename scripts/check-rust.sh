#!/bin/sh
# The format check, the lint and the tests of the Rust workspace, src-tauri/, with the Rust of
# rust-toolchain.toml (rustup installs it on first use). Stops at the first that fails. Without
# the default features: the desktop shell, behind the feature `desktop`, is built by
# `pnpm check:desktop` (scripts/check-desktop.sh), which needs WebKit. The binary of the journeys'
# shell is linted as the journeys build it, with its feature alone.
cd src-tauri || exit 1
cargo fmt --check &&
  cargo clippy --workspace --all-targets --locked --no-default-features -- -D warnings &&
  cargo clippy --locked --no-default-features --features journeys --bin comptoir-journeys -- -D warnings &&
  cargo test --workspace --locked --no-default-features
