import { fileURLToPath } from "node:url";
import type { SupportBlock } from "@mdn/browser-compat-data";
import { afterEach, describe, expect, it } from "vitest";
import { aWorkspace, removeWorkspaces } from "../architecture/testing/workspace-builder.ts";
import { checkStylesheets } from "./check-stylesheets.ts";
import { type Described, lackIn } from "./compat-data.ts";
import { findUnsupported, findUnsupportedIn, formatFinding } from "./stylesheets.ts";
import { targetBrowsersOf } from "./target.ts";

// Examples, on a fictional case.
const STYLESHEET = "apps/web/src/menu/menu.css";
const OTHER_STYLESHEET = "packages/ui/src/card/card.css";
const SAFARI = targetBrowsersOf("safari >= 13.1");

/** The features the check finds in one stylesheet, each after its line. */
function featuresIn(css: string): readonly string[] {
  return findUnsupported(new Map([[STYLESHEET, css]]), SAFARI).map(
    ({ file, line, feature }) => `${file}:${line}: ${feature}`,
  );
}

describe("a stylesheet read against Safari 13.1", () => {
  it.each([
    [
      "a gap in a flex container",
      ".menu {\n  display: flex;\n  gap: 8px;\n}",
      ".menu {\n  display: flex;\n  margin: 8px;\n}",
      3,
      "css.properties.gap.flex_context",
    ],
    [
      "a gap in a rule that says no display",
      ".menu {\n  gap: 8px;\n}",
      ".menu {\n  margin: 8px;\n}",
      2,
      "css.properties.gap.flex_context",
    ],
    [
      "a row gap in an inline flex container",
      ".menu {\n  display: inline-flex;\n  row-gap: 8px;\n}",
      ".menu {\n  display: inline-flex;\n}",
      3,
      "css.properties.row-gap.flex_context",
    ],
    ["inset", ".menu {\n  inset: 0;\n}", ".menu {\n  top: 0;\n}", 2, "css.properties.inset"],
    [":has()", ".menu:has(input) {\n}", ".menu input {\n}", 1, "css.selectors.has"],
    [
      ":focus-visible",
      "a {}\n.menu:focus-visible {\n}",
      "a {}\n.menu:focus {\n}",
      2,
      "css.selectors.focus-visible",
    ],
    [":is()", ":is(.menu, .card) a {\n}", ".menu a, .card a {\n}", 1, "css.selectors.is"],
    [
      "dvh",
      ".menu {\n  height: 100dvh;\n}",
      ".menu {\n  height: 100vh;\n}",
      2,
      "css.types.length.viewport_percentage_units_dynamic",
    ],
    [
      "color-mix()",
      ".menu {\n  color: color-mix(in srgb, var(--ink) 60%, var(--paper));\n}",
      ".menu {\n  color: var(--ink-soft);\n}",
      2,
      "css.types.color.color-mix",
    ],
    [
      "color-mix() in a custom property",
      ":root {\n  --ink-soft: color-mix(in srgb, var(--ink) 60%, var(--paper));\n}",
      ":root {\n  --ink-soft: var(--ink);\n}",
      2,
      "css.types.color.color-mix",
    ],
    [
      "a media query in range syntax",
      "@media (width <= 760px) {\n}",
      "@media (max-width: 760px) {\n}",
      1,
      "css.at-rules.media.range_syntax",
    ],
    [
      "field-sizing",
      "textarea {\n  field-sizing: content;\n}",
      "textarea {\n  resize: none;\n}",
      2,
      "css.properties.field-sizing",
    ],
    [
      "scrollbar-width",
      ".strip {\n  scrollbar-width: none;\n}",
      ".strip::-webkit-scrollbar {\n  display: none;\n}",
      2,
      "css.properties.scrollbar-width",
    ],
    [
      "aspect-ratio",
      ".menu {\n  aspect-ratio: 1;\n}",
      ".menu {\n  height: 1rem;\n}",
      2,
      "css.properties.aspect-ratio",
    ],
    [
      "a logical border width",
      ".menu {\n  border-inline-width: 0;\n}",
      ".menu {\n  border-right-width: 0;\n  border-left-width: 0;\n}",
      2,
      "css.properties.border-inline-width",
    ],
    [
      "the value start in a flex container",
      ".menu {\n  display: flex;\n  justify-content: start;\n}",
      ".menu {\n  display: flex;\n  justify-content: flex-start;\n}",
      3,
      "css.properties.justify-content.start",
    ],
    [
      "the value start of align-self",
      ".menu > a {\n  align-self: start;\n}",
      ".menu > a {\n  align-self: flex-start;\n}",
      2,
      "css.properties.align-self.start",
    ],
    [
      "overflow-wrap anywhere",
      ".menu {\n  overflow-wrap: anywhere;\n}",
      ".menu {\n  word-break: break-word;\n}",
      2,
      "css.properties.overflow-wrap.anywhere",
    ],
    [
      "user-select without its prefix",
      ".menu {\n  user-select: none;\n}",
      ".menu {\n  -webkit-user-select: none;\n}",
      2,
      "css.properties.user-select",
    ],
    [
      "a property Safari removed by 13.1",
      ".menu {\n  -webkit-text-decorations-in-effect: none;\n}",
      ".menu {\n  text-decoration: none;\n}",
      2,
      "css.properties.-webkit-text-decorations-in-effect",
    ],
    [
      "a descriptor of a font face",
      "@font-face {\n  font-family: Example;\n  size-adjust: 90%;\n}",
      "@font-face {\n  font-family: Example;\n  font-display: swap;\n}",
      3,
      "css.at-rules.font-face.size-adjust",
    ],
    [
      "a media feature bounded by min-",
      "@media (min-resolution: 2dppx) {\n}",
      "@media (-webkit-min-device-pixel-ratio: 2) {\n}",
      1,
      "css.at-rules.media.resolution",
    ],
    [
      "a gap after a display: grid the rule then sets to flex",
      ".menu {\n  display: grid;\n  display: flex;\n  gap: 8px;\n}",
      ".menu {\n  display: flex;\n  display: grid;\n  gap: 8px;\n}",
      4,
      "css.properties.gap.flex_context",
    ],
    [
      "a gap of a grid a media query makes a flex container",
      ".menu {\n  display: grid;\n  gap: 8px;\n}\n@media (max-width: 760px) {\n  .menu {\n    display: flex;\n  }\n}",
      ".menu {\n  display: grid;\n  gap: 8px;\n}\n@media (max-width: 760px) {\n  .menu {\n    display: inline-grid;\n  }\n}",
      3,
      "css.properties.gap.flex_context",
    ],
    [
      "a column gap without columns",
      ".menu {\n  column-gap: 8px;\n}",
      ".menu {\n  columns: 2;\n  column-gap: 8px;\n}",
      2,
      "css.properties.column-gap.flex_context",
    ],
    [
      "background-clip: text without its prefix, which Safari 13.1 has only in part",
      ".menu {\n  background-clip: text;\n}",
      ".menu {\n  -webkit-background-clip: text;\n}",
      2,
      "css.properties.background-clip.text",
    ],
    [
      "mask without its prefix, which Safari 13.1 recognises and does not apply",
      ".menu {\n  mask: url(shape.svg);\n}",
      ".menu {\n  -webkit-mask: url(shape.svg);\n}",
      2,
      "css.properties.mask",
    ],
    [
      "a display of two keywords",
      ".menu {\n  display: block flex;\n}",
      ".menu {\n  display: flex;\n}",
      2,
      "css.properties.display.multi-keyword_values",
    ],
    ["a nested rule", ".menu {\n  & a {\n  }\n}", ".menu a {\n}", 2, "css.selectors.nesting"],
  ])(
    "AC1: refuses %s, naming the file, the line and the feature, and passes without it",
    (_what, css, without, line, feature) => {
      expect(featuresIn(css)).toContain(`${STYLESHEET}:${line}: ${feature}`);
      expect(featuresIn(without)).toEqual([]);
    },
  );

  it.each([
    ["display: grid", "grid"],
    ["display: inline-grid", "inline-grid"],
    ["display in capitals", "GRID"],
  ])("AC1: accepts a gap in a grid, %s", (_what, display) => {
    expect(
      featuresIn(`.menu {\n  display: ${display};\n  gap: 8px;\n  column-gap: 4px;\n}`),
    ).toEqual([]);
  });

  it("AC1: accepts a gap in a rule whose display another rule sets to grid, and only grid", () => {
    expect(featuresIn(".menu {\n  display: grid;\n}\n.menu {\n  gap: 8px;\n}")).toEqual([]);
  });

  it("AC1: accepts what Safari 13.1 has, the older names of what it lacks, the names of another vendor and the partial implementations taken", () => {
    const css = [
      "@media (prefers-reduced-motion: reduce) and (max-width: 760px) {",
      '  .menu:not(.card)::placeholder, .menu::-moz-placeholder, .menu[data-x=":has(a)"] {',
      "    display: grid;",
      "    grid-template-columns: repeat(2, minmax(0, 1fr));",
      "    width: clamp(10rem, 50vw, 30rem);",
      "    -webkit-user-select: none;",
      "    -webkit-font-smoothing: antialiased;",
      "    -webkit-nbsp-mode: space;",
      "    -moz-osx-font-smoothing: grayscale;",
      "    outline: 2px solid var(--focus);",
      "    scroll-padding-bottom: 4rem;",
      // A lack taken: the WebKit of High Sierra keeps the bounce (CPT-16).
      "    overscroll-behavior: none;",
      "    align-items: flex-start;",
      "    --space: 4px;",
      "    background: url(inset.png);",
      "  }",
      "}",
      "@keyframes appear {",
      "  from {",
      "    opacity: 0;",
      "  }",
      "}",
    ].join("\n");
    expect(featuresIn(css)).toEqual([]);
  });

  it("AC1: names each use on its own line, in each file", () => {
    const findings = findUnsupported(
      new Map([
        [STYLESHEET, ".menu {\n  inset: 0;\n}\n.card {\n  inset: 0;\n}"],
        [OTHER_STYLESHEET, "a:focus-visible {\n}"],
      ]),
      SAFARI,
    );
    expect(findings).toEqual([
      expect.objectContaining({ file: STYLESHEET, line: 2, feature: "css.properties.inset" }),
      expect.objectContaining({ file: STYLESHEET, line: 5, feature: "css.properties.inset" }),
      expect.objectContaining({
        file: OTHER_STYLESHEET,
        line: 1,
        feature: "css.selectors.focus-visible",
        lacking: "safari 13.1",
        added: "15.4",
      }),
    ]);
  });

  it("AC1: reads the target of the root package.json: a newer Safari has what 13.1 lacks", () => {
    const newer = targetBrowsersOf("safari >= 15.4");
    const css = ".menu:has(a) {\n  inset: 0;\n}\na:focus-visible {\n}";
    expect(findUnsupported(new Map([[STYLESHEET, css]]), newer)).toEqual([]);
  });
});

describe("a stylesheet read against Safari 11.1", () => {
  const HIGH_SIERRA = targetBrowsersOf("safari >= 11.1");

  it("CPT-46: refuses place-items, which the data gives Safari 11 and its WebKit does not apply in a grid, and passes the centring of a flex container", () => {
    const placed = ".badge {\n  display: inline-grid;\n  place-items: center;\n}";
    const flex =
      ".badge {\n  display: inline-flex;\n  align-items: center;\n  justify-content: center;\n}";
    const findings = findUnsupported(new Map([[STYLESHEET, placed]]), HIGH_SIERRA);
    expect(findings).toContainEqual(
      expect.objectContaining({
        line: 3,
        feature: "css.properties.place-items",
        lacking: "safari 11.1",
        seen: expect.stringContaining("CPT-46"),
      }),
    );
    expect(findings.map(formatFinding)).toContainEqual(
      expect.stringMatching(
        /:3: browser support: css.properties.place-items is not in safari 11.1 \(seen not applied there: /u,
      ),
    );
    expect(findUnsupported(new Map([[STYLESHEET, flex]]), HIGH_SIERRA)).toEqual([]);
  });

  it("CPT-46: refuses place-self and place-content as well, of the same shorthands", () => {
    const css =
      ".badge {\n  display: grid;\n  place-content: center;\n}\n.badge > a {\n  place-self: center;\n}";
    const features = findUnsupported(new Map([[STYLESHEET, css]]), HIGH_SIERRA).map(
      ({ feature }) => feature,
    );
    expect(features).toEqual(
      expect.arrayContaining(["css.properties.place-content", "css.properties.place-self"]),
    );
  });

  it("CPT-46: leaves place-items to a newer Safari, whose WebKit applies it", () => {
    const css = ".badge {\n  display: inline-grid;\n  place-items: center;\n}";
    expect(findUnsupported(new Map([[STYLESHEET, css]]), SAFARI)).toEqual([]);
  });
});

// The checkout these tests run in.
const REPOSITORY = fileURLToPath(new URL("../../../../", import.meta.url));

describe("the stylesheets of apps and packages", () => {
  it("CPT-23.17 AC1: use nothing Safari 13.1 lacks", async () => {
    expect(await findUnsupportedIn(REPOSITORY)).toEqual([]);
  });
});

/** A feature as the examples describe it, with the support given. */
function anExampleFeature(support: SupportBlock): Described {
  const compat = { source_file: "css/properties/example.json", support };
  return {
    prefix: undefined,
    alternativeName: undefined,
    isOfPrefixed: false,
    path: "css.properties.example",
    compat,
  };
}

describe("the support the data gives a browser", () => {
  it.each([
    [
      "a statement behind a flag",
      { safari: { version_added: "10", flags: [{ type: "preference", name: "Example" }] } },
    ],
    ["no statement for the browser", { chrome: { version_added: "1" } }],
  ] satisfies [string, SupportBlock][])("AC1: reads %s as a lack", (_what, support) => {
    expect(lackIn(anExampleFeature(support), SAFARI)).toEqual({
      browser: SAFARI[0],
      added: undefined,
    });
  });

  it("AC1: reads a statement without a flag, from an older version, as support", () => {
    expect(lackIn(anExampleFeature({ safari: { version_added: "10" } }), SAFARI)).toBeUndefined();
  });
});

// The repository of the examples, its target written once and two stylesheets: a flex gap and a
// `:has()` in the first, an `inset` in the second.
const MENU_CSS = ".menu {\n  gap: 8px;\n}\n.menu:has(a) {\n  display: block;\n}\n";
const CARD_CSS = ".card {\n  inset: 0;\n}\n";

describe("the stylesheets of a repository", () => {
  afterEach(removeWorkspaces);

  it("CPT-23.18 AC2: refuses each finding, with its file, its line and its feature, no allowlist holding one", async () => {
    const root = await aWorkspace()
      .withFile("package.json", JSON.stringify({ browserslist: "safari >= 13.1" }))
      .withFile(STYLESHEET, MENU_CSS)
      .withFile(OTHER_STYLESHEET, CARD_CSS)
      .write();
    expect(await checkStylesheets(root)).toEqual([
      `${STYLESHEET}:2: browser support: css.properties.gap.flex_context is not in safari 13.1 (added in 14.1)`,
      `${STYLESHEET}:4: browser support: css.selectors.has is not in safari 13.1 (added in 15.4)`,
      `${OTHER_STYLESHEET}:2: browser support: css.properties.inset is not in safari 13.1 (added in 14.1)`,
    ]);
  });

  it("passes the stylesheets that use only what Safari 13.1 has", async () => {
    const root = await aWorkspace()
      .withFile("package.json", JSON.stringify({ browserslist: "safari >= 13.1" }))
      .withFile(STYLESHEET, ".menu {\n  display: grid;\n  gap: 8px;\n}\n")
      .write();
    expect(await checkStylesheets(root)).toEqual([]);
  });
});
