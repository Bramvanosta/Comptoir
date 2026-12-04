// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/release-preflight.mjs: each set of secrets all or nothing, from the presences alone.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, describe, test } from "node:test";

import { preflight, SETS } from "./release-preflight.mjs";

const SCRIPT = join(import.meta.dirname, "release-preflight.mjs");
const APPLE = SETS.apple.names;
const UPDATER = SETS.updater.names;
const ALL = [...APPLE, ...UPDATER];
const tmp = mkdtempSync(join(tmpdir(), "release-preflight-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
let n = 0;

const presences = (given) =>
  Object.fromEntries(ALL.map((name) => [`HAS_${name}`, String(given.includes(name))]));

/** The script run as the job runs it, with the presences of `given`. */
function run(given) {
  const output = join(tmp, `output-${n++}`);
  writeFileSync(output, "");
  const r = spawnSync(process.execPath, [SCRIPT, "--output", output], {
    encoding: "utf8",
    env: { PATH: "/usr/bin:/bin", ...presences(given) },
  });
  return { ...r, output: readFileSync(output, "utf8") };
}

describe("release-preflight.mjs", () => {
  test("the Apple set holds the seven secrets of the signature and the notarization, the updater set the two of the updater key", () => {
    assert.deepEqual(Object.keys(SETS), ["apple", "updater"]);
    assert.deepEqual(UPDATER, ["TAURI_SIGNING_PRIVATE_KEY", "TAURI_SIGNING_PRIVATE_KEY_PASSWORD"]);
    assert.deepEqual(APPLE, [
      "APPLE_CERTIFICATE",
      "APPLE_CERTIFICATE_PASSWORD",
      "APPLE_SIGNING_IDENTITY",
      "APPLE_TEAM_ID",
      "APPLE_API_KEY",
      "APPLE_API_ISSUER",
      "APPLE_API_KEY_P8",
    ]);
  });

  test("an absent set is no error and says what ships without it", () => {
    const r = run([]);
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.output, "signed=false\nupdates=off\n");
    assert.match(
      r.stdout,
      /::warning::No TAURI_SIGNING_PRIVATE_KEY, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: no update archive is made or signed and no update is published/,
    );
    assert.match(
      r.stdout,
      /::warning::No APPLE_CERTIFICATE, .*, APPLE_API_KEY_P8: the macOS application is not signed with a Developer ID nor notarized: Gatekeeper refuses it once downloaded/,
    );
  });

  test("every set whole is used, with nothing said", () => {
    const r = run(ALL);
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.output, "signed=true\nupdates=on\n");
    assert.doesNotMatch(r.stdout, /::(warning|error)::/);
  });

  test("each set on its own: the updater without the Apple set, and the reverse", () => {
    const updater = run(UPDATER);
    assert.equal(updater.status, 0, updater.stderr);
    assert.equal(updater.output, "signed=false\nupdates=on\n");
    const apple = run(APPLE);
    assert.equal(apple.status, 0, apple.stderr);
    assert.equal(apple.output, "signed=true\nupdates=off\n");
  });

  for (const missing of UPDATER) {
    test(`the updater set given without ${missing} fails naming it, and writes no output`, () => {
      const r = run(ALL.filter((name) => name !== missing));
      assert.equal(r.status, 1);
      assert.match(
        r.stdout,
        new RegExp(
          `::error::the signature of the update archive .* or none: missing ${missing}$`,
          "m",
        ),
      );
      assert.equal(r.output, "");
    });
  }

  for (const missing of APPLE) {
    test(`a set given without ${missing} fails naming it, and writes no output`, () => {
      const r = run(ALL.filter((name) => name !== missing));
      assert.equal(r.status, 1);
      assert.match(
        r.stdout,
        new RegExp(`::error::the Developer ID signature .* or none: missing ${missing}$`, "m"),
      );
      assert.equal(r.output, "");
    });
  }

  test("a set given with one secret names the six missing", () => {
    const { errors, outputs } = preflight(presences(["APPLE_TEAM_ID"]));
    assert.deepEqual(outputs, { updates: "off" });
    assert.equal(errors.length, 1);
    assert.match(
      errors[0],
      /missing APPLE_CERTIFICATE, APPLE_CERTIFICATE_PASSWORD, APPLE_SIGNING_IDENTITY, APPLE_API_KEY, APPLE_API_ISSUER, APPLE_API_KEY_P8$/,
    );
  });

  test("a presence is `true` alone: an empty or other value counts as absent", () => {
    const { outputs } = preflight({ ...presences(ALL), HAS_APPLE_TEAM_ID: "" });
    assert.deepEqual(outputs, { updates: "on" });
    assert.deepEqual(preflight({ ...presences(ALL), HAS_APPLE_API_KEY: "1" }).errors.length, 1);
    assert.deepEqual(
      preflight({ ...presences(ALL), HAS_TAURI_SIGNING_PRIVATE_KEY_PASSWORD: "yes" }).errors.length,
      1,
    );
  });

  test("without --output it stops with its usage", () => {
    const r = spawnSync(process.execPath, [SCRIPT], { encoding: "utf8" });
    assert.equal(r.status, 1);
    assert.match(r.stderr, /usage: release-preflight\.mjs --output <file>/);
  });
});
