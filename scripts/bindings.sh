#!/bin/sh
# Writes the TypeScript bindings of the commands, apps/web/src/api/bindings.ts, from the commands
# of the core (src-tauri/tests/codegen.rs), with the feature `desktop`. `pnpm check:desktop` fails
# when the committed file is not what they generate.
cd src-tauri || exit 1
cargo test --locked --test codegen -- --ignored --exact writes_the_bindings
