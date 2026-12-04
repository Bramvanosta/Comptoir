#!/usr/bin/env node
// The release: what the `release` environment holds, before anything is built, after Ranch's.
// Each set of secrets is all or nothing: none and the release is made without it, which a warning
// says; all and it is used; some and the run fails here, naming what is missing, rather than in a
// later job.
//
//   node scripts/release-preflight.mjs --output "$GITHUB_OUTPUT"
//
// The job `release` of release.yml runs it with each secret's presence only
// (`HAS_<NAME>: ${{ secrets.<NAME> != '' }}`), never a value. It writes `signed=true|false` (the
// Apple set) and `updates=on|off` (the updater set, CPT-18.7) for the jobs after it. Node.js
// built-ins only: the release job installs nothing.
import { appendFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const SETS = {
  apple: {
    what: "the Developer ID signature and the notarization of the macOS application",
    without:
      "the macOS application is not signed with a Developer ID nor notarized: Gatekeeper refuses it once downloaded",
    names: [
      "APPLE_CERTIFICATE",
      "APPLE_CERTIFICATE_PASSWORD",
      "APPLE_SIGNING_IDENTITY",
      "APPLE_TEAM_ID",
      "APPLE_API_KEY",
      "APPLE_API_ISSUER",
      "APPLE_API_KEY_P8",
    ],
    output: ["signed", "true", "false"],
  },
  updater: {
    what: "the signature of the update archive and the update feed",
    without: "no update archive is made or signed and no update is published",
    names: ["TAURI_SIGNING_PRIVATE_KEY", "TAURI_SIGNING_PRIVATE_KEY_PASSWORD"],
    output: ["updates", "on", "off"],
  },
};

/** `{ outputs, warnings, errors }` of the presences in `env` (`HAS_<NAME>` = "true" or "false"). */
export function preflight(env) {
  const outputs = {};
  const warnings = [];
  const errors = [];
  for (const set of Object.values(SETS)) {
    const missing = set.names.filter((name) => env[`HAS_${name}`] !== "true");
    const [key, on, off] = set.output;
    if (missing.length === 0) outputs[key] = on;
    else if (missing.length === set.names.length) {
      outputs[key] = off;
      warnings.push(`No ${set.names.join(", ")}: ${set.without}`);
    } else {
      errors.push(
        `${set.what} needs all of ${set.names.join(", ")}, or none: missing ${missing.join(", ")}`,
      );
    }
  }
  return { outputs, warnings, errors };
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const at = process.argv.indexOf("--output");
  const file = at > 0 ? process.argv[at + 1] : undefined;
  if (!file) {
    console.error("usage: release-preflight.mjs --output <file>");
    process.exit(1);
  }
  const { outputs, warnings, errors } = preflight(process.env);
  for (const warning of warnings) console.log(`::warning::${warning}`);
  for (const error of errors) console.log(`::error::${error}`);
  if (errors.length > 0) process.exit(1);
  const lines = Object.entries(outputs).map(([key, value]) => `${key}=${value}\n`);
  appendFileSync(file, lines.join(""));
  process.stdout.write(lines.join(""));
}
