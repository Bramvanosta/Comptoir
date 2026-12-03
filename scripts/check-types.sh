#!/bin/sh
# Type-checks the root project and every package of the workspace, each with its own
# configuration, from the root of the repository so that every path printed starts there. A
# package that holds TypeScript without a tsconfig.json fails by name: it would otherwise be
# skipped in silence. Exits with 1 when one of them fails, after checking them all.
status=0
tsc --noEmit -p . || status=1
for package in apps/* packages/*; do
  [ -d "$package" ] || continue
  if [ -f "$package/tsconfig.json" ]; then
    tsc --noEmit -p "$package" || status=1
  elif [ -n "$(find "$package" -path '*/node_modules' -prune -o \( -name '*.ts' -o -name '*.tsx' \) -print | head -n 1)" ]; then
    echo "$package: no tsconfig.json, so its TypeScript files are not type-checked. Add one that extends @comptoir/tsconfig/base.json."
    status=1
  fi
done
exit "$status"
