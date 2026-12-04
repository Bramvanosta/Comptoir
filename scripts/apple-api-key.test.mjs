// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/apple-api-key.mjs with a throwaway P-256 key made here, never a real one: each form a
// key pasted from a password manager may take is written back as the same PKCS#8 PEM, what is not
// such a key is refused with one line that names why and holds nothing of the value, and the file
// is 0600.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { generateKeyPairSync } from "node:crypto";
import { existsSync, mkdtempSync, readFileSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import { ApiKeyError, normalizeApiKey } from "./apple-api-key.mjs";

const SCRIPT = join(import.meta.dirname, "apple-api-key.mjs");
const tmp = mkdtempSync(join(tmpdir(), "apple-api-key-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
let n = 0;

const pkcs8 = (options) =>
  generateKeyPairSync("ec", { ...options, privateKeyEncoding: { type: "pkcs8", format: "pem" } })
    .privateKey;
/** The throwaway key as App Store Connect writes a `.p8`: a PEM, LF, a newline at its end. */
const PEM = pkcs8({ namedCurve: "prime256v1" });
const BODY = PEM.split("\n")
  .filter((l) => l && !l.startsWith("-----"))
  .join("");

const run = (value, file = join(tmp, `AuthKey-${n++}.p8`), args = [file]) => {
  const env = { PATH: process.env.PATH };
  if (value !== undefined) env.APPLE_API_KEY_P8 = value;
  const r = spawnSync(process.execPath, [SCRIPT, ...args], { encoding: "utf8", env });
  return { ...r, file };
};

test("the key as App Store Connect gives it is written as it is", () => {
  assert.equal(normalizeApiKey(PEM), PEM);
});

const FORMS = {
  "no newline at the end": PEM.trimEnd(),
  "literal \\n": PEM.replaceAll("\n", "\\n"),
  "literal \\r\\n": PEM.replaceAll("\n", "\\r\\n"),
  CRLF: PEM.replaceAll("\n", "\r\n"),
  "one line, header and body run together": PEM.replaceAll("\n", ""),
  "one line, spaces for newlines": PEM.replaceAll("\n", " "),
  "the base64 body alone": BODY,
  "the body alone over several lines": PEM.split("\n").slice(1, -2).join("\n"),
  "double quotes and spaces around": `  "${PEM}"  \n`,
  "single quotes around a literal \\n form": `'${PEM.replaceAll("\n", "\\n")}'`,
  "tabs and blank lines": `\t\n${PEM.replaceAll("\n", "\n\n")}\t`,
};

for (const [form, value] of Object.entries(FORMS))
  test(`${form}: the same PEM`, () => {
    assert.equal(normalizeApiKey(value), PEM);
  });

test("the body alone is wrapped at 64 columns between its BEGIN and END lines", () => {
  const lines = normalizeApiKey(BODY).split("\n");
  assert.equal(lines[0], "-----BEGIN PRIVATE KEY-----");
  assert.equal(lines.at(-2), "-----END PRIVATE KEY-----");
  assert.equal(lines.at(-1), "");
  assert.ok(BODY.length > 64);
  for (const line of lines.slice(1, -3)) assert.equal(line.length, 64);
  assert.ok(lines.at(-3).length <= 64);
});

const REFUSED = [
  [undefined, /APPLE_API_KEY_P8 is empty$/],
  ["", /APPLE_API_KEY_P8 is empty$/],
  ['  ""  ', /APPLE_API_KEY_P8 is empty$/],
  ["canary-not-a-key", /APPLE_API_KEY_P8 has no PRIVATE KEY header and no valid base64 body$/],
  [
    `-----BEGIN PRIVATE KEY-----\ncanary!!\n-----END PRIVATE KEY-----`,
    /APPLE_API_KEY_P8 has no PRIVATE KEY header and no valid base64 body$/,
  ],
  [BODY.slice(0, -3), /APPLE_API_KEY_P8 has no PRIVATE KEY header and no valid base64 body$/],
  [
    PEM.replace("PRIVATE KEY-----", "EC PRIVATE KEY-----"),
    /APPLE_API_KEY_P8 holds a PEM block other than PRIVATE KEY \(PKCS#8\)$/,
  ],
  ["Y2FuYXJ5LWNhbmFyeQ==", /APPLE_API_KEY_P8 is not a readable PKCS#8 private key$/],
  [
    pkcs8({ namedCurve: "secp384r1" }),
    /APPLE_API_KEY_P8 is not an EC P-256 key, the kind App Store Connect makes$/,
  ],
  [
    generateKeyPairSync("ed25519", { privateKeyEncoding: { type: "pkcs8", format: "pem" } })
      .privateKey,
    /APPLE_API_KEY_P8 is not an EC P-256 key, the kind App Store Connect makes$/,
  ],
];

test("what is not an EC P-256 PKCS#8 key is refused, naming why", () => {
  for (const [value, message] of REFUSED)
    assert.throws(
      () => normalizeApiKey(value),
      (e) => e instanceof ApiKeyError && message.test(e.message),
      String(value),
    );
});

test("run: each form written as the PEM, 0600, nothing printed", () => {
  for (const [form, value] of Object.entries({ "as given": PEM, ...FORMS })) {
    const r = run(value);
    assert.equal(r.status, 0, `${form}: ${r.stderr}`);
    assert.equal(r.stdout + r.stderr, "", form);
    assert.equal(readFileSync(r.file, "utf8"), PEM, form);
    assert.equal(statSync(r.file).mode & 0o777, 0o600, form);
  }
});

test("run: a file already there with wider modes is rewritten 0600", () => {
  const file = join(tmp, "wide.p8");
  const first = spawnSync("/bin/sh", ["-c", `umask 000 && : > "${file}"`]);
  assert.equal(first.status, 0);
  const r = run(PEM, file);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(statSync(file).mode & 0o777, 0o600);
});

test("run: a refusal is one line on stderr, no file, nothing of the value", () => {
  const secretish = [
    ...REFUSED.map(([v]) => v),
    // A real body with garbage in it: the parts of the body must not come back either.
    `${BODY.slice(0, 40)}%%${BODY.slice(40)}`,
    PEM.replace(BODY.slice(10, 30), "A".repeat(20)),
  ];
  for (const value of secretish) {
    const r = run(value);
    assert.notEqual(r.status, 0, String(value));
    assert.equal(r.stdout, "");
    assert.match(r.stderr, /^apple-api-key: APPLE_API_KEY_P8 [^\n]+\n$/, String(value));
    assert.ok(!existsSync(r.file), String(value));
    for (const piece of String(value ?? "").match(/[A-Za-z0-9+/]{8,}/g) ?? [])
      assert.ok(!r.stderr.includes(piece), `${piece} printed`);
    assert.doesNotMatch(r.stderr, /canary/);
  }
});

test("run: the key never comes from argv; one argument, the file", () => {
  for (const args of [[], ["a", "b"], ["--key", PEM], [""]]) {
    const r = run(PEM, undefined, args);
    assert.notEqual(r.status, 0, JSON.stringify(args));
    assert.equal(
      r.stderr,
      "apple-api-key: it takes one argument, the file to write; the key comes in APPLE_API_KEY_P8\n",
    );
    assert.ok(!r.stderr.includes(BODY.slice(0, 16)));
  }
});

test("run: a file that cannot be written names the error's code alone", () => {
  const r = run(PEM, join(tmp, "missing", "AuthKey.p8"));
  assert.notEqual(r.status, 0);
  assert.equal(r.stderr, "apple-api-key: cannot write the key file (ENOENT)\n");
});
