import { execFile } from "node:child_process";
import { readFile, stat, utimes } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { BLOCK_END, BLOCK_START, judgeMockup } from "./mockup-tokens.ts";
import { aWorkspace, removeWorkspaces } from "./testing/workspace-builder.ts";
import { findLiterals, TOKENS_FILE } from "./tokens-only.ts";

// Examples, on a fictional case.
const STYLESHEET = "apps/web/src/page.css";
const TOKENS = ":root {\n  --bg: #fbf3f0;\n  --radius: 14px;\n}\n";
const MOCKUP = "mockups/m1.html";
const WRITTEN_BEFORE = new Date("2026-01-05T09:00:00Z");

const mockupCarrying = (tokens: string) =>
  `<style>\n${BLOCK_START}\n${tokens.trim()}\n${BLOCK_END}\n.app { color: var(--bg); }\n</style>\n`;

/** The messages of the check on one stylesheet, each after its line. */
function refusalsOf(css: string, file = STYLESHEET): readonly string[] {
  return findLiterals(new Map([[file, css]])).map(({ line, message }) => `${line}: ${message}`);
}

const refusalOf = (property: string, kind: string, literal: string) =>
  `1: ${property} holds the literal ${kind} ${literal}: only ${TOKENS_FILE} holds one, the others read its tokens`;

describe("a stylesheet other than the tokens", () => {
  it.each([
    ["a hexadecimal colour", "a { color: #2c1a2e; }", "color", "#2c1a2e"],
    ["rgb()", "a { color: rgb(44, 26, 46); }", "color", "rgb"],
    ["a function seldom written, hwb()", "a { color: hwb(294 10% 82%); }", "color", "hwb"],
    ["a function in capitals", "a { color: HSLA(294, 28%, 14%, .5); }", "color", "HSLA"],
    ["a colour in a font", "a { font: 14px #2c1a2e; }", "font", "#2c1a2e"],
    ["a colour in a font family", "a { font-family: #2c1a2e; }", "font-family", "#2c1a2e"],
    ["a colour in a radius", "a { border-radius: #2c1a2e; }", "border-radius", "#2c1a2e"],
    [
      "a colour beside a token",
      "a { background: linear-gradient(var(--bg), #fff); }",
      "background",
      "#fff",
    ],
    ["a colour a token falls back on", "a { color: var(--fg, #000); }", "color", "#000"],
    ["a colour in a custom property", "a { --state: #1f7a55; }", "--state", "#1f7a55"],
  ])("AC2: is refused %s", (_what, css, property, literal) => {
    expect(refusalsOf(css)).toEqual([refusalOf(property, "colour", literal)]);
  });

  it.each([
    ["in a border", "a { border: 1px solid Plum; }", "border", "Plum"],
    ["in a shadow", "a { box-shadow: 0 1px 2px black; }", "box-shadow", "black"],
    [
      "mixed with a token",
      "a { color: color-mix(in srgb, var(--fg) 58%, black); }",
      "color",
      "black",
    ],
    [
      "in a gradient, whatever the property",
      "a { mask-image: linear-gradient(black, transparent); }",
      "mask-image",
      "black",
    ],
    ["in a custom property, whose use is unknown", "a { --state: tan; }", "--state", "tan"],
  ])("AC2: is refused the name of a colour %s", (_where, css, property, literal) => {
    expect(refusalsOf(css)).toEqual([refusalOf(property, "colour name", literal)]);
  });

  it("AC2: is refused a colour written with its numbers in a property that takes none", () => {
    expect(refusalsOf("a { text-box-edge: #2c1a2e; }")).toEqual([
      refusalOf("text-box-edge", "colour", "#2c1a2e"),
    ]);
  });

  it.each([
    ["a family in quotes", 'a { font-family: "DM Sans"; }', '"DM Sans"'],
    ["a family without quotes", "a { font-family: Georgia; }", "Georgia"],
    ["a generic family", "a { font-family: sans-serif; }", "sans-serif"],
    ["a family after a token", "a { font-family: var(--font), system-ui; }", "system-ui"],
    ["a family a token falls back on", "a { font-family: var(--font, serif); }", "serif"],
  ])("AC2: is refused %s", (_what, css, literal) => {
    expect(refusalsOf(css)).toEqual([refusalOf("font-family", "font family", literal)]);
  });

  it.each([
    ["a family in the font shorthand", "a { font: 14px/1.45 system-ui, sans-serif; }", "system-ui"],
    [
      "a quoted family in the font shorthand",
      "a { FONT: italic bold 14px 'DM Sans'; }",
      "'DM Sans'",
    ],
    ["a font of the system", "a { font: caption; }", "caption"],
  ])("AC2: is refused %s", (_what, css, literal) => {
    expect(refusalsOf(css)).toEqual([refusalOf("font", "font", literal)]);
  });

  it.each([
    ["a radius in pixels", "a { border-radius: 4px; }", "border-radius", "4px"],
    ["a radius as a percentage", "a { border-radius: 50%; }", "border-radius", "50%"],
    [
      "a radius beside a token",
      "a { border-radius: var(--radius) 6px 0 0; }",
      "border-radius",
      "6px",
    ],
    [
      "the radius of one corner",
      "a { border-top-left-radius: .5rem; }",
      "border-top-left-radius",
      ".5rem",
    ],
    [
      "the radius of a logical corner",
      "a { border-start-end-radius: 2em; }",
      "border-start-end-radius",
      "2em",
    ],
    [
      "a radius under a vendor's prefix",
      "a { -webkit-border-radius: 4px; }",
      "-webkit-border-radius",
      "4px",
    ],
    [
      "the radius of one corner under a vendor's prefix",
      "a { -moz-border-radius-topleft: 4px; }",
      "-moz-border-radius-topleft",
      "4px",
    ],
    [
      "a length added to a token",
      "a { border-radius: calc(var(--radius) + 2px); }",
      "border-radius",
      "2px",
    ],
  ])("AC2: is refused %s", (_what, css, property, literal) => {
    expect(refusalsOf(css)).toEqual([refusalOf(property, "radius", literal)]);
  });

  it.each([
    ["a token", "a { color: var(--fg); background: var(--bg); border: 1px solid var(--line); }"],
    ["a token in color-mix()", "a { color: color-mix(in srgb, var(--c) 58%, var(--fg)); }"],
    ["a token in calc()", "a { border-radius: calc(var(--radius) * 2) calc(var(--radius) / 2); }"],
    ["a font token", "a { font-family: var(--font); font: 600 14px/1.4 var(--font-display); }"],
    ["an inherited font", "a { font: inherit; font-family: inherit; }"],
    ["the keywords of the font shorthand", "a { font: normal 14px var(--font); }"],
    ["the keywords every property takes", "a { font-family: unset; font: revert-layer; }"],
    ["no radius", "a { border-radius: 0; border-top-left-radius: 0px; }"],
    [
      "colours that are not literal",
      "a { color: inherit; background: transparent; fill: currentColor; }",
    ],
    [
      "a custom property that reads a token",
      "a { --state: var(--good); border-color: var(--state); }",
    ],
    ["a custom property that is no colour, font or radius", "a { --w: 67%; width: var(--w); }"],
    ["a comment", "a { /* color: #fff; */ margin: 0; /* red */ }"],
    ["a text", 'a::before { content: "red #fff"; }'],
    ["an escape in a text", 'a::before { content: "\\201C"; color: var(--fg); }'],
    ["an address", "a { background: url(plum.svg#fff) var(--bg), url('red.png'); }"],
    [
      "lengths that are no radius",
      "a { border: 1px solid var(--line); padding: 4px; outline-offset: 2px; }",
    ],
    ["an area of a grid named as a colour", "a { grid-area: tan; }"],
    ["an animation named as a colour", "a { animation: pink 1s; }"],
    ["the name of an animation", "a { animation-name: gold; }"],
    ["a counter named as a colour", "a { counter-reset: gold; }"],
    ["a view transition named as a colour", "a { view-transition-name: linen; }"],
    ["a container named as a colour", "a { container-name: snow; }"],
    ["a transition of a colour", "a { transition: color .2s, background-color .2s; }"],
    ["a selector", "#fff, .red, a[title='#000'] { margin: 0; }"],
    [
      "the face that gives a font its name",
      '@font-face { font-family: "Example Sans"; src: url(example.woff2); }',
    ],
  ])("AC2: may hold %s", (_what, css) => {
    expect(refusalsOf(css)).toEqual([]);
  });

  it("AC2: is refused a literal on its own line, also in a declaration written over several lines", () => {
    const css =
      "a {\n  margin: 0;\n  background:\n    var(--bg),\n    #fff;\n}\n@media (min-width: 40em) {\n  a { color: red; }\n}\n";

    expect(refusalsOf(css)).toEqual([
      `3: background holds the literal colour #fff: only ${TOKENS_FILE} holds one, the others read its tokens`,
      `8: color holds the literal colour name red: only ${TOKENS_FILE} holds one, the others read its tokens`,
    ]);
  });

  it("AC2: is refused each kind of literal a declaration holds", () => {
    expect(refusalsOf("a { font: 14px Georgia; }\nb { border-radius: 4px; color: #000; }")).toEqual(
      [
        refusalOf("font", "font", "Georgia"),
        `2: border-radius holds the literal radius 4px: only ${TOKENS_FILE} holds one, the others read its tokens`,
        `2: color holds the literal colour #000: only ${TOKENS_FILE} holds one, the others read its tokens`,
      ],
    );
  });

  it.each([
    ["a radius", "a { --corner: 4px; }\nb { border-radius: var(--corner); }", "radius", "4px"],
    [
      "a font family",
      "a { --text: Georgia; }\nb { font-family: var(--text); }",
      "font family",
      "Georgia",
    ],
    ["a font", "a { --text: 14px Georgia; }\nb { font: var(--text); }", "font", "Georgia"],
  ])("AC2: is refused %s in a custom property that is read as one", (_what, css, kind, literal) => {
    const property = css.slice(4, css.indexOf(":"));

    expect(refusalsOf(css)).toEqual([refusalOf(property, kind, literal)]);
  });

  it("AC2: is refused a radius in a custom property that another stylesheet reads as one, through a second custom property", () => {
    const findings = findLiterals(
      new Map([
        ["apps/web/src/card.css", "a { --corner: 4px; }"],
        ["apps/web/src/page.css", "a { --round: var(--corner); border-radius: var(--round); }"],
      ]),
    );

    expect(findings).toEqual([
      {
        file: "apps/web/src/card.css",
        line: 1,
        message: `--corner holds the literal radius 4px: only ${TOKENS_FILE} holds one, the others read its tokens`,
      },
    ]);
  });

  it("AC2: is refused a token of the tokens file it declares again, whatever the value", () => {
    const findings = findLiterals(
      new Map([
        [TOKENS_FILE, TOKENS],
        [STYLESHEET, "a { --chrome: 0; }\n:root {\n  --radius: 4px;\n  --bg: var(--surface);\n}\n"],
      ]),
    );

    expect(findings).toEqual([
      {
        file: STYLESHEET,
        line: 3,
        message: `--radius is a token of ${TOKENS_FILE}: only that file declares it, the others read it`,
      },
      {
        file: STYLESHEET,
        line: 4,
        message: `--bg is a token of ${TOKENS_FILE}: only that file declares it, the others read it`,
      },
    ]);
  });

  it("AC2: is refused a value written with an escape, which hides what it holds", () => {
    expect(refusalsOf("a { margin: 0; }\nb { color: \\72 ed; }")).toEqual([
      "2: color holds an escape (a backslash outside a text), so the check cannot read its value: write it without one",
    ]);
  });

  it("is refused, on its line, when it is not CSS", () => {
    expect(refusalsOf("a { color: var(--fg); }\nb { color: var(--fg);")).toEqual([
      "2: this stylesheet is not CSS: Unclosed block",
    ]);
  });
});

describe("a mockup", () => {
  const BLOCK = `${BLOCK_START}\n${TOKENS.trim()}\n${BLOCK_END}`;
  const declaredOutside = (token: string) =>
    `${token} is a token of ${TOKENS_FILE}: a mockup declares it only in its copy of that file`;
  const SECOND_COPY = "this mockup holds a second copy of the tokens: a mockup holds exactly one";

  it.each([
    [
      "after its copy of the tokens",
      `<style>\n${BLOCK}\n:root { --radius: 4px; }\n</style>\n`,
      { line: 8, message: declaredOutside("--radius") },
    ],
    [
      "before its copy of the tokens",
      `<style>\n.app { --bg : #ffffff; }\n${BLOCK}\n</style>\n`,
      { line: 2, message: declaredOutside("--bg") },
    ],
    [
      "in a second copy of the tokens",
      `<style>\n${BLOCK}\n</style>\n<style>\n${BLOCK}\n</style>\n`,
      { line: 10, message: SECOND_COPY },
    ],
    [
      "in a second copy that hides the first in a comment",
      `<!--\n${BLOCK}\n-->\n<style>\n${BLOCK}\n</style>\n`,
      { line: 10, message: SECOND_COPY },
    ],
  ])("AC3: is refused a token it declares %s", (_where, html, refusal) => {
    expect(judgeMockup(html, TOKENS)).toEqual([refusal]);
  });

  it("AC3: is refused a copy of the tokens that is not in its style", () => {
    const html = `<style>\n.app { color: var(--bg); }\n</style>\n<!--\n${BLOCK}\n-->\n`;

    expect(judgeMockup(html, TOKENS)).toEqual([
      {
        line: 5,
        message: `the copy of ${TOKENS_FILE} this mockup carries is not in a \`<style>\` element, so the mockup does not use it`,
      },
    ]);
  });

  it("AC3: has no copy of the tokens when the comment that ends it comes before the one that starts it", () => {
    const html = `<style>\n${BLOCK_END}\n${BLOCK_START}\n${TOKENS.trim()}\n</style>\n`;

    expect(judgeMockup(html, TOKENS)).toEqual([
      {
        line: 1,
        message: `this mockup has no copy of ${TOKENS_FILE} between the comments "${BLOCK_START}" and "${BLOCK_END}" of its style`,
      },
    ]);
  });

  it("AC3: may declare, outside its copy of the tokens, a custom property that is no token", () => {
    const html = `<style>\n${BLOCK}\n:root { --chrome-bg: #eef0f2; }\n.bar { --w: 67%; width: var(--bg); }\n</style>\n`;

    expect(judgeMockup(html, TOKENS)).toEqual([]);
  });
});

describe("the command", () => {
  afterEach(removeWorkspaces);

  const MAIN = fileURLToPath(new URL("./tokens-main.ts", import.meta.url));
  const WRITE = fileURLToPath(new URL("./write-mockup-tokens.ts", import.meta.url));

  // As the command of the architecture check is run: the run ends with the test that asked for it.
  function runIn(
    root: string,
    main: string,
    signal: AbortSignal,
  ): Promise<{ code: number; output: string }> {
    return new Promise((resolve, reject) => {
      execFile(process.execPath, [main], { cwd: root, signal }, (error, stdout, stderr) => {
        if (error === null) {
          resolve({ code: 0, output: stdout + stderr });
        } else if (typeof error.code === "number") {
          resolve({ code: error.code, output: stdout + stderr });
        } else {
          reject(error);
        }
      });
    });
  }

  it("AC2: fails and names the file and the line of a literal colour, font and radius", async ({
    signal,
  }) => {
    const root = await aWorkspace()
      .withFile(TOKENS_FILE, TOKENS)
      .withFile(
        STYLESHEET,
        "body {\n  background: #fbf3f0;\n  font-family: Georgia, serif;\n  border-radius: 14px;\n}\n",
      )
      // What a build and an installed package hold is not the project's.
      .withFile("apps/web/dist/assets/index.css", "body { color: #000; }")
      .withFile("packages/ui/node_modules/example/index.css", "body { color: #000; }")
      .write();

    expect(await runIn(root, MAIN, signal)).toEqual({
      code: 1,
      output: [
        `${STYLESHEET}:2: tokens: background holds the literal colour #fbf3f0: only ${TOKENS_FILE} holds one, the others read its tokens`,
        `${STYLESHEET}:3: tokens: font-family holds the literal font family Georgia: only ${TOKENS_FILE} holds one, the others read its tokens`,
        `${STYLESHEET}:4: tokens: border-radius holds the literal radius 14px: only ${TOKENS_FILE} holds one, the others read its tokens`,
        "",
      ].join("\n"),
    });
  });

  it("AC2: fails and names a stylesheet that is not a `.css` file, which the check does not read", async ({
    signal,
  }) => {
    const root = await aWorkspace()
      .withFile(TOKENS_FILE, TOKENS)
      .withFile("apps/web/src/page.pcss", "body { color: #000; }")
      .withFile("packages/ui/src/card.scss", "a { color: var(--bg); }")
      .withFile("apps/web/dist/assets/index.less", "body { color: #000; }")
      .withFile("packages/ui/node_modules/example/index.styl", "body\n  color #000")
      .write();

    expect(await runIn(root, MAIN, signal)).toEqual({
      code: 1,
      output: [
        "apps/web/src/page.pcss:1: tokens: this stylesheet is not a `.css` file: the stylesheets of the repository are `.css` files, so that the tokens check reads them",
        "packages/ui/src/card.scss:1: tokens: this stylesheet is not a `.css` file: the stylesheets of the repository are `.css` files, so that the tokens check reads them",
        "",
      ].join("\n"),
    });
  });

  it("AC2, AC3: passes and prints nothing when the stylesheets read the tokens and the mockup carries them", async ({
    signal,
  }) => {
    const root = await aWorkspace()
      .withFile(TOKENS_FILE, TOKENS)
      .withFile(STYLESHEET, "body { background: var(--bg); border-radius: var(--radius); }\n")
      .withFile(MOCKUP, mockupCarrying(TOKENS))
      // The archive of the directions carries no tokens.
      .withFile("mockups/directions.html", "<style>:root { --bg: #ffffff; }</style>\n")
      // Nor does a file that is no page.
      .withFile("mockups/notes.md", "An example of notes kept beside the mockups.\n")
      .write();

    expect(await runIn(root, MAIN, signal)).toEqual({ code: 0, output: "" });
  });

  it("AC3: fails and names the mockup whose tokens differ from the tokens file", async ({
    signal,
  }) => {
    const root = await aWorkspace()
      .withFile(TOKENS_FILE, TOKENS)
      .withFile(MOCKUP, mockupCarrying(TOKENS.replace("#fbf3f0", "#ffffff")))
      .write();

    expect(await runIn(root, MAIN, signal)).toEqual({
      code: 1,
      output: `${MOCKUP}:2: tokens: the tokens of this mockup differ from ${TOKENS_FILE}: change that file, then run \`pnpm mockups:tokens\`\n`,
    });
  });

  it("AC3: fails and names the mockup that carries no tokens", async ({ signal }) => {
    const root = await aWorkspace()
      .withFile(TOKENS_FILE, TOKENS)
      .withFile(MOCKUP, "<style>\n:root { --bg: #fbf3f0; }\n</style>\n")
      .write();

    expect(await runIn(root, MAIN, signal)).toEqual({
      code: 1,
      output: `${MOCKUP}:1: tokens: this mockup has no copy of ${TOKENS_FILE} between the comments "${BLOCK_START}" and "${BLOCK_END}" of its style\n`,
    });
  });

  it("AC3: fails in one line when the mockups have no tokens file to copy", async ({ signal }) => {
    const root = await aWorkspace().withFile(MOCKUP, mockupCarrying(TOKENS)).write();

    expect(await runIn(root, MAIN, signal)).toEqual({
      code: 1,
      output: `${TOKENS_FILE}: this file is missing, and the mockups copy it\n`,
    });
  });

  it("AC3: the writing command gives the mockup the tokens of the tokens file, and changes nothing else", async ({
    signal,
  }) => {
    const changed = TOKENS.replace("#fbf3f0", "#ffffff");
    const root = await aWorkspace()
      .withFile(TOKENS_FILE, changed)
      .withFile(MOCKUP, mockupCarrying(TOKENS))
      .write();

    expect(await runIn(root, WRITE, signal)).toEqual({ code: 0, output: "" });

    expect(await readFile(join(root, MOCKUP), "utf8")).toBe(mockupCarrying(changed));
    expect(await runIn(root, MAIN, signal)).toEqual({ code: 0, output: "" });
  });

  it("AC3: the writing command fails and names the mockup it cannot write, with what it lacks", async ({
    signal,
  }) => {
    const damaged = mockupCarrying(TOKENS).replace(BLOCK_END, "/* tokens: the end */");
    const root = await aWorkspace()
      .withFile(TOKENS_FILE, TOKENS)
      .withFile(MOCKUP, damaged)
      .withFile("mockups/m2.html", "<style>\n.app { color: var(--bg); }\n</style>\n")
      .write();

    expect(await runIn(root, WRITE, signal)).toEqual({
      code: 1,
      output: [
        `${MOCKUP}: the tokens cannot be written in this mockup: it lacks the comment "${BLOCK_END}" after the one that starts its copy of ${TOKENS_FILE}`,
        `mockups/m2.html: the tokens cannot be written in this mockup: it lacks the comments "${BLOCK_START}" and "${BLOCK_END}" around its copy of ${TOKENS_FILE}`,
        "",
      ].join("\n"),
    });
  });

  it("AC3: the writing command leaves untouched a mockup that carries the tokens of the tokens file", async ({
    signal,
  }) => {
    const root = await aWorkspace()
      .withFile(TOKENS_FILE, TOKENS)
      .withFile(MOCKUP, mockupCarrying(TOKENS))
      .write();
    await utimes(join(root, MOCKUP), WRITTEN_BEFORE, WRITTEN_BEFORE);

    expect(await runIn(root, WRITE, signal)).toEqual({ code: 0, output: "" });

    expect((await stat(join(root, MOCKUP))).mtime).toEqual(WRITTEN_BEFORE);
  });
});
