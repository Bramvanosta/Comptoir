import { readFile } from "node:fs/promises";
import { join } from "node:path";

/**
 * The tokens of Prune A as its build writes them from `docs/design/prune-a/build/tokens.mjs`, by
 * their path from the root of the repository.
 */
export const PRUNE_TOKENS_SOURCE = "docs/design/prune-a/system/project/tokens.json";

type Themed = string | { readonly light: string; readonly dark: string };
type Token = { readonly name: string; readonly value: Themed };
type Style = {
  readonly name: string;
  readonly fontSize: string;
  readonly lineHeight: string;
  readonly fontWeight: number;
  readonly letterSpacing?: string;
};

/** The shape of the tokens of Prune A that the application reads. */
export type PruneTokens = {
  readonly color: { readonly tokens: readonly Token[] };
  readonly type: {
    readonly families: { readonly ui: string; readonly display: string };
    readonly groups: readonly { readonly family: string; readonly styles: readonly Style[] }[];
  };
  readonly spacing: { readonly tokens: readonly Token[] };
  readonly radius: { readonly tokens: readonly Token[] };
  readonly size: { readonly tokens: readonly Token[] };
  readonly shadow: { readonly tokens: readonly Token[] };
};

// What only the mockups draw: the system draws the window, its shadow and its buttons.
const MOCKUP_ONLY = /^(?:traffic-|shadow-window$)/;
// The application serves Bricolage Grotesque itself, as a variable font of that name.
const SERVED_DISPLAY_FAMILY = '"Bricolage Grotesque Variable"';

// The light values on the root and on what forces them.
const LIGHT_SELECTOR = ':root, [data-theme="light"]';
// The dark values on a screen whose system is in dark, unless forced light; paper stays light.
const DARK_OF_THE_SYSTEM =
  '@media screen and (prefers-color-scheme: dark) {\n  :root:not([data-theme="light"]) {';
const DARK_FORCED = '[data-theme="dark"] {';

/**
 * The same dark declarations twice: under the query of the system on the root, which a forced light
 * theme leaves out and a printed page never matches, then under the attribute that forces them. The
 * WebKit of macOS 10.13 has the query and always answers light there, which has no dark appearance.
 */
function darkOnly(declarations: readonly string[]): string[] {
  const nested = declarations.map((declaration) => `  ${declaration}`);
  return [DARK_OF_THE_SYSTEM, ...nested, "  }", "}", DARK_FORCED, ...declarations, "}"];
}

const HEADER = `/* The design tokens of Comptoir, Prune A (docs/decisions.md, "Prune A for the macOS application").
   Written by \`pnpm tokens:write\` from ${PRUNE_TOKENS_SOURCE}, never by hand: \`pnpm check\` compares them.
   The only stylesheet that holds a literal colour, font or radius: \`pnpm check\` refuses one anywhere else.
   The dark values apply on a screen when the system is in dark (prefers-color-scheme), unless [data-theme="light"] forces
   the light ones, and under [data-theme="dark"], which the gallery and the tests use to force them; paper stays light. */`;

// What the application keeps of its own beside Prune A (docs/design/prune-a/redesign.md, 3.1).
const APPLICATION = `/* What the application keeps of its own. */
:root {
  /* the primary button under the pointer, a state Prune A does not draw: the accent at 85% over the surface */
  --accent-hover: #58415a;
  /* the text of a danger button: Prune A's white, which its dark red is too light to hold */
  --on-bad: var(--on-accent-fixed);
  /* the printed sheet, read on paper far from the screen: its ink, its secondary texts, its dotted line,
     and the sheet laid on the page */
  --print-fg: #111111; --print-sub: #6a5a66; --print-muted: #555555; --print-line: #999999;
  --shadow-print: 0 10px 30px -12px rgba(0,0,0,.3);
  /* a label laid on the screen as it prints (CPT-26.9): its paper, and its edge and shadow */
  --print-paper: #ffffff;
  --shadow-label: 0 0 0 1px var(--line), 0 2px 8px rgba(0,0,0,.08);
  /* the focus ring of every control, its gap, and the ring of a control on the side colour */
  --focus-ring: 2px solid var(--focus); --focus-ring-offset: 2px;
  --focus-ring-on-side: 2px solid var(--side-fg);
  /* the ring of a control on the material of the menu, a popover's, in the blue of the system */
  --focus-ring-system: 2px solid var(--menu-highlight);
  /* the corners of the hue dot of a category in the sidebar, Prune A's three points */
  --radius-dot: 3px;
  /* the font of a key of the catalogue, written as code */
  --font-mono: ui-monospace, Menlo, monospace;
  /* the weight and the tracking of every title and figure in Bricolage Grotesque */
  --font-display-weight: 800; --font-display-tracking: -.02em;
  /* the layer of what opens over the page, above anything a screen stacks with a z-index of its own */
  --layer-overlay: 1000;
}
${darkOnly(["  --accent-hover: #ceacbf;", "  --on-bad: var(--on-accent);"]).join("\n")}
`;

const declaration = (name: string, value: string) => `  --${name}: ${value};`;

function themed(tokens: readonly Token[], theme: "light" | "dark"): string[] {
  return tokens
    .filter((token) => !MOCKUP_ONLY.test(token.name))
    .flatMap((token) => {
      if (typeof token.value === "string") {
        return theme === "light" ? [declaration(token.name, token.value)] : [];
      }
      return [declaration(token.name, token.value[theme])];
    });
}

function plain(tokens: readonly Token[]): string[] {
  return tokens
    .filter((token) => !MOCKUP_ONLY.test(token.name))
    .map((token) =>
      declaration(token.name, typeof token.value === "string" ? token.value : token.value.light),
    );
}

function typeStyles(type: PruneTokens["type"]): string[] {
  return type.groups.flatMap((group) =>
    group.styles.flatMap((style) => [
      declaration(`${style.name}-size`, style.fontSize),
      declaration(`${style.name}-leading`, style.lineHeight),
      declaration(`${style.name}-weight`, String(style.fontWeight)),
      declaration(`${style.name}-tracking`, style.letterSpacing ?? "normal"),
      declaration(`${style.name}-family`, `var(--font-${group.family})`),
    ]),
  );
}

/** The stylesheet of the tokens of the application, written from the tokens of Prune A. */
export function tokensCss(tokens: PruneTokens): string {
  const colours = [...tokens.color.tokens, ...tokens.shadow.tokens];
  const light = [`${LIGHT_SELECTOR} {`, "  color-scheme: light;", ...themed(colours, "light"), "}"];
  const dark = darkOnly(["  color-scheme: dark;", ...themed(colours, "dark")]);
  const shared = [
    ":root {",
    ...plain(tokens.spacing.tokens),
    ...plain(tokens.radius.tokens),
    ...plain(tokens.size.tokens),
    declaration("font-ui", tokens.type.families.ui),
    declaration("font-display", `${SERVED_DISPLAY_FAMILY}, ${tokens.type.families.display}`),
    ...typeStyles(tokens.type),
    "}",
  ];
  return [HEADER, light.join("\n"), dark.join("\n"), shared.join("\n"), APPLICATION].join("\n");
}

function isPruneTokens(value: unknown): value is PruneTokens {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  return ["color", "type", "spacing", "radius", "size", "shadow"].every((group) => group in value);
}

/**
 * The tokens of Prune A, read from their source in the repository at `root`; none when the
 * repository has no such source, whose tokens file is then its own.
 */
export async function readPruneTokens(root: string): Promise<PruneTokens | undefined> {
  const text = await readFile(join(root, PRUNE_TOKENS_SOURCE), "utf8").catch(() => undefined);
  if (text === undefined) {
    return undefined;
  }
  const parsed: unknown = JSON.parse(text);
  if (!isPruneTokens(parsed)) {
    throw new Error(`${PRUNE_TOKENS_SOURCE}: these are not the tokens of Prune A`);
  }
  return parsed;
}
