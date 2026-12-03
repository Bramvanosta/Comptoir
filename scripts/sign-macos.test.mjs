// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/sign-macos.mjs against stand-ins, after Ranch's: codesign, xcrun (notarytool, stapler),
// hdiutil, spctl, ditto and xattr are fakes on a PATH that holds nothing else, so no real tool,
// keychain or Apple service is ever reached. The fakes answer as a good release would; each check
// is then shown to bite by making one fake answer otherwise.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readlinkSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import { fakeBin } from "./fixtures/fake-tools.mjs";
import {
  checkTauriConf,
  dmgName,
  hdiutil,
  makeUpdateArchive,
  nestedCode,
  parseArgs,
  RELEASE_ENV,
  readTauriConf,
  signRelease,
  updateArchiveName,
} from "./sign-macos.mjs";

const tmp = mkdtempSync(join(tmpdir(), "sign-macos-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
let n = 0;
const fresh = (name) => {
  const d = join(tmp, `${name}-${n++}`);
  mkdirSync(d, { recursive: true });
  return d;
};

// An example of an application, fictional.
const PRODUCT = "Salon Exemple";
const CONF = { productName: PRODUCT, bundle: { macOS: { minimumSystemVersion: "10.13" } } };
const APP = `${PRODUCT}.app`;
const MACHO = Buffer.from("cffaedfe07000001", "hex");
const PLIST = `<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key>
  <string>salon</string>
  <key>CFBundleIdentifier</key>
  <string>com.example.salon</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
</dict></plist>
`;

/** An application laid out as `tauri bundle` lays one out: two binaries, an icon. */
function fakeApp(dir) {
  const app = join(dir, APP);
  mkdirSync(join(app, "Contents", "MacOS"), { recursive: true });
  mkdirSync(join(app, "Contents", "Resources"), { recursive: true });
  writeFileSync(join(app, "Contents", "Info.plist"), PLIST);
  writeFileSync(join(app, "Contents", "MacOS", "salon"), MACHO);
  writeFileSync(join(app, "Contents", "MacOS", "salon-mcp"), MACHO);
  writeFileSync(join(app, "Contents", "Resources", "icon.icns"), "icns");
  return app;
}

/**
 * The tools, answering as for a good release. FAKE_* in the environment make one answer otherwise:
 * FAKE_TEAM (codesign -dvv's team), FAKE_NOTARY (the notarization status), FAKE_SPCTL
 * (Gatekeeper's source), FAKE_AUTHORITY (codesign -dvv's certificate), FAKE_FLAGS (its code
 * directory flags), FAKE_VERIFY=fail (every verify) or second (the final one only), FAKE_BUSY (how many hdiutil runs say "Resource busy"
 * first), FAKE_HDIUTIL_ERROR.
 */
function tools(dir) {
  return fakeBin(dir, {
    codesign: `
if (argv[0] === "--verify") {
  const n = Number(fs.existsSync(state + "/verify") ? fs.readFileSync(state + "/verify", "utf8") : 0) + 1
  fs.writeFileSync(state + "/verify", String(n))
  process.exit(env.FAKE_VERIFY === "fail" || (env.FAKE_VERIFY === "second" && n === 2) ? 1 : 0)
}
if (argv[0] === "-dvv") {
  console.error("Authority=" + (env.FAKE_AUTHORITY || "Developer ID Application") + ": Example (" + (env.FAKE_TEAM || "TEAM123") + ")")
  console.error("TeamIdentifier=" + (env.FAKE_TEAM || "TEAM123"))
  console.error("CodeDirectory v=20500 size=1 flags=" + (env.FAKE_FLAGS || "0x10000(runtime)") + " hashes=1+1")
}`,
    xcrun: `
if (argv[0] === "notarytool" && argv[1] === "submit") {
  if (env.FAKE_NOTARY === "not-json") { console.log("Error: HTTP status code: 401"); process.exit(1) }
  const answer = { id: "sub-1", status: env.FAKE_NOTARY || "Accepted", message: "done" }
  if (env.FAKE_NOTARY === "no-id") { delete answer.id; answer.status = "Invalid" }
  console.log(JSON.stringify(answer))
} else if (argv[0] === "notarytool" && argv[1] === "log") console.log("{ \\"issues\\": [] }")
else if (argv[0] === "stapler" && argv[1] === "staple" && argv[2].endsWith(".app")) fs.writeFileSync(path.join(argv[2], "Contents", "stapled-ticket"), "ticket")`,
    hdiutil: `
const n = Number(fs.existsSync(state + "/busy") ? fs.readFileSync(state + "/busy", "utf8") : 0)
if (n < Number(env.FAKE_BUSY || 0)) { fs.writeFileSync(state + "/busy", String(n + 1)); console.error("hdiutil: create failed - Resource busy"); process.exit(1) }
if (env.FAKE_HDIUTIL_ERROR) { console.error(env.FAKE_HDIUTIL_ERROR); process.exit(1) }
if (argv[0] === "create") {
  const src = argv[argv.indexOf("-srcfolder") + 1]
  const entries = fs.readdirSync(src).sort().map((e) => e + (fs.lstatSync(path.join(src, e)).isSymbolicLink() ? " -> " + fs.readlinkSync(path.join(src, e)) : ""))
  fs.writeFileSync(state + "/dmg-content.json", JSON.stringify(entries))
  fs.writeFileSync(argv[argv.length - 1], "a dmg")
}`,
    spctl: `console.error(argv[argv.length - 1] + ": accepted\\nsource=" + (env.FAKE_SPCTL || "Notarized Developer ID"))`,
    ditto: `
if (argv[0] === "-c") fs.writeFileSync(argv[argv.length - 1], "a zip")
else fs.cpSync(argv[0], argv[1], { recursive: true, verbatimSymlinks: true })`,
    xattr: "",
  });
}

function releaseEnv(dir, fakes, extra = {}) {
  const key = join(dir, "AuthKey.p8");
  writeFileSync(key, "-----BEGIN PRIVATE KEY-----\nfake\n-----END PRIVATE KEY-----\n", {
    mode: 0o600,
  });
  return {
    PATH: fakes.path(""),
    APPLE_SIGNING_IDENTITY: "Developer ID Application: Example (TEAM123)",
    APPLE_TEAM_ID: "TEAM123",
    APPLE_KEYCHAIN: join(dir, "comptoir-signing.keychain-db"),
    APPLE_API_KEY: "KEYID123",
    APPLE_API_ISSUER: "issuer-uuid",
    APPLE_API_KEY_PATH: key,
    ...extra,
  };
}

const NO_WAIT = { retries: 3, delayMs: 0 };
const sign = (dir, env, more = {}) =>
  signRelease({
    app: fakeApp(dir),
    out: join(dir, "out"),
    version: "0.1.0",
    release: true,
    env,
    retry: NO_WAIT,
    conf: CONF,
    ...more,
  });
const argvOf = (calls, tool, first) =>
  calls.filter((c) => c.tool === tool && (!first || c.argv[0] === first)).map((c) => c.argv);

test("AC1 a release: inside out, the Developer ID from the job's keychain, hardened runtime, timestamp, no entitlements", () => {
  const dir = fresh("release");
  const fakes = tools(dir);
  const { dmg } = sign(dir, releaseEnv(dir, fakes));
  const app = join(dir, APP);
  const signs = argvOf(fakes.calls(), "codesign", "--force");
  const id = "Developer ID Application: Example (TEAM123)";
  const kc = join(dir, "comptoir-signing.keychain-db");
  assert.deepEqual(signs, [
    [
      "--force",
      "--sign",
      id,
      "--options",
      "runtime",
      "--timestamp",
      "--keychain",
      kc,
      "--identifier",
      "salon-mcp",
      join(app, "Contents", "MacOS", "salon-mcp"),
    ],
    ["--force", "--sign", id, "--options", "runtime", "--timestamp", "--keychain", kc, app],
    ["--force", "--sign", id, "--timestamp", "--keychain", kc, dmg],
  ]);
  assert.ok(!JSON.stringify(fakes.calls()).includes("--entitlements"));
  assert.deepEqual(argvOf(fakes.calls(), "xattr"), [["-cr", app]]);
});

test("AC1 a release: the application notarized as a ditto zip with the API key (no password anywhere), stapled; then the DMG", () => {
  const dir = fresh("notary");
  const fakes = tools(dir);
  const { dmg } = sign(dir, releaseEnv(dir, fakes));
  const app = join(dir, APP);
  const zip = join(dir, "out", `${PRODUCT}-notarize.zip`);
  const creds = [
    "--key",
    join(dir, "AuthKey.p8"),
    "--key-id",
    "KEYID123",
    "--issuer",
    "issuer-uuid",
  ];
  const flow = fakes
    .calls()
    .filter((c) => c.tool === "xcrun" || (c.tool === "ditto" && c.argv[0] === "-c"))
    .map((c) => c.argv);
  assert.deepEqual(flow, [
    ["-c", "-k", "--keepParent", app, zip],
    ["notarytool", "submit", zip, ...creds, "--wait", "--timeout", "2h", "--output-format", "json"],
    ["stapler", "staple", app],
    ["stapler", "validate", app],
    ["notarytool", "submit", dmg, ...creds, "--wait", "--timeout", "2h", "--output-format", "json"],
    ["stapler", "staple", dmg],
    ["stapler", "validate", dmg],
    ["stapler", "validate", app],
    ["stapler", "validate", dmg],
  ]);
  assert.ok(!/password|APPLE_ID|"-p"/.test(JSON.stringify(fakes.calls())));
});

test("AC1 the DMG: made by hdiutil (no bundle_dmg.sh) from the application and an Applications link, HFS+, verified, named as Tauri names it", () => {
  const dir = fresh("dmg");
  const fakes = tools(dir);
  const { dmg } = sign(dir, releaseEnv(dir, fakes));
  assert.equal(dmg, join(dir, "out", dmgName(PRODUCT, "0.1.0")));
  assert.equal(dmgName("Salon", "0.1.0-rc.1"), "Salon_0.1.0-rc.1_universal.dmg");
  const [create, verify] = argvOf(fakes.calls(), "hdiutil");
  assert.deepEqual(create, [
    "create",
    "-volname",
    PRODUCT,
    "-srcfolder",
    join(dir, "out", "dmg-root"),
    "-fs",
    "HFS+",
    "-format",
    "UDZO",
    "-ov",
    dmg,
  ]);
  assert.deepEqual(verify, ["verify", dmg]);
  assert.deepEqual(JSON.parse(readFileSync(join(fakes.state, "dmg-content.json"), "utf8")), [
    "Applications -> /Applications",
    APP,
  ]);
});

test("AC1 the final checks: deep strict verify, the team on every signature, Gatekeeper's notarized source for the application and the DMG", () => {
  const dir = fresh("checks");
  const fakes = tools(dir);
  const { dmg } = sign(dir, releaseEnv(dir, fakes));
  const app = join(dir, APP);
  const calls = fakes.calls();
  const verifies = argvOf(calls, "codesign", "--verify");
  assert.equal(verifies.length, 2);
  for (const a of verifies)
    assert.deepEqual(a, ["--verify", "--deep", "--strict", "--verbose=2", app]);
  assert.deepEqual(
    argvOf(calls, "codesign", "-dvv").map((a) => a[1]),
    [join(app, "Contents", "MacOS", "salon-mcp"), app, dmg],
  );
  assert.deepEqual(argvOf(calls, "spctl"), [
    ["--assess", "--type", "execute", "-vv", app],
    ["--assess", "--type", "open", "--context", "context:primary-signature", "-vv", dmg],
  ]);
});

test("AC1 each check bites: another team, another certificate, no hardened runtime, Gatekeeper without notarization, a failed verify (also the final one alone), a refused notarization (its log fetched)", () => {
  const cases = [
    [
      { FAKE_TEAM: "OTHER" },
      /salon-mcp: not signed by team TEAM123[\s\S]*Salon Exemple\.app: not signed by team TEAM123/,
    ],
    [
      { FAKE_SPCTL: "Developer ID" },
      /Gatekeeper does not accept the application as notarized[\s\S]*the DMG as notarized/,
    ],
    [{ FAKE_VERIFY: "fail" }, /codesign --verify failed/],
    [
      { FAKE_VERIFY: "second" },
      /the release fails its checks:\n {2}codesign --verify --deep --strict refuses the application/,
    ],
    [
      { FAKE_AUTHORITY: "Apple Development" },
      /salon-mcp: not signed with a Developer ID Application certificate[\s\S]*Salon Exemple\.app: not signed with a Developer ID[\s\S]*\.dmg: not signed with a Developer ID/,
    ],
    [
      { FAKE_FLAGS: "0x2(adhoc)" },
      /salon-mcp: no hardened runtime[\s\S]*Salon Exemple\.app: no hardened runtime/,
    ],
    [{ FAKE_NOTARY: "Invalid" }, /notarization of Salon Exemple-notarize\.zip: Invalid/],
  ];
  for (const [extra, message] of cases) {
    const dir = fresh("bite");
    const fakes = tools(dir);
    assert.throws(() => sign(dir, releaseEnv(dir, fakes, extra)), message, JSON.stringify(extra));
    if (extra.FAKE_NOTARY) {
      assert.deepEqual(argvOf(fakes.calls(), "xcrun").at(-1).slice(0, 3), [
        "notarytool",
        "log",
        "sub-1",
      ]);
      assert.equal(argvOf(fakes.calls(), "hdiutil").length, 0);
    }
  }
});

test("AC1 a notarization without an answer to read, or refused without an id, stops before the DMG; no log asked without an id", () => {
  for (const [notary, message] of [
    ["not-json", /notarization of Salon Exemple-notarize\.zip: no answer/],
    ["no-id", /notarization of Salon Exemple-notarize\.zip: Invalid done/],
  ]) {
    const dir = fresh("notary-answer");
    const fakes = tools(dir);
    assert.throws(
      () => sign(dir, releaseEnv(dir, fakes, { FAKE_NOTARY: notary })),
      message,
      notary,
    );
    assert.deepEqual(
      argvOf(fakes.calls(), "xcrun").map((a) => a.slice(0, 2)),
      [["notarytool", "submit"]],
      notary,
    );
    assert.equal(argvOf(fakes.calls(), "hdiutil").length, 0, notary);
  }
});

test("AC2 a release without every APPLE_* value is refused before any tool runs, naming what is missing", () => {
  for (const name of RELEASE_ENV) {
    const dir = fresh("missing");
    const fakes = tools(dir);
    const env = releaseEnv(dir, fakes, { [name]: "" });
    assert.throws(() => sign(dir, env), new RegExp(`a release needs ${name}: nothing was signed`));
    assert.deepEqual(fakes.calls(), []);
  }
  const dir = fresh("nokey");
  const fakes = tools(dir);
  assert.throws(
    () => sign(dir, releaseEnv(dir, fakes, { APPLE_API_KEY_PATH: join(dir, "nope.p8") })),
    /APPLE_API_KEY_PATH names no file/,
  );
  assert.deepEqual(fakes.calls(), []);
});

test("AC2 a tauri.conf.json with entitlements, without the hardened runtime or without a product name is refused before any tool runs", () => {
  const cases = [
    [{ ...CONF, bundle: { macOS: { entitlements: "e.plist" } } }, /bundle\.macOS\.entitlements/],
    [{ ...CONF, bundle: { macOS: { hardenedRuntime: false } } }, /hardened runtime off/],
    [{ bundle: {} }, /names no productName/],
  ];
  for (const [conf, message] of cases) {
    const dir = fresh("conf");
    const fakes = tools(dir);
    assert.throws(() => sign(dir, releaseEnv(dir, fakes), { conf }), message);
    assert.deepEqual(fakes.calls(), []);
  }
  assert.equal(checkTauriConf(), readTauriConf().productName);
  assert.equal(checkTauriConf({ ...CONF, bundle: { macOS: { hardenedRuntime: true } } }), PRODUCT);
});

test("an application named otherwise than the product is refused before any tool runs", () => {
  const dir = fresh("name");
  const fakes = tools(dir);
  assert.throws(
    () => sign(dir, releaseEnv(dir, fakes), { conf: { productName: "Other" } }),
    /expected Other\.app/,
  );
  assert.deepEqual(fakes.calls(), []);
});

test("ad hoc (no Apple set): signed with `-`, no keychain, no timestamp, no notarization, an unsigned DMG", () => {
  const dir = fresh("adhoc");
  const fakes = tools(dir);
  const { dmg } = sign(dir, { PATH: fakes.path("") }, { release: false });
  const app = join(dir, APP);
  assert.deepEqual(argvOf(fakes.calls(), "codesign", "--force"), [
    [
      "--force",
      "--sign",
      "-",
      "--options",
      "runtime",
      "--identifier",
      "salon-mcp",
      join(app, "Contents", "MacOS", "salon-mcp"),
    ],
    ["--force", "--sign", "-", "--options", "runtime", app],
  ]);
  assert.equal(dmg, join(dir, "out", dmgName(PRODUCT, "0.1.0")));
  assert.deepEqual(argvOf(fakes.calls(), "xcrun"), []);
  assert.deepEqual(argvOf(fakes.calls(), "spctl"), []);
  assert.deepEqual(argvOf(fakes.calls(), "xattr"), []);
});

test("hdiutil is tried again on Resource busy only, three times at most", () => {
  const busy = (times, extra = {}) => {
    const dir = fresh("busy");
    const fakes = tools(dir);
    const env = { PATH: fakes.path(""), FAKE_BUSY: String(times), ...extra };
    let error = null;
    try {
      hdiutil(["create", "-srcfolder", dir, join(dir, "x.dmg")], { env, ...NO_WAIT });
    } catch (e) {
      error = e;
    }
    return { error, runs: argvOf(fakes.calls(), "hdiutil").length };
  };
  assert.deepEqual(busy(0), { error: null, runs: 1 });
  assert.deepEqual(busy(3), { error: null, runs: 4 });
  const four = busy(4);
  assert.equal(four.runs, 4);
  assert.match(four.error.message, /Resource busy/);
  const other = busy(0, { FAKE_HDIUTIL_ERROR: "hdiutil: create failed - No space left on device" });
  assert.equal(other.runs, 1);
  assert.match(other.error.message, /No space left/);
});

test("the nested code: every Mach-O of Contents but the main executable; links skipped; a nested bundle refused", () => {
  const dir = fresh("nested");
  const app = fakeApp(dir);
  assert.deepEqual(nestedCode(app), [join(app, "Contents", "MacOS", "salon-mcp")]);
  mkdirSync(join(app, "Contents", "Resources", "bin"));
  writeFileSync(join(app, "Contents", "Resources", "bin", "helper"), MACHO);
  assert.deepEqual(nestedCode(app), [
    join(app, "Contents", "Resources", "bin", "helper"),
    join(app, "Contents", "MacOS", "salon-mcp"),
  ]);
  mkdirSync(join(app, "Contents", "Frameworks", "X.framework"), { recursive: true });
  assert.throws(() => nestedCode(app), /Contents\/Frameworks\/X\.framework: a nested bundle/);
});

test("the arguments: --app, --out and --version required, --release and --updater-archive flags, anything else refused", () => {
  const ok = parseArgs(["--app", "/a/X.app", "--out", "/o", "--version", "0.1.0", "--release"]);
  assert.deepEqual(ok, {
    release: true,
    updaterArchive: false,
    app: "/a/X.app",
    out: "/o",
    version: "0.1.0",
  });
  assert.equal(
    parseArgs(["--app", "/a/X.app", "--out", "/o", "--version", "1", "--updater-archive"])
      .updaterArchive,
    true,
  );
  assert.throws(() => parseArgs(["--app", "/a/X.app", "--out", "/o"]), /needs --version/);
  assert.throws(
    () => parseArgs(["--app", "/a/X.app", "--out", "/o", "--version", "1", "--archive"]),
    /unknown argument "--archive"/,
  );
});

const MACOS_TAR = { skip: process.platform !== "darwin" && "/usr/bin/tar is not macOS's" };
/** The names an archive holds, and the archive unpacked in a fresh folder. */
function unpack(archive) {
  const names = spawnSync("/usr/bin/tar", ["-tzf", archive], { encoding: "utf8" })
    .stdout.split("\n")
    .filter(Boolean);
  const x = fresh("archive-x");
  assert.equal(spawnSync("/usr/bin/tar", ["-xzf", archive, "-C", x]).status, 0);
  return { names, x };
}

test(
  "AC2 the update archive: one application at its root, its links kept, no extended attribute, no AppleDouble file",
  MACOS_TAR,
  () => {
    const dir = fresh("archive");
    const app = fakeApp(dir);
    symlinkSync("MacOS/salon", join(app, "Contents", "link"));
    spawnSync("/usr/bin/xattr", [
      "-w",
      "com.example.test",
      "x",
      join(app, "Contents", "Info.plist"),
    ]);
    const out = fresh("archive-out");
    const archive = makeUpdateArchive(app, out, PRODUCT);
    assert.equal(archive, join(out, `${PRODUCT}.app.tar.gz`));
    assert.equal(updateArchiveName(PRODUCT), `${PRODUCT}.app.tar.gz`);
    const list = spawnSync("/usr/bin/tar", ["-tzvf", archive], { encoding: "utf8" }).stdout;
    assert.match(list, new RegExp(`${APP.replace(".", "\\.")}/Contents/link -> MacOS/salon`));
    assert.doesNotMatch(list, /\/\._|LIBARCHIVE\.xattr/);
    // The updater drops the first component of every entry and swaps what is left in at the running
    // application's path: one application holding everything, no `./` before it, nothing beside it.
    const { names, x } = unpack(archive);
    assert.ok(names.includes(`${APP}/Contents/Info.plist`), names.join(", "));
    assert.deepEqual([...new Set(names.map((name) => name.split("/")[0]))], [APP]);
    assert.equal(readlinkSync(join(x, APP, "Contents", "link")), "MacOS/salon");
    assert.ok(lstatSync(join(x, APP, "Contents", "link")).isSymbolicLink());
    const attrs = spawnSync("/usr/bin/xattr", [join(x, APP, "Contents", "Info.plist")], {
      encoding: "utf8",
    }).stdout;
    // macOS adds com.apple.provenance itself on extraction; the archive's own attribute must not come back.
    assert.doesNotMatch(attrs, /com\.example\.test/);
  },
);

test("AC2 the update archive's command: /usr/bin/tar, no mac metadata, no xattrs, COPYFILE_DISABLE, the application alone", () => {
  const dir = fresh("tar-argv");
  const app = fakeApp(dir);
  const fakes = fakeBin(dir, {
    tar: `fs.writeFileSync(state + "/env.json", JSON.stringify(env.COPYFILE_DISABLE ?? null))`,
  });
  const archive = makeUpdateArchive(app, fresh("tar-out"), PRODUCT, {
    env: { PATH: "" },
    tar: join(fakes.bin, "tar"),
  });
  assert.deepEqual(fakes.calls()[0].argv, [
    "--no-mac-metadata",
    "--no-xattrs",
    "-czf",
    archive,
    "-C",
    dir,
    APP,
  ]);
  assert.equal(JSON.parse(readFileSync(join(fakes.state, "env.json"), "utf8")), "1");
  const src = readFileSync(join(import.meta.dirname, "sign-macos.mjs"), "utf8");
  assert.match(src, /\{ env = process\.env, tar = "\/usr\/bin\/tar" \} = \{\}/);
});

test(
  "AC2 a release with --updater-archive: the archive holds the application as it ships, stapled; without the flag, none",
  MACOS_TAR,
  () => {
    const dir = fresh("release-archive");
    const fakes = tools(dir);
    const { archive, dmg } = sign(dir, releaseEnv(dir, fakes), { updaterArchive: true });
    assert.equal(archive, join(dir, "out", `${PRODUCT}.app.tar.gz`));
    assert.ok(existsSync(dmg));
    const { names, x } = unpack(archive);
    assert.ok(names.includes(`${APP}/Contents/stapled-ticket`), names.join(", "));
    assert.equal(readFileSync(join(x, APP, "Contents", "MacOS", "salon"))[0], MACHO[0]);
    const plain = fresh("release-plain");
    const without = sign(plain, releaseEnv(plain, tools(plain)));
    assert.equal(without.archive, null);
    assert.ok(!existsSync(join(plain, "out", `${PRODUCT}.app.tar.gz`)));
    const adhoc = fresh("adhoc-archive");
    const a = sign(
      adhoc,
      { PATH: tools(adhoc).path("") },
      { release: false, updaterArchive: true },
    );
    assert.ok(existsSync(a.archive));
  },
);
