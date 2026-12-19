#!/bin/sh
# The tests of the Rust workspace, run from src-tauri/ with the options of cargo it is given
# (`--no-default-features`, `--features journeys`). Under cargo-nextest when it is installed, as
# CI installs it (scripts/install-nextest.sh): each test a process of its own and the test
# binaries in parallel, which `cargo test` runs one after another. nextest runs no doctest, so
# `cargo test --doc` runs them after it. Without nextest, `cargo test`, which runs both: a
# developer's machine needs nothing more. src-tauri/.config/nextest.toml makes nextest print only
# what fails.
if cargo nextest --version > /dev/null 2>&1; then
  cargo nextest run --workspace --locked "$@" &&
    cargo test --doc --workspace --locked "$@"
else
  cargo test --workspace --locked "$@"
fi
