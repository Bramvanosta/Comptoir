#!/usr/bin/env node
// The release: the App Store Connect key written as the `.p8` notarytool reads, from the secret
// APPLE_API_KEY_P8, whatever form it was pasted in.
//
//   APPLE_API_KEY_P8=<the key> node scripts/apple-api-key.mjs <file>
//
// release.yml's job `sign-macos` runs it in the step "Signing material", the key in that step's
// environment alone and never on a command line: its imports are Node.js built-ins, nothing else
// (release-workflow.test.mjs walks them). A key pasted from a password manager may come with
// surrounding quotes or spaces, literal `\n` for its newlines, CRLF, its lines run together, or its
// base64 body alone; each is written back as a PKCS#8 PEM, the body wrapped at 64 columns between
// its BEGIN and END lines, then read with `crypto.createPrivateKey` and refused unless it is an EC
// key on P-256, the kind App Store Connect makes. The file is 0600. A refusal is one line that
// names what is wrong and never any part of the value.
import { createPrivateKey } from "node:crypto";
import { closeSync, fchmodSync, openSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const VARIABLE = "APPLE_API_KEY_P8";
const BEGIN = "-----BEGIN PRIVATE KEY-----";
const END = "-----END PRIVATE KEY-----";

export class ApiKeyError extends Error {}

/** The key as a clean PKCS#8 PEM, or an ApiKeyError that names what is wrong. */
export function normalizeApiKey(raw) {
  let s = (raw ?? "").trim();
  while (s.length >= 2 && (s[0] === '"' || s[0] === "'") && s.at(-1) === s[0])
    s = s.slice(1, -1).trim();
  if (!s) throw new ApiKeyError(`${VARIABLE} is empty`);
  s = s.replace(/\\r\\n|\\n|\\r/g, "\n").replace(/\r\n?/g, "\n");
  s = s.split(BEGIN).join("\n").split(END).join("\n");
  if (/-----(?:BEGIN|END)\b/.test(s))
    throw new ApiKeyError(`${VARIABLE} holds a PEM block other than PRIVATE KEY (PKCS#8)`);
  const body = s.replace(/\s+/g, "");
  if (!body || body.length % 4 !== 0 || !/^[A-Za-z0-9+/]+={0,2}$/.test(body))
    throw new ApiKeyError(`${VARIABLE} has no PRIVATE KEY header and no valid base64 body`);
  const pem = `${BEGIN}\n${body.match(/.{1,64}/g).join("\n")}\n${END}\n`;
  let key;
  try {
    key = createPrivateKey({ key: pem, format: "pem" });
  } catch {
    throw new ApiKeyError(`${VARIABLE} is not a readable PKCS#8 private key`);
  }
  if (key.asymmetricKeyType !== "ec" || key.asymmetricKeyDetails?.namedCurve !== "prime256v1")
    throw new ApiKeyError(`${VARIABLE} is not an EC P-256 key, the kind App Store Connect makes`);
  return pem;
}

/** The key of `env` normalized and written to `file`, made 0600 before the key is in it. */
export function writeApiKey(file, env = process.env) {
  const pem = normalizeApiKey(env[VARIABLE]);
  const fd = openSync(file, "w", 0o600);
  try {
    fchmodSync(fd, 0o600);
    writeFileSync(fd, pem);
  } finally {
    closeSync(fd);
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  try {
    const args = process.argv.slice(2);
    if (args.length !== 1 || !args[0] || args[0].startsWith("-"))
      throw new ApiKeyError(
        `it takes one argument, the file to write; the key comes in ${VARIABLE}`,
      );
    writeApiKey(args[0]);
  } catch (e) {
    // Never the stack nor a crypto error's text: only what this script says, or a file error's code.
    console.error(
      `apple-api-key: ${e instanceof ApiKeyError ? e.message : `cannot write the key file (${e?.code ?? "error"})`}`,
    );
    process.exit(1);
  }
}
