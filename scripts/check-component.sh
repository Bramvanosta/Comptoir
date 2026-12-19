#!/bin/sh
# Runs the component tests, those of the components (packages/ui) and, when it compares, those of
# the screens (apps/web), in the container whose rendering the references of the gallery are
# compared with: the official Playwright image at the version of `@playwright/test`, always as
# linux/amd64, on a developer's machine (under emulation on another architecture) and in CI alike.
#   check-component.sh compare   compares each view with its reference (`pnpm check:component`)
#   check-component.sh update    rewrites the references that differ (`pnpm component:update`)
# The container never sees the work tree. The sources, what git tracks or does not ignore, are
# sent to it as an archive on its standard input, so no folder of this machine is mounted and
# nothing the container writes lands here; what a run leaves (the images of a difference and
# Playwright's report, the screenshots of the screens, or the new references) is copied out of
# the stopped container by this script, so every file is written by whoever runs it. The container runs as that user too,
# without network while the tests run.
#
# The dependencies are installed inside the container, by pnpm at the version of `package.json`,
# into a cache volume named for this repository, `comptoir-component-cache-<key>`: the store of
# pnpm and the installed packages of the container's platform, which the `node_modules` of a run
# only link to. The key is the hash of the lockfile, the image, the version of pnpm and the user:
# a changed lockfile fills a volume of its own. A volume that is not marked as filled is given to
# the user of the runs, then filled, with the network, by one run at a time: a second run on the
# same key waits for the first and finds the volume filled. No other run has the network. Each
# run that tests marks the volume as used; when this script creates a volume, it removes the
# others of this repository that were last used more than a day ago and that no container uses.
#   COMPTOIR_CHECK_ID  what ends the name of the container, `comptoir-component-<id>` (lower case
#                      letters, digits, `-` and `_`); without it, the time and the process of the
#                      run. A CI job gives the id of its run, so that its last step removes the
#                      container of a check the runner killed.
#   COMPTOIR_COMPONENT_PART  what a run that compares runs: `components`, the tests of the
#                      components alone; `screens`, those of the screens alone, all of them or,
#                      with COMPTOIR_COMPONENT_SHARD (`1/2`, Playwright's `--shard`), one shard;
#                      without it, both, whole. CI splits the check into parallel jobs this way.
# The image is pulled by the first run on a machine, without its progress (`--quiet`).
# The image, by its digest. To change it: take the tag of the version of `@playwright/test` in
# packages/ui/package.json, since the image holds the browsers of that version alone, read its
# digest with `docker buildx imagetools inspect mcr.microsoft.com/playwright:<tag>` (the digest of
# the index, which holds linux/amd64), then run `pnpm component:update`: another image may render
# another pixel.
# mcr.microsoft.com/playwright:v1.65.0-noble
IMAGE=mcr.microsoft.com/playwright@sha256:9beb546099e11f52d62e505537914870e01a67e0e6b00ae41da4775324e73dbe
PLATFORM=linux/amd64
# A volume used less than this ago is kept; one that was never used counts from its creation, so
# that the volume another run has just created and not mounted yet stays.
OLD_IN_SECONDS=86400
# What the script of the container exits with when its volume was never filled to the end.
NOT_FILLED=90
# Where the run works in the container, and what it leaves there (see playwright.config.ts).
WORK=/tmp/comptoir
REFERENCES=packages/ui/references
LEFT=node_modules/.comptoir/component
# Where the component tests of the screens keep their screenshots (apps/web/src/testing/stage.ts):
# compared with nothing, the evidence of a ticket, as the container drew them.
SCREENSHOTS=apps/web/component-screenshots
# How long each phase took, here and in the container (scripts/component-in-container.sh), and the
# slowest tests of each run: written on every run, printed by CI alone, so that a check that
# passes stays silent.
TIMINGS=node_modules/.comptoir/component-timings.txt

mode=${1:-compare}
part=${COMPTOIR_COMPONENT_PART:-}
shard=${COMPTOIR_COMPONENT_SHARD:-}
case $part in
  '' | components | screens) ;;
  *)
    echo "COMPTOIR_COMPONENT_PART is components, screens or nothing, not $part." >&2
    exit 1
    ;;
esac
if [ -n "$shard" ] && [ "$part" != screens ]; then
  echo 'COMPTOIR_COMPONENT_SHARD splits the tests of the screens alone: COMPTOIR_COMPONENT_PART=screens.' >&2
  exit 1
fi

if ! docker info > /dev/null 2>&1; then
  echo 'Docker is not installed or not running: the component tests run in a container. `pnpm component:native` runs them on this machine without comparing the screenshots.' >&2
  exit 1
fi

id=${COMPTOIR_CHECK_ID:-$(date +%s)-$$}
container="comptoir-component-$id"
user="$(id -u):$(id -g)"
key=$({
  cat pnpm-lock.yaml
  grep '"packageManager"' package.json
  echo "$IMAGE $PLATFORM $user"
} | git hash-object --stdin | cut -c 1-12) || exit 1
volume="comptoir-component-cache-$key"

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

remove() {
  docker rm --force --volumes "$container" > /dev/null 2>&1
}
trap remove EXIT
trap 'exit 1' INT TERM HUP

# The sources of the work tree as git knows them: the files it tracks and the untracked ones it
# does not ignore, as they are on this machine. So nothing an install or a build wrote goes in,
# no local settings, which may hold a secret, and no other work tree of the repository; what
# macOS adds to an archive is left out too. A tracked file that was removed is skipped, and so is
# what git lists as a folder, a repository inside this one.
sources() {
  git ls-files -z --cached --others --exclude-standard |
    xargs -0 sh -c 'for file; do
      case $file in */) continue ;; esac
      if [ -e "$file" ] || [ -L "$file" ]; then printf "%s\0" "$file"; fi
    done' sh |
    COPYFILE_DISABLE=1 tar -cf - --no-xattrs --null -T -
}

# Runs one phase of scripts/component-in-container.sh on the sources: $1 is the network of the
# container, the rest is given to the script.
in_container() {
  network=$1
  shift
  remove
  sources | docker run --quiet --interactive --name "$container" --label "comptoir.component.run=$id" \
    --platform "$PLATFORM" --init --network "$network" --user "$user" --shm-size 1g \
    --env HOME=/tmp --env CI --env "COMPTOIR_COMPONENT_PART=$part" \
    --env "COMPTOIR_COMPONENT_SHARD=$shard" --mount "type=volume,source=$volume,target=/cache" "$IMAGE" \
    sh -c 'mkdir -p "$0" && cd "$0" && tar -xf - --warning=no-unknown-keyword && exec sh scripts/component-in-container.sh "$@"' \
    "$WORK" "$@" &
  # Waited for, not run in the foreground: a signal then ends this script at once, which removes
  # the container, where a shell would first let a foreground command end.
  wait $!
}

# Gives the volume to the user of the runs: a new volume belongs to root, and so does one whose
# first run was killed before this. One container that mounts nothing else does it.
own_volume() {
  remove
  docker run --quiet --rm --name "$container" --label "comptoir.component.run=$id" \
    --platform "$PLATFORM" --network none --user 0:0 \
    --mount "type=volume,source=$volume,target=/cache" "$IMAGE" chown "$user" /cache
}

# Removes the other volumes of this repository that were last used more than a day ago: the
# time of their mark, which a run that tests touches, read by one container that mounts them all
# without writing to them; a volume without a mark counts from its creation, its label. Docker
# refuses to remove a volume a container uses: a run in progress keeps its own.
remove_old_volumes() {
  now=$(date +%s)
  others=$(docker volume ls --filter label=comptoir.component.cache \
    --format '{{.Name}} {{.Label "comptoir.component.cache"}}' | grep -v "^$volume ")
  [ -n "$others" ] || return 0
  mounts=$(echo "$others" | while read -r name _; do
    printf ' --mount type=volume,source=%s,target=/caches/%s,readonly' "$name" "$name"
  done)
  # $mounts is split on purpose: one option and its value per volume, whose names hold no space.
  # shellcheck disable=SC2086
  used=$(docker run --quiet --rm --name "$container" --label "comptoir.component.run=$id" \
    --platform "$PLATFORM" --network none $mounts "$IMAGE" \
    sh -c 'for cache in /caches/*; do echo "${cache##*/} $(stat -c %Y "$cache/used" 2> /dev/null)"; done')
  echo "$others" | while read -r name created_at; do
    last_used=$(echo "$used" | sed -n "s/^$name \([0-9][0-9]*\)\$/\1/p")
    if [ "$((now - ${last_used:-$created_at}))" -gt "$OLD_IN_SECONDS" ]; then
      docker volume rm "$name" > /dev/null 2>&1
    fi
  done
}

mkdir -p "$(dirname "$TIMINGS")"
rm -f "$TIMINGS"
# The image, pulled here when this machine does not hold it, so that its time is told apart.
if ! docker image inspect "$IMAGE" > /dev/null 2>&1; then
  timed "Pull of the image" docker pull --quiet --platform "$PLATFORM" "$IMAGE" > /dev/null || exit 1
fi

# A volume that exists is taken as filled, which the run says when it is not: a fill that was
# interrupted, or never started, is done again, in a volume given again to the user of the runs.
status=$NOT_FILLED
if docker volume inspect "$volume" > /dev/null 2>&1; then
  in_container none test "$mode"
  status=$?
else
  docker volume create --label "comptoir.component.cache=$(date +%s)" "$volume" > /dev/null || exit 1
  remove_old_volumes
fi
if [ "$status" -eq "$NOT_FILLED" ]; then
  own_volume || exit 1
  timed "Install of the dependencies into the cache volume" in_container bridge fill || exit 1
  in_container none test "$mode"
  status=$?
fi

docker cp --quiet "$container:/tmp/component-timings.txt" "$TIMINGS.container" > /dev/null 2>&1 &&
  cat "$TIMINGS.container" >> "$TIMINGS"
rm -f "$TIMINGS.container"

# What the last run left here is this script's to replace.
rm -rf "$LEFT"
if [ "$mode" = compare ]; then
  # The screenshots of the screens whose tests kept them, also when another test failed; none
  # when the run stopped before those tests.
  rm -rf "$SCREENSHOTS"
  docker cp --quiet "$container:$WORK/$SCREENSHOTS" "$SCREENSHOTS" > /dev/null 2>&1
fi
if [ "$status" -ne 0 ]; then
  docker cp --quiet "$container:$WORK/$LEFT" "$LEFT" > /dev/null 2>&1
  exit "$status"
fi
if [ "$mode" = update ]; then
  # The references of the container replace those of the work tree: the same bytes for a view
  # that did not change, and no file for a view that is gone.
  fresh=node_modules/.comptoir/component-references
  rm -rf "$fresh"
  docker cp --quiet "$container:$WORK/$REFERENCES" "$fresh" > /dev/null || exit 1
  mkdir -p "$REFERENCES"
  rm -f "$REFERENCES"/*.png
  mv "$fresh"/*.png "$REFERENCES"/ || exit 1
  rm -rf "$fresh"
fi
