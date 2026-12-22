import "./quiet-browserslist.ts";
import { spawnSync } from "node:child_process";
import { readdir } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { findUnsupportedWebApis, WebApiReadingFault } from "@comptoir/web-api-support";
import { CheckFault } from "../architecture/fault.ts";
import { INTERFACE_FOLDERS } from "./showing-interface.ts";

/**
 * The TypeScript project of the production code of the interface, `apps/web` and `packages/ui`,
 * whose `lib`, `target` and `module` declare only what Safari 13.1 has: below it, down to the
 * target (Safari 11.1), the bundle is read by es-check, and apps/web/polyfills.js installs what is
 * called.
 */
export const SAFARI_PROJECT = "apps/web/tsconfig.safari.json";

/** A finding of the scripts: a feature of a file the target lacks, or one the interface may not use. */
export type ScriptFinding = {
  /** From the root of the repository. */
  readonly file: string;
  readonly line: number;
  /** What the tool says of it. */
  readonly message: string;
};

/**
 * The codes of the type check that say nothing of the browser: an import attribute (`with { type:
 * "json" }`) is read by Vite at the build, which writes the JSON into the bundle, and a `module`
 * below ES2022, there to refuse a top-level await, refuses it too.
 */
const NOT_OF_THE_BROWSER: ReadonlySet<number> = new Set([2823]);

const DIAGNOSTIC = /^(.+)\((\d+),\d+\): error TS(\d+): (.*)$/;
const SCRIPT = /\.[cm]?tsx?$/;
/** The files of JavaScript, which none of the three tools reads. */
const JAVASCRIPT = /\.[cm]?jsx?$/;

function installed(entry: string, executable: string): string {
  return join(dirname(fileURLToPath(import.meta.resolve(entry))), executable);
}

/** The compiler of the workspace, TypeScript 7. */
const TSC = installed("typescript/package.json", "bin/tsc");

function pathFrom(root: string, file: string): string {
  return relative(root, isAbsolute(file) ? file : resolve(root, file))
    .split("\\")
    .join("/");
}

/** The project read once: what the type check refuses, and the files of its program. */
export type SafariProject = {
  readonly findings: readonly ScriptFinding[];
  /** From the root, with the declaration files of the repository: the code of the bundle. */
  readonly files: readonly string[];
};

/** What the compiler prints for the project and its files; a `CheckFault` when it cannot run. */
function compile(root: string): { status: number; lines: readonly string[] } {
  const run = spawnSync(
    process.execPath,
    [TSC, "--noEmit", "--pretty", "false", "--listFiles", "-p", SAFARI_PROJECT],
    { cwd: root, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 },
  );
  if (run.error !== undefined || run.status === null) {
    throw new CheckFault(
      `${SAFARI_PROJECT}: the compiler did not run: ${run.error?.message ?? ""}`,
    );
  }
  // A message that goes on over several lines is joined into one.
  const lines: string[] = [];
  for (const line of `${run.stdout}${run.stderr}`.split("\n")) {
    const last = lines.length - 1;
    if (line.trim() === "") {
      continue;
    }
    if (/^\s/.test(line) && last >= 0) {
      lines[last] = `${lines[last]} ${line.trim()}`;
    } else {
      lines.push(line);
    }
  }
  return { status: run.status, lines };
}

/** A diagnostic of the type check, unless it says nothing of the browser. */
function typeFinding(root: string, match: RegExpExecArray): ScriptFinding | undefined {
  const [, file = "", at = "", code = "", message = ""] = match;
  if (NOT_OF_THE_BROWSER.has(Number(code))) {
    return undefined;
  }
  return {
    file: pathFrom(root, file),
    line: Number(at),
    message: `TS${code}: ${message}`,
  };
}

/** Whether a path from the root is the repository's own code: neither out of it nor installed. */
function isOwnCode(file: string): boolean {
  return !file.startsWith("../") && !file.split("/").includes("node_modules");
}

/**
 * The project of the interface read by the compiler: what it refuses (a built-in its `lib` does
 * not declare, a `BigInt` literal below its `target`, a top-level await below its `module`) and
 * the files of its program, those it includes and those they import, in the repository and out
 * of the installed packages. A file out of the repository is that of a package linked from
 * elsewhere, and one installed is not the repository's code.
 */
export function readSafariProject(root: string): SafariProject {
  const { status, lines } = compile(root);
  const findings: ScriptFinding[] = [];
  const files: string[] = [];
  for (const line of lines) {
    const match = DIAGNOSTIC.exec(line);
    if (match !== null) {
      const finding = typeFinding(root, match);
      if (finding !== undefined && isOwnCode(finding.file)) {
        findings.push(finding);
      }
    } else if (isAbsolute(line)) {
      const file = pathFrom(root, line.trim());
      if (SCRIPT.test(file) && isOwnCode(file)) {
        files.push(file);
      }
    } else {
      throw new CheckFault(`${SAFARI_PROJECT}: ${line}`);
    }
  }
  if (status !== 0 && !lines.some((line) => DIAGNOSTIC.test(line))) {
    throw new CheckFault(`${SAFARI_PROJECT}: the compiler failed and said nothing`);
  }
  return { findings, files: files.sort() };
}

/**
 * The members of the DOM the target has in part that the interface may use, each checked against
 * the notes of the data and with its reason.
 */
const PARTIAL_TAKEN: readonly { readonly api: string; readonly reason: string }[] = [
  {
    api: "Window.devicePixelRatio",
    reason:
      "Safari leaves the ratio as it is when the page is zoomed: a popup is placed on the pixels of the screen unzoomed, which a window of the application never zooms",
  },
];

/**
 * What `@comptoir/web-api-support` finds in the files of the project: a Web API the target lacks,
 * a global or static (`structuredClone`) or a member of the DOM read on its type
 * (`Element.replaceChildren`), and a declaration by hand (`declare const crypto`).
 */
export async function findWebApiFindings(
  root: string,
  files: readonly string[],
): Promise<readonly ScriptFinding[]> {
  try {
    const found = await findUnsupportedWebApis({
      root,
      project: SAFARI_PROJECT,
      files,
      partialTaken: PARTIAL_TAKEN.map(({ api }) => api),
    });
    return found.map(({ file, line, rule, message }) => ({
      file,
      line,
      message: `${rule}: ${message}`,
    }));
  } catch (error) {
    if (error instanceof WebApiReadingFault) {
      throw new CheckFault(error.message);
    }
    throw error;
  }
}

async function javaScriptIn(root: string, folder: string): Promise<readonly string[]> {
  const entries = await readdir(join(root, folder), { withFileTypes: true }).catch(() => []);
  const found = await Promise.all(
    entries.map(async (entry) => {
      const path = `${folder}/${entry.name}`;
      if (entry.isDirectory()) {
        return entry.name === "node_modules" ? [] : javaScriptIn(root, path);
      }
      return JAVASCRIPT.test(entry.name) ? [path] : [];
    }),
  );
  return found.flat();
}

/** A file of JavaScript in the folders of the interface, which none of the checks reads. */
export async function findJavaScriptFiles(root: string): Promise<readonly ScriptFinding[]> {
  const found = await Promise.all(INTERFACE_FOLDERS.map((folder) => javaScriptIn(root, folder)));
  return found
    .flat()
    .sort()
    .map((file) => ({
      file,
      line: 1,
      message:
        "a file of JavaScript in the interface, which the checks of the scripts do not read: write it in TypeScript",
    }));
}
