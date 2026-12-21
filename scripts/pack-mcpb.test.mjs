// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/pack-mcpb.mjs run from the repository into a folder of its own, the bundle it makes read
// back by the MCPB command line, and the launcher it carries run as Claude Desktop starts it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

const REPO = join(import.meta.dirname, "..");
const tmp = mkdtempSync(join(tmpdir(), "pack-mcpb-"));
after(() => rmSync(tmp, { recursive: true, force: true }));

const bundle = join(tmp, "out", "comptoir.mcpb");
const unpacked = join(tmp, "unpacked");
const packed = spawnSync(process.execPath, [join(REPO, "scripts/pack-mcpb.mjs"), bundle], {
  cwd: REPO,
  encoding: "utf8",
});
const unpacking = spawnSync(join(REPO, "node_modules/.bin/mcpb"), ["unpack", bundle, unpacked], {
  encoding: "utf8",
});
const manifest = () => JSON.parse(readFileSync(join(unpacked, "manifest.json"), "utf8"));
const launcher = join(unpacked, "server/comptoir-mcp");
// The variable of the manifest Claude Desktop replaces by the folder of the extension.
const DIRNAME = `\${__dirname}`;

/** The launcher started as the manifest says Claude Desktop starts it, with `environment`. */
function start(environment) {
  const { command, args } = manifest().server.mcp_config;
  return spawnSync(
    command,
    args.map((arg) => arg.replace(DIRNAME, unpacked)),
    { encoding: "utf8", env: { ...process.env, ...environment } },
  );
}

test("the bundle is made silently and holds the manifest, the launcher and the icon", () => {
  assert.equal(packed.status, 0, packed.stderr);
  assert.equal(packed.stdout + packed.stderr, "");
  assert.equal(unpacking.status, 0, unpacking.stderr);
  assert.ok(statSync(join(unpacked, "icon.png")).isFile());
});

test("the manifest is the application's, at the version of package.json, a binary server for macOS", () => {
  const { version } = JSON.parse(readFileSync(join(REPO, "package.json"), "utf8"));
  const { productName } = JSON.parse(readFileSync(join(REPO, "src-tauri/tauri.conf.json"), "utf8"));
  const read = manifest();
  assert.equal(read.name, "comptoir");
  assert.equal(read.display_name, productName);
  assert.equal(read.version, version);
  assert.equal(read.icon, "icon.png");
  assert.deepEqual(read.compatibility.platforms, ["darwin"]);
  assert.deepEqual(read.server, {
    type: "binary",
    entry_point: "server/comptoir-mcp",
    mcp_config: { command: "/bin/sh", args: [`${DIRNAME}/server/comptoir-mcp`] },
  });
});

test("the launcher is the plugin's, executable", () => {
  assert.equal(
    readFileSync(launcher, "utf8"),
    readFileSync(join(REPO, "plugin/bin/comptoir-mcp"), "utf8"),
  );
  assert.equal(statSync(launcher).mode & 0o755, 0o755);
});

test("the launcher starts the server COMPTOIR_MCP names, on its own output", () => {
  // An example of a server: a script that says what it was started with.
  const server = join(tmp, "example-server");
  writeFileSync(server, '#!/bin/sh\necho "started with: $*"\n', { mode: 0o755 });

  const started = start({ COMPTOIR_MCP: server });

  assert.equal(started.status, 0, started.stderr);
  assert.equal(started.stdout, "started with: \n");
});

test("without a server, the launcher says on its error output where it looked, and stops", () => {
  const missing = join(tmp, "nowhere", "comptoir-mcp");

  const started = start({ COMPTOIR_MCP: missing });

  assert.equal(started.status, 1);
  assert.equal(started.stdout, "");
  assert.match(started.stderr, new RegExp(`no server at ${missing}\\. Install `));
});
