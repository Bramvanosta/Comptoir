// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/minisign.mjs, after Ranch's. fixtures/minisign/ holds a throwaway key pair made for
// these tests only by the Tauri CLI the lockfile pins (2.12.6: `tauri signer generate -p
// test-password`), and that CLI's signature of payload.bin (`tauri signer sign`). The CLI's
// signatures are randomized, so ours are checked by verifying, not by comparing bytes. The
// application's own key (`plugins.updater.pubkey` of src-tauri/tauri.conf.json) is Bram's: its
// private half is a secret of the release, never here, so a signature made with it is the first
// tag's to show (evidence/18.7.md); here a tauri.conf.json that trusts the test key stands in.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import {
  appPublicKey,
  MinisignError,
  parseArgs,
  parsePublicKey,
  parseSecretKey,
  scryptParams,
  signData,
  signFile,
  trustedComment,
  verifyData,
} from "./minisign.mjs";

const SCRIPT = join(import.meta.dirname, "minisign.mjs");
const F = join(import.meta.dirname, "fixtures", "minisign");
const fixture = (name, enc) => readFileSync(join(F, name), enc);
const PUB = fixture("test-only.key.pub", "utf8");
const pub = parsePublicKey(PUB);
const KEY = fixture("test-only.key", "utf8");
const PASSWORD = "test-password";
/** The key ids, as minisign prints them: the test pair's, and the application's (Bram's). */
const TEST_ID = "B29503945FE7724B";
const APP_ID = "5CC110C78059111E";
const tmp = mkdtempSync(join(tmpdir(), "minisign-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
let n = 0;
const fresh = (name) => {
  const d = join(tmp, `${name}-${n++}`);
  mkdirSync(d, { recursive: true });
  return d;
};

/** The `.sig` content with one line of its text replaced. */
const editLine = (sig, i, change) => {
  const lines = Buffer.from(sig, "base64").toString("utf8").split("\n");
  lines[i] = change(lines[i]);
  return Buffer.from(lines.join("\n"), "utf8").toString("base64");
};

/** A tauri.conf.json whose updater trusts `pubkey`, and its parsed key. */
function confTrusting(pubkey) {
  const conf = join(fresh("conf"), "tauri.conf.json");
  writeFileSync(conf, JSON.stringify({ plugins: { updater: { pubkey } } }));
  return { conf, expected: appPublicKey(conf) };
}

test("the application trusts Bram's key, not the test pair's", () => {
  const app = appPublicKey();
  assert.equal(Buffer.from(app.keyId).reverse().toString("hex").toUpperCase(), APP_ID);
  assert.notDeepEqual(app.publicKey, pub.publicKey);
  const none = join(fresh("conf"), "tauri.conf.json");
  writeFileSync(none, JSON.stringify({ plugins: {} }));
  assert.throws(() => appPublicKey(none), /tauri\.conf\.json has no plugins\.updater\.pubkey/);
});

test("scrypt parameters are libsodium's pickparams (rsign2's key, and the sensitive limits)", () => {
  assert.deepEqual(scryptParams(1048576, 33554432), { N: 32768, r: 8, p: 1 });
  assert.deepEqual(scryptParams(33554432, 1073741824), { N: 1048576, r: 8, p: 1 });
  assert.deepEqual(scryptParams(1000, 1 << 30), { N: 1024, r: 8, p: 1 }); // opslimit floor 32768
});

test("the Tauri CLI's key opens with its password, and with no other", () => {
  const key = parseSecretKey(KEY, PASSWORD, pub);
  assert.deepEqual(key.keyId, pub.keyId);
  assert.deepEqual(key.publicKey, pub.publicKey);
  assert.throws(() => parseSecretKey(KEY, "wrong", pub), /does not open with this password/);
  assert.throws(() => parseSecretKey(KEY, undefined, pub), /does not open with this password/);
});

test("a key other than the application's is refused, naming both ids", () => {
  assert.throws(
    () => parseSecretKey(KEY, PASSWORD, appPublicKey()),
    new RegExp(
      `\\(id ${TEST_ID}\\) is not the one the application trusts \\(id ${APP_ID}, tauri\\.conf\\.json\\)`,
    ),
  );
});

test("the Tauri CLI's signature verifies", () => {
  const { comment } = verifyData(fixture("payload.bin"), fixture("payload.bin.sig", "utf8"), pub);
  assert.match(comment, /^timestamp:\d+\tfile:payload\.bin$/);
});

test("our signature: the bundler's layout, prehashed, verified", () => {
  const key = parseSecretKey(KEY, PASSWORD, pub);
  const data = Buffer.from("an update archive");
  const sig = signData(data, key, trustedComment("/x/Salon.app.tar.gz", "0.5.0", 1793773210));
  const lines = Buffer.from(sig, "base64").toString("utf8").split("\n");
  assert.equal(lines.length, 5);
  assert.equal(lines[0], "untrusted comment: signature from tauri secret key");
  const raw = Buffer.from(lines[1], "base64");
  assert.equal(raw.length, 74);
  assert.equal(raw.subarray(0, 2).toString(), "ED");
  assert.deepEqual(raw.subarray(2, 10), pub.keyId);
  assert.equal(
    lines[2],
    "trusted comment: timestamp:1793773210\tfile:Salon.app.tar.gz\tversion:0.5.0",
  );
  assert.match(lines[3], /^[A-Za-z0-9+/=]{88}$/);
  assert.equal(lines[4], "");
  assert.equal(
    verifyData(data, sig, pub).comment,
    "timestamp:1793773210\tfile:Salon.app.tar.gz\tversion:0.5.0",
  );
});

test("verification refuses another file, an edited comment, another key id, another algorithm", () => {
  const sig = fixture("payload.bin.sig", "utf8");
  const data = fixture("payload.bin");
  assert.throws(() => verifyData(Buffer.from("other"), sig, pub), /does not match the file/);
  assert.throws(
    () =>
      verifyData(
        data,
        editLine(sig, 2, (l) => `${l}x`),
        pub,
      ),
    /trusted comment's signature/,
  );
  assert.throws(
    () => verifyData(data, sig, appPublicKey()),
    new RegExp(`signed by key ${TEST_ID}, not ${APP_ID}`),
  );
  const otherAlg = editLine(sig, 1, (l) => {
    const raw = Buffer.from(l, "base64");
    raw.write("XX", 0);
    return raw.toString("base64");
  });
  assert.throws(() => verifyData(data, otherAlg, pub), /unknown signature algorithm XX/);
  assert.throws(
    () => verifyData(data, Buffer.from("nothing").toString("base64"), pub),
    MinisignError,
  );
});

test("AC1: signFile writes <file>.sig that verifies against the key of tauri.conf.json", () => {
  const { conf, expected } = confTrusting(PUB);
  const dir = fresh("sign");
  const file = join(dir, "Salon.app.tar.gz");
  writeFileSync(file, "an update archive");
  const keyFile = join(dir, "updater.key");
  writeFileSync(keyFile, `${KEY}\n`, { mode: 0o600 });
  const env = { TAURI_SIGNING_PRIVATE_KEY_PASSWORD: PASSWORD };
  const sig = signFile(file, { keyFile, version: "0.5.0", env, expected, now: 1793773210123 });
  assert.equal(sig, `${file}.sig`);
  assert.equal(statSync(keyFile).mode & 0o777, 0o600);
  const { comment } = verifyData(readFileSync(file), readFileSync(sig, "utf8"), appPublicKey(conf));
  assert.equal(comment, "timestamp:1793773210\tfile:Salon.app.tar.gz\tversion:0.5.0");
});

test("AC1: another key or a wrong password is refused before a .sig is written", () => {
  const dir = fresh("refuse");
  const file = join(dir, "Salon.app.tar.gz");
  writeFileSync(file, "an update archive");
  const keyFile = join(dir, "updater.key");
  writeFileSync(keyFile, KEY, { mode: 0o600 });
  const { expected } = confTrusting(PUB);
  for (const [env, trusted, said] of [
    [{ TAURI_SIGNING_PRIVATE_KEY_PASSWORD: "wrong" }, expected, /does not open with this password/],
    [{}, expected, /does not open with this password/],
    [{ TAURI_SIGNING_PRIVATE_KEY_PASSWORD: PASSWORD }, appPublicKey(), /is not the one/],
  ]) {
    assert.throws(
      () => signFile(file, { keyFile, version: "0.5.0", env, expected: trusted }),
      said,
    );
    assert.ok(!existsSync(`${file}.sig`));
  }
});

test("the command line: the repository's tauri.conf.json refuses the test key, exit 1, no .sig", () => {
  const dir = fresh("cli");
  const file = join(dir, "Salon.app.tar.gz");
  writeFileSync(file, "an update archive");
  const keyFile = join(dir, "updater.key");
  writeFileSync(keyFile, KEY, { mode: 0o600 });
  const r = spawnSync(
    process.execPath,
    [SCRIPT, "sign", file, "--key-file", keyFile, "--version", "0.5.0"],
    { encoding: "utf8", env: { TAURI_SIGNING_PRIVATE_KEY_PASSWORD: PASSWORD } },
  );
  assert.equal(r.status, 1);
  assert.match(r.stderr, new RegExp(`^minisign: the private key \\(id ${TEST_ID}\\)`));
  assert.doesNotMatch(r.stderr, new RegExp(PASSWORD));
  assert.ok(!existsSync(`${file}.sig`));
  const v = spawnSync(
    process.execPath,
    [SCRIPT, "verify", join(F, "payload.bin"), "--signature", join(F, "payload.bin.sig")],
    { encoding: "utf8" },
  );
  assert.equal(v.status, 1);
  assert.match(v.stderr, new RegExp(`signed by key ${TEST_ID}, not ${APP_ID}`));
});

test("the arguments: sign needs --key-file and --version, verify --signature", () => {
  assert.deepEqual(parseArgs(["sign", "a", "--key-file", "k", "--version", "1.0.0"]), {
    command: "sign",
    file: "a",
    keyFile: "k",
    version: "1.0.0",
  });
  assert.throws(() => parseArgs(["sign", "a", "--key-file", "k"]), /sign needs --version/);
  assert.throws(() => parseArgs(["verify", "a"]), /verify needs --signature/);
  assert.throws(() => parseArgs(["sign", "a", "--key", "k"]), /unknown argument "--key"/);
  assert.throws(() => parseArgs(["publish", "a"]), /usage/);
});
