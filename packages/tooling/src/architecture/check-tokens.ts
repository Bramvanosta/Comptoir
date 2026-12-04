import { readdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { findUndeclaredProperties } from "./declared-properties.ts";
import { CheckFault } from "./fault.ts";
import {
  ARCHIVED_MOCKUPS,
  judgeMockup,
  lackOf,
  MOCKUPS_FOLDER,
  withTokens,
} from "./mockup-tokens.ts";
import { BUILD_OUTPUT, INSTALLED_PACKAGES, listWorkspaceFiles } from "./source-files.ts";
import { PRUNE_TOKENS_SOURCE, readPruneTokens, tokensCss } from "./prune-tokens.ts";
import { type Finding, findLiterals, TOKENS_FILE } from "./tokens-only.ts";

const STYLESHEET = /\.css$/;
// What a build would take as a stylesheet, some with no dependency to add, and the check would not read.
const UNREAD_STYLESHEET = /\.(?:pcss|postcss|scss|sass|less|styl|stylus)$/;
const MOCKUP = /\.html$/;
// A test reads a token, which declares nothing.
const SCRIPT = /(?<!\.test)\.tsx?$/;

async function readEach(root: string, files: readonly string[]): Promise<Map<string, string>> {
  const texts = await Promise.all(files.map((file) => readFile(join(root, file), "utf8")));
  return new Map(files.map((file, index) => [file, texts[index] ?? ""]));
}

/** The mockups that carry the tokens, by their path from the root, with their text. */
async function readMockups(root: string): Promise<Map<string, string>> {
  const names = await readdir(join(root, MOCKUPS_FOLDER)).catch(() => []);
  const mockups = names.filter((name) => MOCKUP.test(name) && !ARCHIVED_MOCKUPS.includes(name));
  return readEach(
    root,
    mockups.sort().map((name) => `${MOCKUPS_FOLDER}/${name}`),
  );
}

async function readTokens(root: string): Promise<string> {
  return readFile(join(root, TOKENS_FILE), "utf8").catch(() => {
    throw new CheckFault(`${TOKENS_FILE}: this file is missing, and the mockups copy it`);
  });
}

function listStylesheets(root: string, named: RegExp): Promise<readonly string[]> {
  return listWorkspaceFiles(root, { named, outside: [INSTALLED_PACKAGES, BUILD_OUTPUT] });
}

async function findUnreadStylesheets(root: string): Promise<readonly Finding[]> {
  const unread = await listStylesheets(root, UNREAD_STYLESHEET);
  return unread.map((file) => ({
    file,
    line: 1,
    message:
      "this stylesheet is not a `.css` file: the stylesheets of the repository are `.css` files, so that the tokens check reads them",
  }));
}

async function findDifferingMockups(root: string): Promise<readonly Finding[]> {
  const mockups = await readMockups(root);
  if (mockups.size === 0) {
    return [];
  }
  const tokens = await readTokens(root);
  return [...mockups].flatMap(([file, html]) =>
    judgeMockup(html, tokens).map((refusal) => ({ file, ...refusal })),
  );
}

/** The tokens file when it is not what Prune A's tokens write. */
async function findStaleTokens(root: string): Promise<readonly Finding[]> {
  const tokens = await readPruneTokens(root);
  if (tokens === undefined || (await readTokens(root)) === tokensCss(tokens)) {
    return [];
  }
  return [
    {
      file: TOKENS_FILE,
      line: 1,
      message: `this file is not what ${PRUNE_TOKENS_SOURCE} writes: run \`pnpm tokens:write\``,
    },
  ];
}

/**
 * Every stylesheet of the repository at `root` that is not a `.css` file, every literal colour,
 * font or radius of a stylesheet other than the tokens, every custom property read and declared
 * nowhere, the tokens file when Prune A's tokens write another, and every mockup whose copy of
 * the tokens differs from them.
 */
export async function checkTokens(root: string): Promise<readonly Finding[]> {
  const unread = await findUnreadStylesheets(root);
  const stylesheets = await readEach(root, await listStylesheets(root, STYLESHEET));
  const scripts = await readEach(root, await listStylesheets(root, SCRIPT));
  const literals = findLiterals(stylesheets);
  const undeclared = findUndeclaredProperties(stylesheets, scripts);
  return [
    ...unread,
    ...literals,
    ...undeclared,
    ...(await findStaleTokens(root)),
    ...(await findDifferingMockups(root)),
  ];
}

/** Writes the tokens file from Prune A's tokens. */
export async function writeTokens(root: string): Promise<void> {
  const tokens = await readPruneTokens(root);
  if (tokens === undefined) {
    throw new CheckFault(
      `${PRUNE_TOKENS_SOURCE}: this file is missing, and the tokens are written from it`,
    );
  }
  await writeFile(join(root, TOKENS_FILE), tokensCss(tokens));
}

/**
 * Writes the tokens into every mockup, and changes nothing else; a `CheckFault` naming, one per
 * line, the mockups that lack a comment of the block the tokens are written in.
 */
export async function writeTokensToMockups(root: string): Promise<void> {
  const tokens = await readTokens(root);
  const unwritable: string[] = [];
  for (const [file, html] of await readMockups(root)) {
    const lack = lackOf(html);
    const written = withTokens(html, tokens) ?? html;
    if (lack !== undefined) {
      unwritable.push(`${file}: the tokens cannot be written in this mockup: it lacks ${lack}`);
    } else if (written !== html) {
      await writeFile(join(root, file), written);
    }
  }
  if (unwritable.length > 0) {
    throw new CheckFault(unwritable.join("\n"));
  }
}

/** One line of the check's output: `<file>:<line>: tokens: <message>`. */
export function formatFinding(finding: Finding): string {
  return `${finding.file}:${finding.line}: tokens: ${finding.message}`;
}
