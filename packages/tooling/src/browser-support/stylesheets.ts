import { readFile } from "node:fs/promises";
import { join } from "node:path";
import {
  type AtRule,
  type ChildNode,
  CssSyntaxError,
  type Declaration,
  parse,
  type Root,
  type Rule,
} from "postcss";
import { type Part, PartKind, partsOf } from "../architecture/css-values.ts";
import { CheckFault } from "../architecture/fault.ts";
import {
  BUILD_OUTPUT,
  INSTALLED_PACKAGES,
  listWorkspaceFiles,
} from "../architecture/source-files.ts";
import {
  asValueOfPrefixed,
  CSS,
  type Feature,
  isLackTaken,
  lackOf,
  namesOf,
  subfeature,
} from "./compat-data.ts";
import { type TargetBrowser, targetBrowsersOf, targetQuery } from "./target.ts";

/** A feature a stylesheet uses that a browser of the target lacks. */
export type Finding = {
  readonly file: string;
  readonly line: number;
  /** Its path in `@mdn/browser-compat-data`, such as `css.selectors.has`. */
  readonly feature: string;
  /** The browser that lacks it and its version, such as `safari 13.1`. */
  readonly lacking: string;
  /** The version of that browser that added it, if one did. */
  readonly added: string | undefined;
  /** What was seen, for a feature the data gives that browser and its WebKit does not apply. */
  readonly seen?: string;
};

type Use = {
  readonly feature: Feature;
  readonly node: ChildNode;
};

/** What the check knows of the stylesheet it reads. */
type Sheet = {
  readonly browsers: readonly TargetBrowser[];
  /** By selector, the last `display` of each rule that sets one on it, media queries included. */
  readonly displays: ReadonlyMap<string, readonly string[]>;
};

const STYLESHEET = /\.css$/;
const CUSTOM_PROPERTY_PREFIX = "--";
const FONT_FACE = "font-face";
const MEDIA = "media";
const RANGE_SYNTAX = "range_syntax";
// A comparison in a media query: `(width >= 40rem)`, where the older syntax writes `min-width`.
const MEDIA_RANGE = /[<>=]/;
const MEDIA_FEATURE = /\(\s*([a-z-]+)\s*(?=[:<>=)])/gi;
const MEDIA_FEATURE_BOUND = /^(?:min-|max-)/;
// What a selector holds that is not a selector: a quoted text, the value of an attribute.
const SELECTOR_TEXT = /"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|\[[^\]]*\]/g;
const PSEUDO = /::?(-?[a-z][\w-]*)/gi;
const DISPLAY = "display";
const GRID_DISPLAY = /^(?:inline-)?grid$/i;
// A gap is accepted only in a grid: in a rule without `display: grid` it is a gap of a flex container.
const GRID_CONTEXT = "grid_context";
const FLEX_CONTEXT = "flex_context";
const MULTICOL_CONTEXT = "multicol_context";
const MULTICOL_PROPERTIES = ["columns", "column-count"];
const MULTI_KEYWORD = "multi-keyword_values";
const VENDOR_PREFIX = /^-(?:webkit|moz|ms|o)-/;
const SPACES = /\s+/g;
// Units the data names by their kind, not by themselves.
const UNIT_KINDS: readonly (readonly [RegExp, string])[] = [
  [/^dv(?:h|w|i|b|min|max)$/, "viewport_percentage_units_dynamic"],
  [/^sv(?:h|w|i|b|min|max)$/, "viewport_percentage_units_small"],
  [/^lv(?:h|w|i|b|min|max)$/, "viewport_percentage_units_large"],
  [/^cq(?:h|w|i|b|min|max)$/, "container_query_length_units"],
];
const UNIT_TYPES = ["length", "angle", "resolution"];

function group(name: string): Feature {
  const found = subfeature(CSS, name);
  if (found === undefined) {
    throw new Error(`@mdn/browser-compat-data has no css.${name}`);
  }
  return found;
}

const PROPERTIES = group("properties");
const SELECTORS = group("selectors");
const AT_RULES = group("at-rules");
const TYPES = group("types");

/** The functions of the data's types by their names, the shallowest first: `clamp`, `color-mix`. */
const FUNCTIONS: ReadonlyMap<string, Feature> = (() => {
  const functions = new Map<string, Feature>();
  const types = namesOf(TYPES);
  const ofTypes = [...types.values()].flatMap((type) => [...namesOf(type)]);
  for (const [name, feature] of [...types, ...ofTypes]) {
    if (!functions.has(name)) {
      functions.set(name, feature);
    }
  }
  return functions;
})();

const UNITS: ReadonlyMap<string, Feature> = new Map(
  UNIT_TYPES.flatMap((type) => {
    const feature = subfeature(TYPES, type);
    return feature === undefined ? [] : [...namesOf(feature)];
  }),
);
const LENGTH = subfeature(TYPES, "length");

function unitFeature(unit: string): Feature | undefined {
  const kind = UNIT_KINDS.find(([written]) => written.test(unit.toLowerCase()))?.[1];
  if (kind !== undefined && LENGTH !== undefined) {
    return subfeature(LENGTH, kind);
  }
  return UNITS.get(unit) ?? UNITS.get(unit.toLowerCase());
}

/**
 * The feature a name is, from the names of a feature; none for a name behind the prefix of a vendor
 * no browser of the target is (`-moz-osx-font-smoothing` for Safari), which that browser skips.
 */
function featureNamed(
  names: ReadonlyMap<string, Feature>,
  name: string,
  sheet: Sheet,
): Feature | undefined {
  const prefix = VENDOR_PREFIX.exec(name)?.[0];
  const isOtherVendors =
    prefix !== undefined && !sheet.browsers.some((browser) => browser.prefix === prefix);
  return isOtherVendors ? undefined : names.get(name);
}

/** Whether a declaration is a descriptor of a font face rather than a property. */
function isOfFontFace({ parent }: Declaration): boolean {
  return parent?.type === "atrule" && "name" in parent && parent.name === FONT_FACE;
}

function usesOfAtRule(atRule: AtRule, sheet: Sheet): readonly Use[] {
  const feature = featureNamed(namesOf(AT_RULES), atRule.name.toLowerCase(), sheet);
  if (feature === undefined) {
    return [];
  }
  const uses: Use[] = [{ feature, node: atRule }];
  if (atRule.name.toLowerCase() !== MEDIA) {
    return uses;
  }
  const range = subfeature(feature, RANGE_SYNTAX);
  if (range !== undefined && MEDIA_RANGE.test(atRule.params)) {
    uses.push({ feature: range, node: atRule });
  }
  for (const [, name = ""] of atRule.params.matchAll(MEDIA_FEATURE)) {
    const mediaFeature = namesOf(feature).get(name.toLowerCase().replace(MEDIA_FEATURE_BOUND, ""));
    if (mediaFeature !== undefined) {
      uses.push({ feature: mediaFeature, node: atRule });
    }
  }
  return uses;
}

function usesOfRule(rule: Rule, sheet: Sheet): readonly Use[] {
  const uses: Use[] = [];
  const nesting = subfeature(SELECTORS, "nesting");
  if (rule.parent?.type === "rule" && nesting !== undefined) {
    uses.push({ feature: nesting, node: rule });
  }
  const selector = rule.selector.replaceAll(SELECTOR_TEXT, "");
  for (const [, name = ""] of selector.matchAll(PSEUDO)) {
    const feature = featureNamed(namesOf(SELECTORS), name.toLowerCase(), sheet);
    if (feature !== undefined) {
      uses.push({ feature, node: rule });
    }
  }
  return uses;
}

function selectorsOf(rule: Rule): readonly string[] {
  return rule.selectors.map((selector) => selector.trim().replaceAll(SPACES, " "));
}

/** By selector, the last `display` of each rule of the stylesheet that sets one on it. */
function displaysOf(root: Root): ReadonlyMap<string, readonly string[]> {
  const displays = new Map<string, string[]>();
  root.walkRules((rule) => {
    const set = rule.nodes.filter(
      (node): node is Declaration => node.type === "decl" && node.prop.toLowerCase() === DISPLAY,
    );
    const last = set.at(-1)?.value.trim().toLowerCase();
    if (last === undefined) {
      return;
    }
    for (const selector of selectorsOf(rule)) {
      displays.set(selector, [...(displays.get(selector) ?? []), last]);
    }
  });
  return displays;
}

/**
 * Whether a declaration is in a grid: every rule of the stylesheet that sets the `display` of one
 * of its selectors, its own and those of the media queries, sets `grid` or `inline-grid`.
 */
function isInGrid(declaration: Declaration, sheet: Sheet): boolean {
  const rule = declaration.parent;
  if (rule?.type !== "rule" || !("selectors" in rule)) {
    return false;
  }
  const displays = selectorsOf(rule).flatMap((selector) => sheet.displays.get(selector) ?? []);
  return displays.length > 0 && displays.every((display) => GRID_DISPLAY.test(display));
}

function isInColumns(declaration: Declaration): boolean {
  const siblings = declaration.parent?.nodes ?? [];
  return siblings.some(
    (node) => node.type === "decl" && MULTICOL_PROPERTIES.includes(node.prop.toLowerCase()),
  );
}

/** The context a property is used in, for a property whose support depends on it (`gap`). */
function contextOf(property: Feature, declaration: Declaration, sheet: Sheet): Feature | undefined {
  const grid = subfeature(property, GRID_CONTEXT);
  const flex = subfeature(property, FLEX_CONTEXT);
  if (grid === undefined || flex === undefined) {
    return undefined;
  }
  const multicol = subfeature(property, MULTICOL_CONTEXT);
  if (multicol !== undefined && isInColumns(declaration)) {
    return multicol;
  }
  return isInGrid(declaration, sheet) ? grid : flex;
}

/** For `display`, the values written with two keywords or more (`block flex`). */
function multiKeywordOf(property: Feature, parts: readonly Part[]): Feature | undefined {
  const isMultiKeyword = parts.filter((part) => part.kind === PartKind.Word).length > 1;
  return property.path === `${PROPERTIES.path}.${DISPLAY}` && isMultiKeyword
    ? subfeature(property, MULTI_KEYWORD)
    : undefined;
}

function partFeature(part: Part, property: Feature | undefined, sheet: Sheet): Feature | undefined {
  const name = part.text.toLowerCase();
  if (part.kind === PartKind.Function) {
    return featureNamed(FUNCTIONS, name, sheet);
  }
  if (part.kind === PartKind.Number && part.unit !== "" && part.unit !== "%") {
    return unitFeature(part.unit);
  }
  const isKeyword = part.kind === PartKind.Word && !name.startsWith(CUSTOM_PROPERTY_PREFIX);
  if (!isKeyword || property === undefined) {
    return undefined;
  }
  const keyword = featureNamed(namesOf(property), name, sheet);
  return keyword && property.prefix !== undefined ? asValueOfPrefixed(keyword) : keyword;
}

function usesOfDeclaration(declaration: Declaration, sheet: Sheet): readonly Use[] {
  const property = declaration.prop.toLowerCase();
  const owner = isOfFontFace(declaration) ? subfeature(AT_RULES, FONT_FACE) : PROPERTIES;
  const feature = property.startsWith(CUSTOM_PROPERTY_PREFIX)
    ? undefined
    : owner && featureNamed(namesOf(owner), property, sheet);
  const parts = partsOf(declaration.value);
  const context = feature && contextOf(feature, declaration, sheet);
  const multiKeyword = feature && multiKeywordOf(feature, parts);
  const ofValue = parts.flatMap((part) => partFeature(part, feature, sheet) ?? []);
  return [feature, context, multiKeyword, ...ofValue].flatMap((used) =>
    used === undefined ? [] : [{ feature: used, node: declaration }],
  );
}

function usesOf(node: ChildNode, sheet: Sheet): readonly Use[] {
  switch (node.type) {
    case "atrule":
      return usesOfAtRule(node, sheet);
    case "rule":
      return usesOfRule(node, sheet);
    case "decl":
      return usesOfDeclaration(node, sheet);
    default:
      return [];
  }
}

function findingOf(
  file: string,
  use: Use,
  browsers: readonly TargetBrowser[],
): Finding | undefined {
  const lack = lackOf(use.feature, browsers);
  if (lack === undefined || isLackTaken(use.feature.path)) {
    return undefined;
  }
  const { browser, added, seen } = lack;
  const line = use.node.source?.start?.line ?? 1;
  const lacking = `${browser.query} ${browser.version}`;
  const finding = { file, line, feature: use.feature.path, lacking, added };
  return seen === undefined ? finding : { ...finding, seen };
}

function findingsOf(
  file: string,
  css: string,
  browsers: readonly TargetBrowser[],
): readonly Finding[] {
  const root = readStylesheet(file, css);
  const sheet: Sheet = { browsers, displays: displaysOf(root) };
  const nodes: ChildNode[] = [];
  root.walk((node) => {
    nodes.push(node);
  });
  return nodes
    .flatMap((node) => usesOf(node, sheet))
    .flatMap((use) => findingOf(file, use, browsers) ?? []);
}

function readStylesheet(file: string, css: string): Root {
  try {
    return parse(css);
  } catch (error) {
    if (!(error instanceof CssSyntaxError)) {
      throw error;
    }
    throw new CheckFault(`${file}:${error.line ?? 1}: this stylesheet is not CSS: ${error.reason}`);
  }
}

/** Every feature the stylesheets use that a browser of the target lacks, by file and line. */
export function findUnsupported(
  stylesheets: ReadonlyMap<string, string>,
  browsers: readonly TargetBrowser[],
): readonly Finding[] {
  return [...stylesheets].flatMap(([file, css]) => findingsOf(file, css, browsers));
}

function browsersOf(root: string): readonly TargetBrowser[] {
  try {
    return targetBrowsersOf(targetQuery(root));
  } catch (error) {
    throw new CheckFault(error instanceof Error ? error.message : String(error));
  }
}

/** Every feature the stylesheets of `apps/` and `packages/` use that the target of `root` lacks. */
export async function findUnsupportedIn(root: string): Promise<readonly Finding[]> {
  const browsers = browsersOf(root);
  const files = await listWorkspaceFiles(root, {
    named: STYLESHEET,
    outside: [INSTALLED_PACKAGES, BUILD_OUTPUT],
  });
  const texts = await Promise.all(files.map((file) => readFile(join(root, file), "utf8")));
  return findUnsupported(new Map(files.map((file, index) => [file, texts[index] ?? ""])), browsers);
}

/** One line of the check's output: `<file>:<line>: browser support: <feature> ...`. */
export function formatFinding({ file, line, feature, lacking, added, seen }: Finding): string {
  const never = added === undefined ? "which it never had" : `added in ${added}`;
  const since = seen === undefined ? never : `seen not applied there: ${seen}`;
  return `${file}:${line}: browser support: ${feature} is not in ${lacking} (${since})`;
}
