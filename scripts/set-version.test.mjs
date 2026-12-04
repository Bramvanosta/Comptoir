// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/set-version.mjs run in a copy of the files it writes: a fictional application's, and the
// repository's own, so that a change of their layout fails here rather than on a tag.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, describe, test } from "node:test";

const REPO = join(import.meta.dirname, "..");
const SCRIPT = join(import.meta.dirname, "set-version.mjs");
const FILES = [
  "package.json",
  "src-tauri/tauri.conf.json",
  "src-tauri/Cargo.toml",
  "src-tauri/Cargo.lock",
];
const tmp = mkdtempSync(join(tmpdir(), "set-version-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
let n = 0;

// An example of an application, fictional: its crate is `salon`, another crate depends on it.
const EXAMPLE = {
  "package.json": `{\n  "name": "salon",\n  "version": "0.0.0",\n  "engines": {\n    "node": ">=26"\n  }\n}\n`,
  "src-tauri/tauri.conf.json": `{\n  "productName": "Salon Exemple",\n  "mainBinaryName": "salon",\n  "version": "0.0.0",\n  "plugins": {\n    "example": { "version": "1.0.0" },\n    "updater": {\n      "endpoints": ["https://example.com/salon/releases/download/update-feed/latest.json"]\n    }\n  }\n}\n`,
  "src-tauri/Cargo.toml": `[package]\nname = "salon"\nversion = "0.0.0"\nedition.workspace = true\n\n[workspace.package]\nversion = "9.9.9"\n\n[dependencies]\nserde = { version = "1" }\n`,
  "src-tauri/Cargo.lock": `version = 4\n\n[[package]]\nname = "salon"\nversion = "0.0.0"\n\n[[package]]\nname = "salon-kernel"\nversion = "0.0.0"\ndependencies = [\n "salon",\n]\n`,
};

/** A folder holding `files`, and set-version.mjs run in it with `tag`. */
function run(tag, files = EXAMPLE) {
  const root = join(tmp, `repo-${n++}`);
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  const r = spawnSync(process.execPath, [SCRIPT, tag], { cwd: root, encoding: "utf8" });
  const read = (path) => readFileSync(join(root, path), "utf8");
  return { ...r, root, read };
}

describe("set-version.mjs", () => {
  test("AC4: a pre-release tag is written in the four files, said a pre-release, its feed rc.json", () => {
    const r = run("v0.1.0-rc.1");
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.stdout, "version=0.1.0-rc.1\nprerelease=true\nproduct=Salon Exemple\n");
    assert.equal(JSON.parse(r.read("package.json")).version, "0.1.0-rc.1");
    assert.equal(JSON.parse(r.read("package.json")).engines.node, ">=26");
    const configuration = JSON.parse(r.read("src-tauri/tauri.conf.json"));
    assert.equal(configuration.version, "0.1.0-rc.1");
    assert.equal(configuration.plugins.example.version, "1.0.0");
    assert.deepEqual(configuration.plugins.updater.endpoints, [
      "https://example.com/salon/releases/download/update-feed/rc.json",
    ]);
    assert.match(
      r.read("src-tauri/Cargo.toml"),
      /^\[package\]\nname = "salon"\nversion = "0\.1\.0-rc\.1"\n/,
    );
    assert.match(r.read("src-tauri/Cargo.toml"), /\[workspace\.package\]\nversion = "9\.9\.9"/);
    assert.match(r.read("src-tauri/Cargo.toml"), /serde = \{ version = "1" \}/);
    assert.match(r.read("src-tauri/Cargo.lock"), /name = "salon"\nversion = "0\.1\.0-rc\.1"\n/);
    assert.match(r.read("src-tauri/Cargo.lock"), /name = "salon-kernel"\nversion = "0\.0\.0"\n/);
  });

  test("AC4: a stable tag is written, said no pre-release, its feed left at latest.json", () => {
    const r = run("v1.2.3");
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.stdout, "version=1.2.3\nprerelease=false\nproduct=Salon Exemple\n");
    const configuration = JSON.parse(r.read("src-tauri/tauri.conf.json"));
    assert.equal(configuration.version, "1.2.3");
    assert.deepEqual(configuration.plugins.updater.endpoints, [
      "https://example.com/salon/releases/download/update-feed/latest.json",
    ]);
  });

  test("AC4: a pre-release without the stable endpoint once stops before anything is written", () => {
    const conf = EXAMPLE["src-tauri/tauri.conf.json"];
    const latest = "/releases/download/update-feed/latest.json";
    for (const [text, said] of [
      [
        conf.replace(latest, "/releases/download/update-feed/rc.json"),
        /does not hold the endpoint/,
      ],
      [
        conf.replace(latest, `${latest}", "https://example.org${latest}`),
        /does not hold the endpoint/,
      ],
      [
        conf
          .replace(latest, "/feed.json")
          .replace('"example": {', `"note": "${latest}", "example": {`),
        /is not one of plugins\.updater\.endpoints/,
      ],
    ]) {
      const r = run("v0.1.0-rc.1", { ...EXAMPLE, "src-tauri/tauri.conf.json": text });
      assert.equal(r.status, 1, text);
      assert.match(r.stderr, said);
      assert.equal(r.read("src-tauri/tauri.conf.json"), text);
      assert.equal(r.read("package.json"), EXAMPLE["package.json"]);
    }
    const stable = run("v0.1.0", {
      ...EXAMPLE,
      "src-tauri/tauri.conf.json": conf.replace(latest, "/releases/download/update-feed/rc.json"),
    });
    assert.equal(stable.status, 0, stable.stderr);
  });

  for (const tag of [
    "",
    "0.1.0",
    "v0.1",
    "v0.1.0.1",
    "v01.0.0",
    "v0.1.0-beta.1",
    "v0.1.0-rc",
    "v0.1.0-rc.0",
    "v0.1.0-rc.1+build",
    "v0.1.0\n",
    "main",
  ]) {
    test(`the tag ${JSON.stringify(tag)} is refused and nothing is written`, () => {
      const r = run(tag);
      assert.equal(r.status, 1);
      assert.match(r.stderr, /is not a version tag \(expected vX\.Y\.Z or vX\.Y\.Z-rc\.N\)/);
      for (const path of FILES) assert.equal(r.read(path), EXAMPLE[path], path);
    });
  }

  test("a file whose version is not found once stops before anything is written", () => {
    const r = run("v0.1.0", {
      ...EXAMPLE,
      "src-tauri/Cargo.lock": EXAMPLE["src-tauri/Cargo.lock"].replace(
        'name = "salon"\n',
        'name = "other"\n',
      ),
    });
    assert.equal(r.status, 1);
    assert.match(r.stderr, /src-tauri\/Cargo\.lock does not hold its version once/);
    assert.equal(r.read("package.json"), EXAMPLE["package.json"]);
  });

  test("the repository's own files take the version", () => {
    const root = join(tmp, `repo-${n++}`);
    for (const path of FILES) {
      mkdirSync(join(root, path, ".."), { recursive: true });
      cpSync(join(REPO, path), join(root, path));
    }
    const r = spawnSync(process.execPath, [SCRIPT, "v0.1.0-rc.1"], { cwd: root, encoding: "utf8" });
    assert.equal(r.status, 0, r.stderr);
    const product = JSON.parse(
      readFileSync(join(REPO, "src-tauri/tauri.conf.json"), "utf8"),
    ).productName;
    assert.equal(r.stdout, `version=0.1.0-rc.1\nprerelease=true\nproduct=${product}\n`);
    const crate = /^\[package\]\nname = "([^"]+)"/m.exec(
      readFileSync(join(REPO, "src-tauri/Cargo.toml"), "utf8"),
    )[1];
    for (const path of FILES) {
      const before = readFileSync(join(REPO, path), "utf8").split("\n");
      const now = readFileSync(join(root, path), "utf8").split("\n");
      const changed = now.filter((line, i) => line !== before[i]);
      if (path === "src-tauri/tauri.conf.json") {
        assert.equal(changed.length, 2, `${path}: ${changed}`);
        assert.match(changed[0], /0\.1\.0-rc\.1/, path);
        assert.equal(
          changed[1].trim(),
          `"https://github.com/Bramvanosta/${product}/releases/download/update-feed/rc.json"`,
        );
      } else {
        assert.equal(changed.length, 1, `${path}: ${changed}`);
        assert.match(changed[0], /0\.1\.0-rc\.1/, path);
      }
    }
    const stable = join(tmp, `repo-${n++}`);
    for (const path of FILES) {
      mkdirSync(join(stable, path, ".."), { recursive: true });
      cpSync(join(REPO, path), join(stable, path));
    }
    const s = spawnSync(process.execPath, [SCRIPT, "v0.1.0"], { cwd: stable, encoding: "utf8" });
    assert.equal(s.status, 0, s.stderr);
    assert.deepEqual(
      JSON.parse(readFileSync(join(stable, "src-tauri/tauri.conf.json"), "utf8")).plugins.updater
        .endpoints,
      [`https://github.com/Bramvanosta/${product}/releases/download/update-feed/latest.json`],
    );
    assert.match(
      readFileSync(join(root, "src-tauri/Cargo.lock"), "utf8"),
      new RegExp(`name = "${crate}"\\nversion = "0\\.1\\.0-rc\\.1"\\n`),
    );
  });
});
