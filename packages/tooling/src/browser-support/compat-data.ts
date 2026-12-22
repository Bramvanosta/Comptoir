import compatData from "@mdn/browser-compat-data" with { type: "json" };
import type {
  BrowserName,
  CompatStatement,
  Identifier,
  SimpleSupportStatement,
} from "@mdn/browser-compat-data";
import { compareVersions, type TargetBrowser } from "./target.ts";

/** How a stylesheet writes a feature: plain, with a prefix of a browser, or by another name. */
type Written = {
  readonly prefix: string | undefined;
  readonly alternativeName: string | undefined;
  /**
   * Whether a partial implementation is support: for a value of a property written with its
   * prefix, which the data marks partial when only the prefixed property takes it
   * (`-webkit-background-clip: text`).
   */
  readonly isOfPrefixed: boolean;
};

/** A feature of `@mdn/browser-compat-data` as a stylesheet writes it. */
export type Feature = Written & {
  /** Its path in the data, such as `css.properties.gap.flex_context`. */
  readonly path: string;
  readonly data: Identifier;
};

/** A feature as a stylesheet writes it, with what the data says of it. */
export type Described = Written & {
  readonly path: string;
  readonly compat: CompatStatement | undefined;
};

/**
 * What a browser of the target lacks: the version that added the feature, if one did, and why,
 * for a feature the data gives it that its WebKit was seen not to apply (`LACKS_SEEN`).
 */
export type Lack = {
  readonly browser: TargetBrowser;
  readonly added: string | undefined;
  readonly seen?: string;
};

const COMPAT = "__compat";
const PLAIN: Written = { prefix: undefined, alternativeName: undefined, isOfPrefixed: false };
// The data writes another name as a selector writes it, `:matches()`; the check reads `matches`.
const NAME_PUNCTUATION = /^:+|\(\)$/g;
const AT_MOST = "≤";
const ANY_ENDING = "*";

/**
 * The partial implementations taken as support, each checked against the notes of the data and
 * with its reason; every other partial implementation is a lack. A path ending in `*` takes every
 * path it starts.
 */
const PARTIAL_TAKEN: readonly { readonly path: string; readonly reason: string }[] = [
  {
    path: "css.properties.outline",
    reason:
      "before Safari 16.4 an outline does not follow border-radius: the focus ring is square, a known difference of the old Mac that CPT-23.16 handles",
  },
  {
    path: "css.properties.scroll-padding*",
    reason:
      "before Safari 14.1 scroll padding is not applied to a scroll to a fragment or by scrollIntoView(), only to the scrolls of the focus and of the person: a row brought into view by the code may sit under the bar of a narrow window",
  },
  {
    path: "css.properties.font-variant-position.*",
    reason:
      "Safari uses the glyphs of the font for sub and super and synthesises none: a font without them shows the text in its place, which changes no meaning",
  },
];

/**
 * The features the target lacks that a stylesheet may still use, each with its reason: the build
 * writes what the target has before them, or a WebKit without them leaves the interface as it
 * should be on that Mac. A path ending in `*` takes every path it starts.
 */
const LACKS_TAKEN: readonly { readonly path: string; readonly reason: string }[] = [
  {
    path: "css.properties.position.sticky",
    reason:
      "the build writes `position: -webkit-sticky` before it (Lightning CSS, from the target), which every Safari of the target has",
  },
  {
    path: "css.properties.text-decoration-color",
    reason:
      "the build writes `-webkit-text-decoration-color` before it (Lightning CSS, from the target), which every Safari of the target has",
  },
  {
    path: "css.properties.color-scheme*",
    reason:
      "the Mac has a dark appearance from macOS 10.14: the WebKit of High Sierra shows the light theme, the only one of its Mac",
  },
  {
    path: "css.at-rules.media.prefers-color-scheme",
    reason:
      "the Mac has a dark appearance from macOS 10.14: the WebKit of High Sierra skips the dark theme, the only one of its Mac being light",
  },
  {
    path: "css.properties.overscroll-behavior*",
    reason:
      "it keeps the window, the sidebar and the scrolling areas from bouncing at their ends (decided by Bram on 2026-12-21): the WebKit of High Sierra keeps the bounce, as it did before",
  },
  {
    path: "css.properties.touch-action*",
    reason: "it acts on a touch screen alone, which no Mac has",
  },
  {
    path: "css.properties.display.flow-root",
    reason:
      "on the WebKit of High Sierra the box is a block, whose first and last children may share their margins with it: a few pixels around a heading, which change no meaning",
  },
];

/**
 * The features the data gives a browser of the target that its WebKit was seen not to apply, up
 * to the version named, each with what was seen: the check refuses them as a lack. A path ending
 * in `*` takes every path it starts.
 */
const LACKS_SEEN: readonly {
  readonly path: string;
  readonly browser: BrowserName;
  readonly through: string;
  readonly reason: string;
}[] = [
  {
    path: "css.properties.place-*",
    browser: "safari",
    through: "11.1",
    reason:
      "the WebKit of High Sierra reads `place-items: center` in a grid and leaves the item at the start of its row (CPT-42, CPT-46): `align-items` and `justify-content` of a flex container centre it",
  },
];

function isTakenIn(
  list: readonly { readonly path: string; readonly reason: string }[],
  path: string,
): boolean {
  return list.some((taken) =>
    taken.path.endsWith(ANY_ENDING)
      ? path.startsWith(taken.path.slice(0, -ANY_ENDING.length))
      : path === taken.path,
  );
}

function isPartialTaken(path: string): boolean {
  return isTakenIn(PARTIAL_TAKEN, path);
}

/** Whether a feature the target lacks is one a stylesheet may still use (`LACKS_TAKEN`). */
export function isLackTaken(path: string): boolean {
  return isTakenIn(LACKS_TAKEN, path);
}

/** The root of the CSS in the data, as a feature. */
export const CSS: Feature = { ...PLAIN, path: "css", data: compatData.css };

function subfeaturesOf(data: Identifier): readonly [string, Identifier][] {
  return Object.keys(data).flatMap((key): [string, Identifier][] => {
    const child = key === COMPAT ? undefined : data[key];
    return child === undefined ? [] : [[key, child]];
  });
}

function statementsOf(data: Identifier): readonly SimpleSupportStatement[] {
  const support = data.__compat?.support ?? {};
  return Object.values(support).flatMap((statement) => statement ?? []);
}

const named = new WeakMap<Identifier, ReadonlyMap<string, Feature>>();

/** The other names of a feature: behind the prefix of a browser, or as a browser named it. */
function otherNamesOf(key: string, plain: Feature): readonly [string, Feature][] {
  return statementsOf(plain.data).flatMap(
    ({ prefix, alternative_name: alternativeName }): [string, Feature][] => {
      if (alternativeName !== undefined) {
        const name = alternativeName.replaceAll(NAME_PUNCTUATION, "").toLowerCase();
        return [[name, { ...plain, alternativeName }]];
      }
      return prefix === undefined ? [] : [[`${prefix}${key}`.toLowerCase(), { ...plain, prefix }]];
    },
  );
}

/**
 * The subfeatures of a feature by each name a stylesheet may write them with: their key, and the
 * key behind a prefix or another name a browser supported it by (`-webkit-user-select`). A key
 * wins over another name.
 */
export function namesOf(feature: Feature): ReadonlyMap<string, Feature> {
  const known = named.get(feature.data);
  if (known !== undefined) {
    return known;
  }
  const plain = subfeaturesOf(feature.data).map(([key, data]): [string, Feature] => [
    key,
    { ...PLAIN, path: `${feature.path}.${key}`, data },
  ]);
  const others = plain.flatMap(([key, written]) => otherNamesOf(key, written));
  const names = new Map([
    ...others,
    ...plain.map(([key, written]): [string, Feature] => [key.toLowerCase(), written]),
  ]);
  named.set(feature.data, names);
  return names;
}

/** The same feature, a value of a property written with its prefix. */
export function asValueOfPrefixed(feature: Feature): Feature {
  return { ...feature, isOfPrefixed: true };
}

/** The subfeature of a feature with that key, written plain. */
export function subfeature(feature: Feature, key: string): Feature | undefined {
  const data = feature.data[key];
  return data === undefined || key === COMPAT
    ? undefined
    : { ...PLAIN, path: `${feature.path}.${key}`, data };
}

/** The version a statement says, or undefined when it says the browser never had it. */
function versionOf(version: string | false | undefined): string | undefined {
  if (version === false || version === undefined) {
    return undefined;
  }
  const number = version.replace(AT_MOST, "");
  return /^\d+(?:\.\d+)*$/.test(number) ? number : undefined;
}

function isWrittenAs(statement: SimpleSupportStatement, written: Written): boolean {
  return (
    statement.prefix === written.prefix && statement.alternative_name === written.alternativeName
  );
}

/**
 * Whether a statement says the feature works without a flag: a partial implementation does not,
 * but for the few taken as support and for a value of a prefixed property.
 */
function isWhole(statement: SimpleSupportStatement, feature: Described): boolean {
  const isTaken = feature.isOfPrefixed || isPartialTaken(feature.path);
  const isPartial = statement.partial_implementation === true && !isTaken;
  return statement.flags === undefined && !isPartial;
}

function holds(statement: SimpleSupportStatement, version: string): boolean {
  const added = versionOf(statement.version_added);
  const removed = versionOf(statement.version_removed);
  return (
    added !== undefined &&
    compareVersions(added, version) <= 0 &&
    (removed === undefined || compareVersions(version, removed) < 0)
  );
}

function oldestAdded(statements: readonly SimpleSupportStatement[]): string | undefined {
  const versions = statements.flatMap((statement) => versionOf(statement.version_added) ?? []);
  return versions.sort(compareVersions)[0];
}

/** What was seen of a feature the data gives a browser and its WebKit does not apply, if anything. */
function lackSeen(path: string, browser: TargetBrowser): string | undefined {
  const seen = LACKS_SEEN.find(
    (lack) =>
      lack.browser === browser.compatData &&
      compareVersions(browser.version, lack.through) <= 0 &&
      isTakenIn([lack], path),
  );
  return seen?.reason;
}

/**
 * The first browser of the target that lacks a described feature as it is written, with the version that
 * added it; undefined when every browser has it. A browser the data says nothing of lacks it, and
 * so does one whose only statements are behind a flag or partial (but for `PARTIAL_TAKEN`), or
 * whose WebKit was seen not to apply it (`LACKS_SEEN`).
 */
export function lackIn(feature: Described, browsers: readonly TargetBrowser[]): Lack | undefined {
  for (const browser of browsers) {
    const seen = lackSeen(feature.path, browser);
    if (seen !== undefined) {
      return { browser, added: undefined, seen };
    }
    const support = feature.compat?.support[browser.compatData] ?? [];
    const statements = [support]
      .flat()
      .filter((statement) => isWrittenAs(statement, feature) && isWhole(statement, feature));
    if (!statements.some((statement) => holds(statement, browser.version))) {
      return { browser, added: oldestAdded(statements) };
    }
  }
  return undefined;
}

/** What `lackIn` says of a feature of the data. */
export function lackOf(feature: Feature, browsers: readonly TargetBrowser[]): Lack | undefined {
  return lackIn({ ...feature, compat: feature.data.__compat }, browsers);
}
