#!/usr/bin/env node
// The release: one version written everywhere it lives, from the tag, after Ranch's.
//
//   node scripts/set-version.mjs v0.1.0        writes 0.1.0
//   node scripts/set-version.mjs v0.1.0-rc.1   writes 0.1.0-rc.1, a pre-release
//
// In package.json, src-tauri/tauri.conf.json, src-tauri/Cargo.toml and the app crate's entry of
// src-tauri/Cargo.lock, so that `cargo build --locked` still holds, from the root of the
// repository. Nothing is committed back: each job of release.yml writes it in its own checkout.
// Prints `version=`, `prerelease=` (true when the tag has `-rc.N`) and `product=`, the product
// name tauri.conf.json alone writes (CPT-18.2), as lines for $GITHUB_OUTPUT. Any other tag stops
// with a message and writes nothing. Node.js built-ins only: the release job installs nothing.
//
// A pre-release also follows the pre-release channel of the updates (CPT-18.7): the endpoint of
// `plugins.updater` in tauri.conf.json, `.../releases/download/update-feed/latest.json` (stable
// tags only), becomes `.../update-feed/rc.json` (every tag), so a pre-release is offered the next
// one and a release never is offered a pre-release. Both are assets of the release `update-feed`
// (scripts/publish-update.mjs). A stable tag leaves the endpoint as it is.
import { readFileSync, writeFileSync } from "node:fs";

const TAG = /^v(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)(?:-rc\.[1-9]\d*)?$/;

const fail = (message) => {
  console.error(`set-version: ${message}`);
  process.exit(1);
};

const tag = process.argv[2] ?? "";
if (!TAG.test(tag)) fail(`"${tag}" is not a version tag (expected vX.Y.Z or vX.Y.Z-rc.N)`);
const version = tag.slice(1);

const read = (path) => {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return fail(`${path} cannot be read; run from the root of the repository`);
  }
};

const configuration = read("src-tauri/tauri.conf.json");
const product = JSON.parse(configuration).productName;
if (typeof product !== "string" || product === "") fail("tauri.conf.json names no productName");
const manifest = read("src-tauri/Cargo.toml");
// The app crate is the package of src-tauri/Cargo.toml: its name is the first `name =` of its
// `[package]` table.
const crate = /^\[package\]\n(?:(?!\[)[^\n]*\n)*?name = "([^"]+)"/m.exec(manifest)?.[1];
if (!crate) fail("src-tauri/Cargo.toml names no [package]");

/** The file with `pattern` replaced, or a stop when the pattern is not in it once. */
const replaced = (path, text, pattern, by) => {
  const found = text.match(new RegExp(pattern.source, `${pattern.flags}g`)) ?? [];
  if (found.length !== 1) fail(`${path} does not hold its version once; has its layout changed?`);
  return text.replace(pattern, by);
};

const escaped = crate.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const edits = [
  ["package.json", read("package.json"), /^( {2}"version": ")[^"]*(")/m],
  ["src-tauri/tauri.conf.json", configuration, /^( {2}"version": ")[^"]*(")/m],
  // The first `version =` of the manifest is the package's: the workspace's tables come after.
  ["src-tauri/Cargo.toml", manifest, /^(\[package\]\n(?:(?!\[)[^\n]*\n)*?version = ")[^"]*(")/m],
  [
    "src-tauri/Cargo.lock",
    read("src-tauri/Cargo.lock"),
    new RegExp(`^(\\[\\[package\\]\\]\\nname = "${escaped}"\\nversion = ")[^"]*(")`, "m"),
  ],
].map(([path, text, pattern]) => [path, replaced(path, text, pattern, `$1${version}$2`)]);

const STABLE_FEED = "/releases/download/update-feed/latest.json";
const RC_FEED = "/releases/download/update-feed/rc.json";
const prerelease = version.includes("-");
if (prerelease) {
  const at = edits.findIndex(([path]) => path === "src-tauri/tauri.conf.json");
  const [path, text] = edits[at];
  if (text.split(STABLE_FEED).length !== 2)
    fail(`${path} does not hold the endpoint ${STABLE_FEED} once; has its layout changed?`);
  const switched = text.replace(STABLE_FEED, RC_FEED);
  const endpoints = JSON.parse(switched).plugins?.updater?.endpoints ?? [];
  if (!endpoints.some((url) => url.endsWith(RC_FEED)))
    fail(`${path}: the endpoint ${STABLE_FEED} is not one of plugins.updater.endpoints`);
  edits[at] = [path, switched];
}
for (const [path, text] of edits) writeFileSync(path, text);

console.log(`version=${version}`);
console.log(`prerelease=${prerelease}`);
console.log(`product=${product}`);
