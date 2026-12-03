#!/usr/bin/env bash
# The release: attach a platform's files to the tag's release, after Ranch's.
#
#   bash scripts/attach-release.sh macos <dir>
#
# The job `attach` of release.yml runs it on the files of <dir>, already checked against the
# sha256 the job that made them gave. It writes SHA256SUMS-<platform>.txt, the sums of every file
# of <dir>, and uploads them all with `--clobber`: a re-run replaces what an earlier run attached,
# public release or not. macOS is the only platform. Ranch's keeping of an update the feed already
# serves comes with the feed (CPT-18.7).
#
# Environment: GH_TOKEN (contents: write), GH_REPO (owner/name), GITHUB_REF_NAME (the tag).
set -euo pipefail

platform=${1:-}
dir=${2:-}
tag=${GITHUB_REF_NAME:?GITHUB_REF_NAME is the tag}
die() {
  echo "::error::attach-release: $*"
  exit 1
}
[ "$platform" = macos ] && [ -d "$dir" ] || die "usage: attach-release.sh macos <dir>"
sums="SHA256SUMS-$platform.txt"

rm -f "$dir/$sums"
files=$(cd "$dir" && find . -maxdepth 1 -type f ! -name '.*' | sed 's|^\./||' | LC_ALL=C sort)
[ -n "$files" ] || die "no file to attach in $dir"
(cd "$dir" && printf '%s\n' "$files" | tr '\n' '\0' | xargs -0 shasum -a 256 >"$sums.part" &&
  mv "$sums.part" "$sums")
cat "$dir/$sums"

upload=()
for f in "$dir"/*; do upload+=("$f"); done
gh release upload "$tag" "${upload[@]}" --clobber
