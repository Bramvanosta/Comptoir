import "./quiet-browserslist.ts";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { BrowserName } from "@mdn/browser-compat-data";
import browserslist from "browserslist";

/** The file that holds the one target of the interface, as its `browserslist`. */
export const TARGET_FILE = "package.json";

/** A browser of the target and the oldest version it names. */
export type TargetBrowser = {
  /** As Vite, Oxc and Lightning CSS name it (`safari`, `ios`). */
  readonly build: string;
  /** As `@mdn/browser-compat-data` names it (`safari`, `safari_ios`). */
  readonly compatData: BrowserName;
  /** As browserslist names it (`safari`, `ios_saf`). */
  readonly query: string;
  /** The prefix its engine gives the names it has not standardised (`-webkit-`). */
  readonly prefix: string;
  readonly version: string;
};

/** The targets of a Vite build: of the JavaScript and of the CSS, as Vite types them. */
export type BuildTargets = {
  readonly target: string[];
  readonly cssTarget: string[];
};

/** The browsers of browserslist the build and the compatibility data both name. */
const KNOWN_BROWSERS: ReadonlyMap<
  string,
  Pick<TargetBrowser, "build" | "compatData" | "prefix">
> = new Map([
  ["safari", { build: "safari", compatData: "safari", prefix: "-webkit-" }],
  ["ios_saf", { build: "ios", compatData: "safari_ios", prefix: "-webkit-" }],
  ["chrome", { build: "chrome", compatData: "chrome", prefix: "-webkit-" }],
  ["edge", { build: "edge", compatData: "edge", prefix: "-webkit-" }],
  ["firefox", { build: "firefox", compatData: "firefox", prefix: "-moz-" }],
  ["opera", { build: "opera", compatData: "opera", prefix: "-webkit-" }],
]);

// browserslist writes a range of versions it does not tell apart as `15.2-15.3`.
const FIRST_VERSION = /^\d+(?:\.\d+)*/;

/**
 * Compares two versions written with dots, as `13.1` and `14`: negative when the first is older.
 * A missing part is 0, so `13.1` and `13.1.0` are equal.
 */
export function compareVersions(left: string, right: string): number {
  const leftParts = left.split(".").map(Number);
  const rightParts = right.split(".").map(Number);
  const length = Math.max(leftParts.length, rightParts.length);
  for (let index = 0; index < length; index += 1) {
    const difference = (leftParts[index] ?? 0) - (rightParts[index] ?? 0);
    if (difference !== 0) {
      return difference;
    }
  }
  return 0;
}

function oldestVersions(query: string): ReadonlyMap<string, string> {
  const oldest = new Map<string, string>();
  for (const entry of browserslist(query)) {
    const [name = "", written = ""] = entry.split(" ");
    const version = FIRST_VERSION.exec(written)?.[0];
    const known = oldest.get(name);
    if (version !== undefined && (known === undefined || compareVersions(version, known) < 0)) {
      oldest.set(name, version);
    }
  }
  return oldest;
}

/**
 * The browsers a browserslist query names, each with the oldest version it names; an error when it
 * names none, or names a browser the build or the compatibility data does not know.
 */
export function targetBrowsersOf(query: string): readonly TargetBrowser[] {
  const oldest = oldestVersions(query);
  if (oldest.size === 0) {
    throw new Error(`the browserslist "${query}" names no browser, so the build would target none`);
  }
  return [...oldest].map(([name, version]) => {
    const known = KNOWN_BROWSERS.get(name);
    if (known === undefined) {
      throw new Error(
        `the browserslist "${query}" names ${name}, which the build cannot target: it targets ${[...KNOWN_BROWSERS.keys()].join(", ")}`,
      );
    }
    return { ...known, query: name, version };
  });
}

/** The targets of a Vite build for a browserslist query: `safari13.1` for `safari >= 13.1`. */
export function buildTargetsOf(query: string): BuildTargets {
  const targets = targetBrowsersOf(query).map(({ build, version }) => `${build}${version}`);
  return { target: targets, cssTarget: [...targets] };
}

/** The browserslist query of the repository at `root`, written once in its root package.json. */
export function targetQuery(root: string): string {
  const manifest: unknown = JSON.parse(readFileSync(join(root, TARGET_FILE), "utf8"));
  const query =
    typeof manifest === "object" && manifest !== null && "browserslist" in manifest
      ? manifest.browserslist
      : undefined;
  if (typeof query !== "string") {
    throw new Error(
      `${TARGET_FILE}: no browserslist, the one target of the interface, such as "safari >= 13.1"`,
    );
  }
  return query;
}

/** The targets of a Vite build of the repository at `root`, derived from its one target. */
export function buildTargets(root: string): BuildTargets {
  return buildTargetsOf(targetQuery(root));
}
