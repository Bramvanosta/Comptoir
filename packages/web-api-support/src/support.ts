import compatData from "@mdn/browser-compat-data" with { type: "json" };
import type {
  BrowserName,
  CompatStatement,
  Identifier,
  SimpleSupportStatement,
  SupportBlock,
} from "@mdn/browser-compat-data";
import browserslist from "browserslist";

/** A browser of the target, as `@mdn/browser-compat-data` names it, and its oldest version. */
export type Browser = { readonly name: BrowserName; readonly version: string };

/** The names browserslist gives the browsers that `@mdn/browser-compat-data` names otherwise. */
const NAMES: Readonly<Record<string, BrowserName>> = {
  safari: "safari",
  ios_saf: "safari_ios",
  chrome: "chrome",
  and_chr: "chrome_android",
  firefox: "firefox",
  and_ff: "firefox_android",
  edge: "edge",
  opera: "opera",
  samsung: "samsunginternet_android",
};

/** What stops the reading of the target: a browser the data does not name. */
export class TargetFault extends Error {}

export function compareVersions(left: string, right: string): number {
  const [a, b] = [left.split(".").map(Number), right.split(".").map(Number)];
  for (let at = 0; at < Math.max(a.length, b.length); at += 1) {
    const difference = (a[at] ?? 0) - (b[at] ?? 0);
    if (difference !== 0) {
      return difference;
    }
  }
  return 0;
}

/**
 * The browsers of the browserslist found above `root` (the `browserslist` of its `package.json`),
 * each at its oldest version.
 */
export function targetBrowsers(root: string): readonly Browser[] {
  const oldest = new Map<BrowserName, string>();
  for (const entry of browserslist(undefined, { path: root })) {
    const [query = "", range = ""] = entry.split(" ");
    const name = NAMES[query];
    if (name === undefined) {
      throw new TargetFault(`${root}: the target names ${query}, which the data names otherwise`);
    }
    const [version = range] = range.split("-");
    const known = oldest.get(name);
    if (known === undefined || compareVersions(version, known) < 0) {
      oldest.set(name, version);
    }
  }
  return [...oldest].map(([name, version]) => ({ name, version }));
}

function versionOf(version: string | false | null | undefined): string | undefined {
  if (typeof version !== "string") {
    return undefined;
  }
  const number = version.replace(/^≤/, "");
  return /^\d+(?:\.\d+)*$/.test(number) ? number : undefined;
}

/**
 * Whether a statement says the browser has the feature at that version as written: without a
 * flag, a prefix or another name, and not in part unless its part is taken, as the check of the
 * stylesheets reads it.
 */
function holds(
  statement: SimpleSupportStatement,
  version: string,
  isPartialTaken: boolean,
): boolean {
  const added = versionOf(statement.version_added);
  const removed = versionOf(statement.version_removed);
  return (
    statement.flags === undefined &&
    (statement.partial_implementation !== true || isPartialTaken) &&
    statement.prefix === undefined &&
    statement.alternative_name === undefined &&
    added !== undefined &&
    compareVersions(added, version) <= 0 &&
    (removed === undefined || compareVersions(version, removed) < 0)
  );
}

/** The first browser of the target the statements of a feature in the data say lacks it. */
export function lackingIn(
  support: SupportBlock,
  browsers: readonly Browser[],
  isPartialTaken = false,
): Browser | undefined {
  return browsers.find(({ name, version }) => {
    const ofBrowser = support[name];
    const statements = ofBrowser === undefined ? [] : [ofBrowser].flat();
    return !statements.some((statement) => holds(statement, version, isPartialTaken));
  });
}

function isIdentifier(value: unknown): value is Identifier {
  return typeof value === "object" && value !== null;
}

/** What the data says of a member of an interface of the Web APIs, `api.Element.replaceChildren`. */
export function memberOf(api: string, member: string): CompatStatement | undefined {
  const ofInterface: unknown = compatData.api[api];
  if (!isIdentifier(ofInterface) || !Object.hasOwn(ofInterface, member)) {
    return undefined;
  }
  return ofInterface[member]?.__compat;
}
