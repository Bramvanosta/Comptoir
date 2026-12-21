#!/usr/bin/env node
// comptoir.mcpb, the Desktop Extension Claude Desktop installs the application's local MCP server
// from (CPT-31; docs/decisions.md, "The assistant installed from Settings").
//
//   node scripts/pack-mcpb.mjs [<output>]    default: src-tauri/target/mcpb/comptoir.mcpb
//
// From the root of the repository. The bundle holds three files: the manifest of
// src-tauri/mcpb/manifest.json with the version of package.json (which scripts/set-version.mjs
// writes for a release) and, as the name Claude shows, the `productName` of tauri.conf.json; the
// launcher plugin/bin/comptoir-mcp as server/comptoir-mcp, which starts the server inside the
// installed application; and the icon of the application. The manifest is validated, then the
// folder packed, by the MCPB command line (@anthropic-ai/mcpb). It prints nothing when the bundle
// is made; otherwise what failed, and exits 1. Tauri's `beforeBuildCommand` runs it; the bundle
// joins the application's Resources through src-tauri/tauri.bundle.conf.json.
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const output = process.argv[2] ?? "src-tauri/target/mcpb/comptoir.mcpb";
const staged = join(dirname(output), "bundle");

const fail = (message) => {
  console.error(`pack-mcpb: ${message}`);
  process.exit(1);
};

const readJson = (path) => {
  try {
    return JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    return fail(`${path} cannot be read: ${error.message}; run from the root of the repository`);
  }
};

const { version } = readJson("package.json");
const { productName } = readJson("src-tauri/tauri.conf.json");
const manifest = {
  ...readJson("src-tauri/mcpb/manifest.json"),
  display_name: productName,
  version,
};

rmSync(staged, { recursive: true, force: true });
mkdirSync(join(staged, "server"), { recursive: true });
writeFileSync(join(staged, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
copyFileSync("plugin/bin/comptoir-mcp", join(staged, "server/comptoir-mcp"));
chmodSync(join(staged, "server/comptoir-mcp"), 0o755);
copyFileSync("src-tauri/icons/icon.png", join(staged, "icon.png"));

// The command pnpm links for the development dependency.
const mcpb = (...args) => {
  const run = spawnSync("node_modules/.bin/mcpb", args, { encoding: "utf8" });
  if (run.status !== 0) {
    fail(`mcpb ${args[0]} failed: ${run.error?.message ?? ""}\n${run.stdout}${run.stderr}`);
  }
};
mcpb("validate", join(staged, "manifest.json"));
rmSync(output, { force: true });
mcpb("pack", staged, output);
