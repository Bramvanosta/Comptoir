#!/bin/sh
# `pnpm check`: the checks of the web, one after another and stopping at the first that fails, and
# beside them, at the same time, those of the Rust workspace (scripts/check-rust.sh), which share
# nothing with them. Each part writes to a file of its own, printed once both have ended, so that
# two failures never mix their lines. Prints nothing when everything passes; exits with 1 when a
# part failed.
web=$(mktemp)
rust=$(mktemp)
trap 'rm -f "$web" "$rust"' EXIT
(
  pnpm --silent check:format &&
    pnpm --silent check:lint &&
    pnpm --silent check:types &&
    pnpm --silent check:test &&
    pnpm --silent check:architecture &&
    pnpm --silent check:tokens &&
    pnpm --silent check:icons &&
    pnpm --silent check:stylesheets &&
    pnpm --silent check:scripts &&
    pnpm --silent check:release &&
    pnpm --silent check:bundle
) > "$web" 2>&1 &
web_part=$!
pnpm --silent check:rust > "$rust" 2>&1 &
rust_part=$!
status=0
wait "$web_part" || status=1
wait "$rust_part" || status=1
cat "$web" "$rust" >&2
exit "$status"
