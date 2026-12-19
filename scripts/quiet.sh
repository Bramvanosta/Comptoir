#!/bin/sh
# Runs one command of `pnpm check` for a reader that is an agent, from the root of the repository.
# The command writes its whole output to a file under node_modules/.comptoir, named after the pnpm
# script (`check:test` gives `check-test.txt`). When the command passes, the file is removed and
# nothing is printed. When it fails, the file stays, its output is printed on the error output
# without colour codes and without the lines pnpm, Biome, Vitest, Vite, cargo and cargo-nextest add
# around what fails (banners, summaries, timings, progress, source excerpts of Vitest and of the
# Rust compiler, calls inside node_modules), each path starting at the root of the repository, and
# the script exits with the command's code.
folder=node_modules/.comptoir
log="$folder/$(printf '%s' "${npm_lifecycle_event:-quiet}" | tr -c 'a-zA-Z0-9\n' '-').txt"
mkdir -p "$folder"
# No colour: the lines are read below, and a tool that colours them (as on a CI runner) would
# slip through every pattern.
NO_COLOR=1 FORCE_COLOR=0 "$@" > "$log" 2>&1
status=$?
if [ "$status" -eq 0 ]; then
  rm -f "$log"
  exit 0
fi
# A tool that colours its output whatever the variables above say (the compiler of the web
# application does) is read without its colour codes; the file keeps them.
escape=$(printf '\033')
# Lines the tools add around what fails. Two kinds are dropped only where the tool prints them, so
# that a failure message holding a similar line keeps it: the list of tests Vitest prints before
# its first failure, and the source excerpt it prints after the place of a failure.
# The Rust compiler, rustfmt and the tests print their paths from the Rust workspace, src-tauri/,
# or whole: both are written from the root.
kept=$(sed "s/${escape}\[[0-9;]*m//g" "$log" | awk -v root="$PWD/" '
  { while ((at = index($0, root)) > 0) $0 = substr($0, 1, at - 1) substr($0, at + length(root)) }
  /^ *(Compiling|Checking|Finished|Running|Doc-tests|Updating|Locking|Downloading|Downloaded|Blocking|Adding) / { next }
  /^error: could not compile `/ { next }
  /^warning: build failed, waiting for other jobs to finish/ { next }
  /^warning: `[^`]+` \([^)]+\) generated [0-9]+ warnings?/ { next }
  /^ *= note: `-D [^`]+` implied by `-D warnings`$/ { next }
  /^ *= help: to override `-D warnings` add / { next }
  /^ *= help: for further information visit https:\/\/rust-lang\.github\.io\/rust-clippy\// { next }
  /^ *running [0-9]+ tests?$/ { next }
  /^ *test .* \.\.\. (ok|FAILED|ignored)/ { next }
  /^ *test result: / { listing = 0; next }
  /^ *failures:$/ { listing = 1; next }
  /^---- / { listing = 0 }
  listing && /^    +[^ ]/ { next }
  /^ *note: run with `RUST_BACKTRACE=1`/ { next }
  /^error: test failed, to rerun pass / { next }
  /^ *(Nextest run ID |Starting [0-9]+ tests? across |Summary \[|Cancelling due to )/ { next }
  /^ *(stdout|stderr) (─)+$/ { next }
  /^(─)+$/ { next }
  /^error: test run failed$/ { next }
  /panicked at [^\/]/ && !/panicked at src-tauri\// { sub(/panicked at /, "panicked at src-tauri/") }
  /^ *--> / { rust = 1; if ($0 !~ /--> src-tauri\//) sub(/--> /, "--> src-tauri/"); print; next }
  /^(help|note):/ { rust = 1; print; next }
  /^(error|warning)/ { rust = 0 }
  rust && /^ *([0-9]+ *)?\|/ { next }
  rust && /^ *[0-9]+ [-+~] / { next }
  rust && /^ *\.\.\.$/ { next }
  /^ FAIL / { failures = 1 }
  /^ ❯ .*node_modules\/.*:[0-9]+:[0-9]+$/ { next }
  /^ ❯ .*:[0-9]+:[0-9]+$/ { print; excerpt = 1; next }
  excerpt && /^ +[0-9]*\|/ { next }
  { excerpt = 0 }
  !failures && /^ +(×|✓|↓|❯) / { next }
  /^ *$/ { next }
  /\[?ELIFECYCLE\]? / { next }
  /^Checked [0-9]+ files? in / { next }
  /^Found [0-9]+ (errors?|warnings?|infos?)\.$/ { next }
  /^(lint|format) ━/ { next }
  /^  × Some (errors|warnings) were emitted/ { next }
  /^ RUN  v/ { next }
  /^ ❯ .* \([0-9]+ tests?[^)]*\)/ { next }
  /^⎯/ { next }
  /^ +(Test Files|Tests|Errors|Start at|Duration)  / { next }
  /^ +at .*node_modules\/.*:[0-9]+:[0-9]+\)?( \{)?$/ { next }
  { print }
')
if [ -n "$kept" ]; then
  printf '%s\n' "$kept" >&2
else
  sed "s/${escape}\[[0-9;]*m//g" "$log" >&2
fi
exit "$status"
