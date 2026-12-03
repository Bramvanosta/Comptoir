// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/attach-release.sh against a `gh` whose release is a folder: never the real GitHub.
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

// An example of a packed application, fictional.
const PACKED = "Salon_0.1.0-rc.1_universal.app.tar.gz";

/** A release (a folder) holding `assets`, and the script run on a folder holding `files`. */
function attach(platform, files, assets = {}) {
  const release = fresh("release");
  for (const [name, content] of Object.entries(assets)) writeFileSync(join(release, name), content);
  const fakes = fakeBin(fresh("fakes"), {
    gh: `
if (argv[1] === "upload") for (const f of argv.slice(3).filter((a) => !a.startsWith("--"))) fs.copyFileSync(f, path.join(env.FAKE_RELEASE_DIR, path.basename(f)))`,
  });
  const dir = fresh("files");
  for (const [name, content] of Object.entries(files)) writeFileSync(join(dir, name), content);
  const r = spawnSync("/bin/bash", [SCRIPT, platform, dir], {
    encoding: "utf8",
    env: { PATH: fakes.path(), GITHUB_REF_NAME: "v0.1.0-rc.1", FAKE_RELEASE_DIR: release },
  });
  const asset = (name) => readFileSync(join(release, name), "utf8");
  return { ...r, dir, release, asset, gh: fakes.calls().filter((c) => c.tool === "gh") };
}

describe("attach-release.sh", () => {
  test("the files and their SHA256SUMS-macos.txt, which lists exactly them, are uploaded with --clobber", () => {
    const r = attach("macos", { [PACKED]: "packed-1", ".hidden": "not shipped" });
    assert.equal(r.status, 0, r.stdout + r.stderr);
    assert.equal(r.gh.length, 1);
    assert.deepEqual(r.gh[0].argv.slice(0, 3), ["release", "upload", "v0.1.0-rc.1"]);
    assert.ok(r.gh[0].argv.includes("--clobber"));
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
    const name = "Salon Exemple_0.1.0_universal.app.tar.gz";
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
});
