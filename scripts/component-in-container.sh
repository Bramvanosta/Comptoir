#!/bin/sh
# What scripts/check-component.sh runs in its container, from the root of the sources it sent,
# with the cache volume of the lockfile at /cache. Never run on a developer's machine.
#   fill           with the network: installs pnpm at the version of package.json and every
#                  dependency of the lockfile into the volume, then marks the volume as filled.
#                  One fill at a time: a second one waits for the lock of the volume, which the
#                  system releases when the first ends, however it ends, and finds it filled.
#   test <mode>    without network: links the dependencies of the volume into the sources, builds
#                  the gallery and runs the component tests of the components, comparing each
#                  view with its reference (`compare`) or rewriting the references that differ
#                  (`update`). A run that compares then builds the stage of the screens and runs
#                  their component tests, also when a test of the components failed, so that one
#                  run says everything that fails: a screen has no reference, so an update has
#                  nothing to ask of them. Marks the volume as used: an old volume is removed by
#                  the time of that mark. COMPTOIR_COMPONENT_PART and COMPTOIR_COMPONENT_SHARD
#                  (scripts/check-component.sh) narrow a run that compares to one kind of tests,
#                  or to one shard of the screens.
NOT_FILLED=90
FILLED=/cache/filled
USED=/cache/used
LOCK=/cache/fill.lock

export PATH="/cache/pnpm/bin:$PATH"
# The packages are installed once, in the volume, beside the store: the `node_modules` of a run
# hold links to them and nothing else, so several runs share one volume, each with its sources.
export PNPM_CONFIG_STORE_DIR=/cache/store
# What pnpm reads of the registry to check the lockfile against its supply-chain policy, kept
# for the runs without network.
export PNPM_CONFIG_CACHE_DIR=/cache/registry
export PNPM_CONFIG_ENABLE_GLOBAL_VIRTUAL_STORE=true

# How long each phase of a run took, and the slowest tests of each run of Playwright
# (@comptoir/browser-testing/durations-reporter), which scripts/check-component.sh copies out and
# CI prints: outside the sources, which the install changes, and an absolute path, the tests
# running from the folder of their package.
export COMPTOIR_COMPONENT_TIMINGS=/tmp/component-timings.txt
TIMINGS=$COMPTOIR_COMPONENT_TIMINGS

# Runs a command ($2 and after) and adds how long it took to the timings, named by $1.
timed() {
  what=$1
  shift
  started=$(date +%s)
  "$@"
  code=$?
  echo "$what: $(($(date +%s) - started)) s" >> "$TIMINGS"
  return "$code"
}

# Runs a command of the fill without its output; when it fails, says what failed ($1) and gives
# the end of what the command printed, its own error, then stops.
LINES_OF_A_FAILED_INSTALL=20
try() {
  what=$1
  shift
  if ! "$@" > /tmp/fill.txt 2>&1; then
    echo "$what failed:" >&2
    tail -n "$LINES_OF_A_FAILED_INSTALL" /tmp/fill.txt >&2
    exit 1
  fi
}

case $1 in
  fill)
    exec 9> "$LOCK"
    flock 9 || exit 1
    [ ! -f "$FILLED" ] || exit 0
    version=$(sed -n 's/.*"packageManager": "pnpm@\([0-9.]*\)".*/\1/p' package.json)
    try "The install of pnpm $version into the cache volume" \
      npm install --global --prefix /cache/pnpm --loglevel error --no-audit --no-fund \
      --no-update-notifier "pnpm@$version"
    try "The install of the dependencies into the cache volume" pnpm install --frozen-lockfile
    touch "$FILLED"
    ;;
  test)
    [ -f "$FILLED" ] || exit "$NOT_FILLED"
    touch "$USED"
    echo "Processors of the container: $(nproc)" >> "$TIMINGS"
    timed "Link of the dependencies" pnpm install --frozen-lockfile --offline || exit 1
    status=0
    part=${COMPTOIR_COMPONENT_PART:-}
    if [ "$part" != screens ]; then
      (
        cd packages/ui || exit 1
        timed "Build of the gallery" pnpm --silent run build:gallery || exit 1
        timed "Tests of the components" env COMPTOIR_COMPONENT_REFERENCES="$2" pnpm --silent run component
      ) || status=1
    fi
    if [ "$2" = compare ] && [ "$part" != components ]; then
      (
        cd apps/web || exit 1
        timed "Build of the stage" pnpm --silent run build:stage || exit 1
        # A shard is asked for only when there is one: the command line of a whole run stays bare.
        if [ -n "${COMPTOIR_COMPONENT_SHARD:-}" ]; then
          timed "Tests of the screens" pnpm --silent run component --shard="$COMPTOIR_COMPONENT_SHARD"
        else
          timed "Tests of the screens" pnpm --silent run component
        fi
      ) || status=1
    fi
    exit "$status"
    ;;
esac
