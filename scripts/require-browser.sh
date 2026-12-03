#!/bin/sh
# Stops in one line when the browser of the journeys and of the component tests is not installed.
# Run from the folder of a package that holds Playwright. Playwright says where its install puts
# the browser without launching it or downloading anything (`--dry-run`); when it gives no place,
# the tests run and say what they lack.
browser=$(pnpm --silent exec playwright install --dry-run chromium-headless-shell 2>/dev/null |
  sed -n 's/^ *Install location: *//p' | head -n 1)
if [ -n "$browser" ] && [ ! -d "$browser" ]; then
  echo 'The browser of the journeys and of the component tests is not installed: run `pnpm e2e:browser`.' >&2
  exit 1
fi
