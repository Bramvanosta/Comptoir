#!/bin/sh
# Runs the component tests on this machine with Playwright and Chromium: those of the components,
# every `src/**/*.component.test.ts` of packages/ui, against the built gallery, then those of the
# screens, every `src/**/*.component.test.ts` of apps/web, against the built stage. Each run
# serves its built page itself on a free port of the loopback and stops serving when it ends. The
# loop of a developer, without the comparison of the screenshots of the components, which
# `pnpm check:component` does in its container; the screens are compared with nothing, here or
# there, and leave their screenshots in apps/web/component-screenshots. Needs the browser of the
# journeys and no database. Builds the gallery and the stage first: the tests see what the build
# wrote. Both kinds run, also when the first fails. What follows the command is given to
# Playwright, for both kinds, to run some tests alone: `pnpm component:native -g select`; a kind
# none of whose tests is asked for then passes. Nothing is added to a run of everything: the
# tests of the components take a command line that ends on `playwright test` for a full run.
# This machine does not draw the pixels of the references: it neither compares nor writes them.
if [ -n "${COMPTOIR_COMPONENT_REFERENCES:-}" ]; then
  echo 'The references are compared and written in the container alone: run `pnpm check:component` or `pnpm component:update`.' >&2
  exit 1
fi
if [ "$#" -gt 0 ]; then
  set -- --pass-with-no-tests "$@"
fi
status=0
# From the folder of each package, whose scripts and binaries these are; the browser is looked
# for before the builds and the tests.
(
  cd packages/ui || exit 1
  sh ../../scripts/require-browser.sh || exit 1
  pnpm --silent run build:gallery || exit 1
  pnpm --silent run component "$@"
) || status=1
(
  cd apps/web || exit 1
  pnpm --silent run build:stage || exit 1
  pnpm --silent run component "$@"
) || status=1
exit "$status"
