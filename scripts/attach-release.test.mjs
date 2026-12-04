// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/attach-release.sh against a `gh` whose release is a folder, never the real GitHub, and a
// `node` standing in for minisign.mjs's verify (FAKE_VERIFY=fail refuses): minisign.test.mjs tests
// the verification itself.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, describe, test } from "node:test";

import { fakeBin } from "./fixtures/fake-tools.mjs";

const SCRIPT = join(import.meta.dirname, "attach-release.sh");
const tmp = mkdtempSync(join(tmpdir(), "attach-release-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
let n = 0;
const fresh = (name) => {
  const d = join(tmp, `${name}-${n++}`);
  mkdirSync(d, { recursive: true });
  return d;
};
const sha256 = (data) => createHash("sha256").update(data).digest("hex");

// An example of an application's files, fictional.
const PACKED = "Salon_0.1.0-rc.1_universal.dmg";
const MAC = {
  "Salon_0.1.0-rc.1_universal.dmg": "dmg-1",
  "Salon.app.tar.gz": "archive-1",
  "Salon.app.tar.gz.sig": "sig-1",
};

/** A release (a folder) holding `assets`, and the script run on a folder holding `files`. */
function attach(platform, files, assets = {}, env = {}, release = fresh("release")) {
  for (const [name, content] of Object.entries(assets)) writeFileSync(join(release, name), content);
  const fakes = fakeBin(fresh("fakes"), {
    gh: `
const opt = (f) => argv.filter((x, i) => argv[i - 1] === f)
const rel = env.FAKE_RELEASE_DIR
if (argv[1] === "view") for (const f of fs.readdirSync(rel).sort()) console.log(f)
else if (argv[1] === "download") for (const p of opt("--pattern")) {
  if (fs.existsSync(path.join(rel, p))) fs.copyFileSync(path.join(rel, p), path.join(opt("--dir")[0], p))
}
else if (argv[1] === "upload") for (const f of argv.slice(3).filter((a) => !a.startsWith("--"))) fs.copyFileSync(f, path.join(rel, path.basename(f)))`,
    node: `process.exit(env.FAKE_VERIFY === "fail" ? 1 : 0)`,
  });
  const dir = fresh("files");
  for (const [name, content] of Object.entries(files)) writeFileSync(join(dir, name), content);
  const r = spawnSync("/bin/bash", [SCRIPT, platform, dir], {
    encoding: "utf8",
    env: {
      PATH: fakes.path(),
      GITHUB_REF_NAME: "v0.1.0-rc.1",
      FAKE_RELEASE_DIR: release,
      ...env,
    },
  });
  const asset = (name) => readFileSync(join(release, name), "utf8");
  const gh = fakes.calls().filter((c) => c.tool === "gh");
  const uploads = gh
    .filter((c) => c.argv[1] === "upload")
    .map((c) =>
      c.argv
        .slice(3)
        .filter((a) => !a.startsWith("--"))
        .map((f) => f.split("/").at(-1))
        .sort(),
    );
  const node = fakes.calls().filter((c) => c.tool === "node");
  return { ...r, dir, release, asset, gh, uploads, node };
}

describe("attach-release.sh", () => {
  test("the files and their SHA256SUMS-macos.txt, which lists exactly them, are uploaded with --clobber", () => {
    const r = attach("macos", { [PACKED]: "packed-1", ".hidden": "not shipped" });
    assert.equal(r.status, 0, r.stdout + r.stderr);
    assert.equal(r.gh.length, 2);
    assert.deepEqual(r.gh[0].argv.slice(0, 3), ["release", "view", "v0.1.0-rc.1"]);
    assert.deepEqual(r.gh[1].argv.slice(0, 3), ["release", "upload", "v0.1.0-rc.1"]);
    assert.ok(r.gh[1].argv.includes("--clobber"));
    assert.deepEqual(readdirSync(r.release).sort(), [PACKED, "SHA256SUMS-macos.txt"].sort());
    assert.equal(r.asset("SHA256SUMS-macos.txt"), `${sha256("packed-1")}  ${PACKED}\n`);
    assert.match(r.stdout, new RegExp(`${sha256("packed-1")} {2}${PACKED.replace(/\./g, "\\.")}`));
  });

  test("a re-run replaces what an earlier run attached, its sums included", () => {
    const r = attach(
      "macos",
      { [PACKED]: "packed-2" },
      { [PACKED]: "packed-1", "SHA256SUMS-macos.txt": "old" },
    );
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.asset(PACKED), "packed-2");
    assert.equal(r.asset("SHA256SUMS-macos.txt"), `${sha256("packed-2")}  ${PACKED}\n`);
  });

  test("a sums file left in the folder is written again, never listed in itself", () => {
    const r = attach("macos", { [PACKED]: "packed-1", "SHA256SUMS-macos.txt": "stale" });
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.asset("SHA256SUMS-macos.txt"), `${sha256("packed-1")}  ${PACKED}\n`);
  });

  test("a file whose name holds a space is listed and uploaded", () => {
    const name = "Salon Exemple_0.1.0_universal.dmg";
    const r = attach("macos", { [name]: "packed" });
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.asset("SHA256SUMS-macos.txt"), `${sha256("packed")}  ${name}\n`);
    assert.equal(r.asset(name), "packed");
  });

  test("another platform, a folder that is not one, or an empty folder is refused, nothing uploaded", () => {
    for (const platform of ["linux", "windows", ""]) {
      const r = attach(platform, { [PACKED]: "packed" });
      assert.equal(r.status, 1, platform);
      assert.match(r.stdout, /::error::attach-release: usage: attach-release\.sh macos <dir>/);
      assert.equal(r.gh.length, 0);
    }
    const missing = spawnSync("/bin/bash", [SCRIPT, "macos", join(tmp, "nowhere")], {
      encoding: "utf8",
      env: { PATH: "/usr/bin:/bin", GITHUB_REF_NAME: "v0.1.0" },
    });
    assert.equal(missing.status, 1);
    const empty = attach("macos", {});
    assert.equal(empty.status, 1);
    assert.match(empty.stdout, /::error::attach-release: no file to attach/);
    assert.equal(empty.gh.length, 0);
  });

  test("before the feed serves it: the DMG, the archive and its .sig uploaded, all in the sums, nothing verified", () => {
    const r = attach("macos", MAC);
    assert.equal(r.status, 0, r.stderr);
    assert.deepEqual(r.uploads, [[...Object.keys(MAC), "SHA256SUMS-macos.txt"].sort()]);
    assert.equal(
      r.asset("SHA256SUMS-macos.txt"),
      `${sha256("archive-1")}  Salon.app.tar.gz\n${sha256("sig-1")}  Salon.app.tar.gz.sig\n${sha256("dmg-1")}  Salon_0.1.0-rc.1_universal.dmg\n`,
    );
    assert.deepEqual(r.node, []);
  });

  const rerun = Object.fromEntries(Object.entries(MAC).map(([k, v]) => [k, v.replace("-1", "-2")]));
  for (const feed of ["platform-darwin-aarch64.json", "platform-darwin-x86_64.json"]) {
    test(`once ${feed} is published: a re-run keeps the archive and .sig the feed serves, replaces the DMG`, () => {
      const r = attach("macos", rerun, { ...MAC, [feed]: "{}" });
      assert.equal(r.status, 0, r.stdout + r.stderr);
      assert.equal(r.asset("Salon.app.tar.gz"), "archive-1");
      assert.equal(r.asset("Salon.app.tar.gz.sig"), "sig-1");
      assert.equal(r.asset("Salon_0.1.0-rc.1_universal.dmg"), "dmg-2");
      assert.deepEqual(r.uploads, [["SHA256SUMS-macos.txt", "Salon_0.1.0-rc.1_universal.dmg"]]);
      const sums = r.asset("SHA256SUMS-macos.txt");
      assert.match(sums, new RegExp(`${sha256("archive-1")}  Salon\\.app\\.tar\\.gz\n`));
      assert.match(sums, new RegExp(`${sha256("sig-1")}  Salon\\.app\\.tar\\.gz\\.sig\n`));
      assert.match(
        r.stdout,
        /::notice::Salon\.app\.tar\.gz: the feed already serves the published one/,
      );
      assert.equal(r.node.length, 1);
      assert.equal(r.node[0].argv[1], "verify");
      assert.match(r.node[0].argv[0], /scripts\/minisign\.mjs$/);
    });
  }

  test("once the feed serves it, a run without the updater set still keeps the published archive in the sums", () => {
    const r = attach(
      "macos",
      { "Salon_0.1.0-rc.1_universal.dmg": "dmg-2" },
      { ...MAC, "platform-darwin-aarch64.json": "{}" },
    );
    assert.equal(r.status, 0, r.stderr);
    assert.match(r.asset("SHA256SUMS-macos.txt"), /Salon\.app\.tar\.gz\n/);
    assert.equal(r.asset("Salon.app.tar.gz"), "archive-1");
  });

  test("the published pair must verify, and must be there: otherwise nothing is uploaded", () => {
    const bad = attach(
      "macos",
      MAC,
      { ...MAC, "platform-darwin-aarch64.json": "{}" },
      {
        FAKE_VERIFY: "fail",
      },
    );
    assert.equal(bad.status, 1);
    assert.match(
      bad.stdout,
      /::error::attach-release: the published Salon\.app\.tar\.gz does not match its published signature/,
    );
    assert.deepEqual(bad.uploads, []);
    const { "Salon.app.tar.gz.sig": _, ...noSig } = MAC;
    const gone = attach("macos", MAC, { ...noSig, "platform-darwin-x86_64.json": "{}" });
    assert.equal(gone.status, 1);
    assert.match(
      gone.stdout,
      /platform-darwin-x86_64\.json is published but its \.app\.tar\.gz or its \.sig/,
    );
    assert.deepEqual(gone.uploads, []);
    const two = attach("macos", { ...MAC, "Other.app.tar.gz": "x" });
    assert.equal(two.status, 1);
    assert.match(two.stdout, /more than one \.app\.tar\.gz/);
    assert.deepEqual(two.gh, []);
  });

  test("the whole re-run: attach, the feed published, the signing job run again, attach again: the feed's archive and signature unchanged", () => {
    const release = fresh("release");
    assert.equal(attach("macos", MAC, {}, {}, release).status, 0);
    writeFileSync(
      join(release, "platform-darwin-aarch64.json"),
      JSON.stringify({ signature: readFileSync(join(release, "Salon.app.tar.gz.sig"), "utf8") }),
    );
    const again = attach("macos", rerun, {}, {}, release);
    assert.equal(again.status, 0, again.stderr);
    assert.equal(again.asset("Salon.app.tar.gz"), "archive-1");
    assert.equal(again.asset("Salon.app.tar.gz.sig"), "sig-1");
    assert.equal(again.asset("Salon_0.1.0-rc.1_universal.dmg"), "dmg-2");
    assert.deepEqual(
      readdirSync(release).sort(),
      [...Object.keys(MAC), "SHA256SUMS-macos.txt", "platform-darwin-aarch64.json"].sort(),
    );
  });
});
