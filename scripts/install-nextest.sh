#!/bin/sh
# Installs cargo-nextest for CI, the official prebuilt binary of its release on GitHub, checked
# against the SHA-256 written here before it is unpacked, into the folder it is given (a folder of
# cargo's `bin`, so that `cargo nextest` finds it). Linux on x86_64 or arm64 only: the runners of
# CI and the container of the job `desktop`. To change the version: the new release's
# `cargo-nextest-<version>-<target>.sha256` of https://github.com/nextest-rs/nextest/releases.
set -eu
version=0.9.152
case $(uname -m) in
  x86_64)
    target=x86_64-unknown-linux-gnu
    sum=d039b43c3e0958441b6ad0a39c8884d018b3d2e8fb9928f209074b1100b5e17a
    ;;
  aarch64)
    target=aarch64-unknown-linux-gnu
    sum=ca1f81a5b86533eb45ab97e0064aa88e925e53aab9a698ca6331a7cad1f85f07
    ;;
  *)
    echo "No cargo-nextest for $(uname -m)." >&2
    exit 1
    ;;
esac
folder=$1
archive=$(mktemp)
trap 'rm -f "$archive"' EXIT
curl --proto "=https" --tlsv1.2 --silent --show-error --fail --location --output "$archive" \
  "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$version/cargo-nextest-$version-$target.tar.gz"
echo "$sum  $archive" | sha256sum --check --quiet -
mkdir -p "$folder"
tar -xzf "$archive" -C "$folder" --no-same-owner cargo-nextest
