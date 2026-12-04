#!/usr/bin/env bash
# The release: attach a platform's files to the tag's release, after Ranch's.
#
#   bash scripts/attach-release.sh macos <dir>
#
# The job `attach` of release.yml runs it on the files of <dir>, already checked against the sums
# the signing job gave. It writes SHA256SUMS-<platform>.txt, the sums of every file of <dir>, and
# uploads them all with `--clobber`: a re-run replaces what an earlier run attached, public release
# or not. macOS is the only platform.
#
# Except the update the feed already serves (CPT-18.7). Once the job `publish` has written
# `platform-darwin-*.json` on this release, installed copies are told to download this release's
# <product>.app.tar.gz and to check it against that signature: a re-run must not swap either. So
# the published archive and its .sig are kept: downloaded into <dir> in place of this run's (so the
# sums list them), checked against the application's public key (scripts/minisign.mjs), and not
# uploaded again. Everything else, the DMG, is replaced as before.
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
here=$(cd "$(dirname "$0")" && pwd)
sums="SHA256SUMS-$platform.txt"
feeds="darwin-aarch64 darwin-x86_64"
listed() {
  (cd "$dir" && find . -maxdepth 1 -type f ! -name '.*' ! -name "$sums" | sed 's|^\./||' | LC_ALL=C sort)
}
[ -n "$(listed)" ] || die "no file to attach in $dir"

updater=()
for f in "$dir"/*.app.tar.gz; do [ -e "$f" ] && updater+=("$(basename "$f")"); done
[ "${#updater[@]}" -le 1 ] || die "more than one .app.tar.gz in $dir"

assets=$(gh release view "$tag" --json assets --jq '.assets[].name')
has_asset() { printf '%s\n' "$assets" | grep -Fxq -- "$1"; }

frozen=()
for p in $feeds; do
  if has_asset "platform-$p.json"; then
    # The feed serves this platform from this release: its update stays as published.
    if [ "${#updater[@]}" -eq 0 ]; then
      updater=("$(printf '%s\n' "$assets" | grep -E '\.app\.tar\.gz$' | head -1 || true)")
    fi
    f=${updater[0]}
    [ -n "$f" ] && has_asset "$f" && has_asset "$f.sig" ||
      die "platform-$p.json is published but its .app.tar.gz or its .sig is not on the release: fix the release by hand"
    frozen=("$f" "$f.sig")
    break
  fi
done

if [ "${#frozen[@]}" -gt 0 ]; then
  kept=$(mktemp -d)
  for f in "${frozen[@]}"; do
    gh release download "$tag" --pattern "$f" --dir "$kept" --clobber
    [ -f "$kept/$f" ] || die "could not download the published $f"
  done
  node "$here/minisign.mjs" verify "$kept/${frozen[0]}" --signature "$kept/${frozen[1]}" ||
    die "the published ${frozen[0]} does not match its published signature"
  for f in "${frozen[@]}"; do
    if [ -f "$dir/$f" ] && ! cmp -s "$dir/$f" "$kept/$f"; then
      echo "::notice::$f: the feed already serves the published one; this run's is not attached"
    fi
    cp "$kept/$f" "$dir/$f"
  done
  rm -rf "$kept"
fi

rm -f "$dir/$sums"
files=$(listed)
(cd "$dir" && printf '%s\n' "$files" | tr '\n' '\0' | xargs -0 shasum -a 256 >"$sums.part" &&
  mv "$sums.part" "$sums")
cat "$dir/$sums"

upload=()
for f in "$dir"/*; do
  name=$(basename "$f")
  skip=false
  for k in ${frozen[@]+"${frozen[@]}"}; do [ "$k" = "$name" ] && skip=true; done
  $skip || upload+=("$f")
done
gh release upload "$tag" "${upload[@]}" --clobber
