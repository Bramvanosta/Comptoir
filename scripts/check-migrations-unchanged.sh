#!/bin/sh
# Fails when a migration that may already be applied somewhere changed or was removed, naming the
# file. sqlx records the checksum of each migration it applies and refuses to start when a file no
# longer matches it: editing a shipped migration, even a comment, stops every station that applied
# it. The schema changes with a new migration. Taken from Ranch's script of the same name.
#
#   sh scripts/check-migrations-unchanged.sh [base]     (default: origin/main)
#
# Compares the working tree with the point where it left `base`. A new migration passes when it is
# numbered above the newest of that point: sqlx would apply one numbered below on a station that
# has the newest already, out of order. The newest migration of that point may still change while no release tag (v*) contains it:
# nobody outside has applied it. It needs the history and the tags (CI fetches them).
set -eu

base="${1:-origin/main}"
dir="src-tauri/crates/sqlite/migrations"

if ! git rev-parse --verify --quiet "$base^{commit}" > /dev/null; then
  echo "migrations: no \"$base\" to compare with (fetch it first)" >&2
  exit 1
fi
fork=$(git merge-base "$base" HEAD)

newest=$(git ls-tree --name-only "$fork" "$dir/" | grep '\.sql$' | sort | tail -n 1 || true)
changed=$(git diff --name-only --no-renames --diff-filter=MD "$fork" -- "$dir" | grep '\.sql$' || true)
# The new migrations, those not yet committed included.
new=$({
  git diff --name-only --no-renames --diff-filter=A "$fork" -- "$dir"
  git ls-files --others --exclude-standard -- "$dir"
} | grep '\.sql$' || true)

# The version of a migration: the number its name starts with, in base ten.
version() {
  number=$(basename "$1" | sed 's/_.*//; s/^0*//')
  echo "${number:-0}"
}

status=0
for file in $changed; do
  if [ "$file" = "$newest" ]; then
    commit=$(git log --diff-filter=A --format=%H -n 1 "$fork" -- "$file")
    released=$(git tag --list 'v*' --contains "$commit")
    [ -z "$released" ] && continue
    echo "migrations: $file changed or removed, but it shipped in $(echo "$released" | head -n 1)" >&2
  else
    echo "migrations: $file changed or removed" >&2
  fi
  status=1
done

if [ -n "$newest" ]; then
  for file in $new; do
    if [ "$(version "$file")" -le "$(version "$newest")" ]; then
      echo "migrations: $file is new but not numbered above $newest, the newest of the base" >&2
      status=1
    fi
  done
fi

if [ "$status" -ne 0 ]; then
  echo "A migration that may be applied somewhere never changes, and a new one comes after it: add a new migration, numbered above the newest." >&2
fi
exit "$status"
