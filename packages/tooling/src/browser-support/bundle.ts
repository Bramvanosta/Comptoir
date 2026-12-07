import "./quiet-browserslist.ts";
import { readFileSync } from "node:fs";
import { readdir, readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import fastGlob from "fast-glob";
import { CheckFault } from "../architecture/fault.ts";
import { findUnsupported, formatFinding } from "./stylesheets.ts";
import { targetBrowsersOf, targetQuery } from "./target.ts";

const SCRIPT = /\.m?js$/;
const STYLESHEET = /\.css$/;
const PAGE = /\.html?$/;
// The opening tag of a script or a style block, its attributes after its name.
const INLINE_BLOCK = /<(script|style)\b([^>]*)>/gi;
const SOURCE_ATTRIBUTE = /\ssrc\s*=/i;
// A script of type module, which the WebKit of macOS High Sierra does not load from the `tauri://`
// scheme of the desktop application.
const MODULE_TYPE = /\stype\s*=\s*["']?module\b/i;

/**
 * The installations at the top of a script that `es-check` does not credit, by the feature each
 * gives: it refuses an installation on `Array.prototype` whenever a call of it is on a value it
 * cannot tell is an array, which is most of them. A script that holds the installation has the
 * feature (apps/web/polyfills.js).
 */
const INSTALLED_UNREAD: ReadonlyMap<string, string> = new Map([
  ["ArrayFlat", 'Object.defineProperty(Array.prototype, "flat",'],
  ["ArrayFlatMap", 'Object.defineProperty(Array.prototype, "flatMap",'],
]);

/** What `es-check` says of one file, as its programmatic API gives it. */
type EsCheckError = {
  readonly file: string;
  readonly err: {
    readonly message: string;
    /** The features the target lacks, when that is what it found. */
    readonly features?: readonly string[];
    /** By feature, each browser of the target that lacks it and the version that added it. */
    readonly browserDetails?: Readonly<
      Record<string, readonly { name: string; version: string; requiredVersion: string | false }[]>
    >;
  };
  /** The line of a file it could not parse. */
  readonly line?: number | null;
};

type EsCheck = {
  runChecks(configs: readonly object[]): { success: boolean; errors: readonly EsCheckError[] };
};

// es-check ships no types: its API is the one its README documents, typed here as it is used.
const esCheck: EsCheck = createRequire(import.meta.url)("es-check");

/** The files of a folder, by their path from it, with `/` between folders, in a fixed order. */
async function filesIn(root: string, folder: string): Promise<readonly string[]> {
  const entries = await readdir(join(root, folder), { recursive: true, withFileTypes: true }).catch(
    () => {
      throw new CheckFault(`${folder}: no bundle there: the build of the interface writes it`);
    },
  );
  return entries
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name).slice(join(root, folder).length + 1))
    .map((file) => file.split("\\").join("/"))
    .sort();
}

function requirementOf(browser: {
  name: string;
  version: string;
  requiredVersion: string | false;
}) {
  return browser.requiredVersion === false
    ? `${browser.name} ${browser.version} has none`
    : `${browser.name} ${browser.version} requires ${browser.requiredVersion}`;
}

/** One line per feature `es-check` found, or its message when it found none, as a parse error. */
function linesOf(error: EsCheckError, named: string): readonly string[] {
  const { features, browserDetails, message } = error.err;
  if (features === undefined || features.length === 0) {
    const at = typeof error.line === "number" ? `:${error.line}` : "";
    return [`${named}${at}: ${message}`];
  }
  return features.map((feature) => {
    const lacking = browserDetails?.[feature] ?? [];
    const why =
      lacking.length > 0 ? lacking.map(requirementOf).join(", ") : "newer than the target";
    return `${named}: browser support: ${feature} (${why})`;
  });
}

/** What `es-check` says of a file, without the features the file installs itself (`INSTALLED_UNREAD`). */
function withoutInstalled(error: EsCheckError): EsCheckError {
  const { features } = error.err;
  if (features === undefined || features.length === 0) {
    return error;
  }
  const text = readFileSync(error.file, "utf8");
  const kept = features.filter((feature) => {
    const installation = INSTALLED_UNREAD.get(feature);
    return installation === undefined || !text.includes(installation);
  });
  return { ...error, err: { ...error.err, features: kept } };
}

/** What `es-check` refuses in the JavaScript of the bundle, against the browserslist `query`. */
function checkScripts(root: string, folder: string, files: readonly string[], query: string) {
  if (files.length === 0) {
    return [];
  }
  const { errors } = esCheck.runChecks([
    {
      checkBrowser: true,
      browserslistQuery: query,
      checkFeatures: true,
      // What the build writes at the top of the script where the target lacks it
      // (apps/web/polyfills.js) is not a lack.
      checkForPolyfills: true,
      module: true,
      cache: false,
      // es-check reads each path as a pattern of fast-glob: escaped, a folder named with `(` or
      // `[` is the folder, not a pattern that matches nothing.
      files: files.map((file) => fastGlob.escapePath(join(root, folder, file))),
    },
  ]);
  const prefix = join(root, folder);
  return errors.flatMap((error) => {
    const file = error.file.startsWith(prefix) ? error.file.slice(prefix.length + 1) : error.file;
    const left = withoutInstalled(error);
    const isAllInstalled = left.err.features?.length === 0 && error.err.features?.length !== 0;
    return isAllInstalled ? [] : linesOf(left, `${folder}/${file}`);
  });
}

/** What the check of the stylesheets refuses in the CSS of the bundle. */
async function checkStylesheets(
  root: string,
  folder: string,
  files: readonly string[],
  query: string,
): Promise<readonly string[]> {
  const texts = await Promise.all(files.map((file) => readFile(join(root, folder, file), "utf8")));
  const stylesheets = new Map(
    files.map((file, index) => [`${folder}/${file}`, texts[index] ?? ""]),
  );
  return findUnsupported(stylesheets, targetBrowsersOf(query)).map(formatFinding);
}

/** The line, in `text`, of the character at `at`. */
const lineAt = (text: string, at: number) => text.slice(0, at).split("\n").length;

/**
 * The script and style blocks a page of the bundle writes inline, which neither `es-check` nor the
 * check of the stylesheets reads: a finding each, by its line. A script that names its file
 * (`src`) is a file of the bundle, read as one. Then each script of type module, which the WebKit
 * of High Sierra refuses from the desktop application.
 */
async function checkPages(
  root: string,
  folder: string,
  files: readonly string[],
): Promise<readonly string[]> {
  const texts = await Promise.all(files.map((file) => readFile(join(root, folder, file), "utf8")));
  return files.flatMap((file, index) => {
    const text = texts[index] ?? "";
    const blocks = [...text.matchAll(INLINE_BLOCK)];
    const inline = blocks
      .filter(([, tag = "", attributes = ""]) =>
        tag.toLowerCase() === "style" ? true : !SOURCE_ATTRIBUTE.test(attributes),
      )
      .map(
        ({ 1: tag = "", index: at = 0 }) =>
          `${folder}/${file}:${lineAt(text, at)}: browser support: inline ${tag.toLowerCase()}, which the check of the bundle does not read: the build writes it to a file`,
      );
    const modules = blocks
      .filter(
        ([, tag = "", attributes = ""]) =>
          tag.toLowerCase() === "script" && MODULE_TYPE.test(attributes),
      )
      .map(
        ({ index: at = 0 }) =>
          `${folder}/${file}:${lineAt(text, at)}: browser support: a module, which Safari 13.1 does not load from the tauri:// scheme of the desktop application: the build writes a classic script (apps/web/classic-script.ts)`,
      );
    return [...inline, ...modules];
  });
}

/**
 * What the check refuses in the built interface, the folder `bundle` of the repository at `root`,
 * against the target of its root `package.json`: the JavaScript `es-check` finds newer than it,
 * one line per file and feature, then the CSS the check of the stylesheets refuses, one line per
 * finding, then each script or style a page writes inline. None when it passes.
 */
export async function checkBundle(root: string, bundle: string): Promise<readonly string[]> {
  let query: string;
  try {
    query = targetQuery(root);
  } catch (error) {
    throw new CheckFault(error instanceof Error ? error.message : String(error));
  }
  const files = await filesIn(root, bundle);
  const scripts = files.filter((file) => SCRIPT.test(file));
  const stylesheets = files.filter((file) => STYLESHEET.test(file));
  return [
    ...checkScripts(root, bundle, scripts, query),
    ...(await checkStylesheets(root, bundle, stylesheets, query)),
    ...(await checkPages(
      root,
      bundle,
      files.filter((file) => PAGE.test(file)),
    )),
  ];
}
