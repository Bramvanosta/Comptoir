#!/bin/sh
# Runs the journeys, every `e2e/*.e2e.test.ts` of the web application, with Playwright and
# Chromium, against `comptoir-journeys`, the journeys' shell on the Rust core, on a SQLite of
# their own in a temporary folder. No PostgreSQL: the setup of the journeys
# (apps/web/e2e/testing/global-setup.ts) builds the binary and the web application for the
# journeys, then starts the shell.
# From the folder of the web application, whose scripts and binaries these are.
cd apps/web || exit 1
# Before the builds and the journeys.
sh ../../scripts/require-browser.sh || exit 1
pnpm --silent run build || exit 1
# The build of the product holds nothing of the journeys runtime, which only `--mode journeys` adds.
if grep -rl -e "/invoke/" -e "journeys-runtime" dist; then
  echo "apps/web/dist holds the journeys runtime: only the build for the journeys may (src/main.tsx)." >&2
  exit 1
fi
pnpm --silent run e2e
