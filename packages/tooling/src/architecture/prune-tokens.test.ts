import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { checkTokens } from "./check-tokens.ts";
import {
  PRUNE_TOKENS_SOURCE,
  type PruneTokens,
  readPruneTokens,
  tokensCss,
} from "./prune-tokens.ts";
import { aWorkspace, removeWorkspaces } from "./testing/workspace-builder.ts";
import { TOKENS_FILE } from "./tokens-only.ts";

// Examples, on a fictional case: a few tokens shaped as Prune A writes them.
const TOKENS: PruneTokens = {
  color: {
    tokens: [
      { name: "bg", value: { light: "#fbf4f1", dark: "#1b1220" } },
      { name: "status-online", value: "#1f7a55" },
      { name: "traffic-close", value: "#ff5f57" },
    ],
  },
  type: {
    families: { ui: "-apple-system, sans-serif", display: '"Bricolage Grotesque", sans-serif' },
    groups: [
      {
        family: "ui",
        styles: [{ name: "body", fontSize: "13px", lineHeight: "19px", fontWeight: 400 }],
      },
    ],
  },
  spacing: { tokens: [{ name: "space-8", value: "8px" }] },
  radius: { tokens: [{ name: "radius-6", value: "6px" }] },
  size: { tokens: [{ name: "size-control", value: "28px" }] },
  shadow: {
    tokens: [
      { name: "shadow-menu", value: "0 1px 2px rgba(0,0,0,.2)" },
      { name: "shadow-window", value: "0 20px 60px rgba(0,0,0,.4)" },
    ],
  },
};

const ROOT = fileURLToPath(new URL("../../../../", import.meta.url));

afterEach(removeWorkspaces);

describe("the tokens written from Prune A", () => {
  const css = tokensCss(TOKENS);

  it("CPT-25.1 AC1: hold the light values on the root and the dark ones under the dark theme", () => {
    expect(css).toContain(
      ':root, [data-theme="light"] {\n  color-scheme: light;\n  --bg: #fbf4f1;\n  --status-online: #1f7a55;',
    );
    expect(css).toContain('[data-theme="dark"] {\n  color-scheme: dark;\n  --bg: #1b1220;\n');
    expect(css).not.toContain(
      "--status-online: #1f7a55;\n  --shadow-menu: 0 1px 2px rgba(0,0,0,.2);\n}\n:root",
    );
  });

  it("CPT-25.26 AC1: take the dark values on a screen whose system is in dark, unless the light theme is forced", () => {
    expect(css).toContain(
      '@media screen and (prefers-color-scheme: dark) {\n  :root:not([data-theme="light"]) {\n    color-scheme: dark;\n    --bg: #1b1220;\n  }\n}',
    );
  });

  it("CPT-25.1 AC1: leave out what only the mockups draw, the window's buttons and its shadow", () => {
    expect(css).not.toContain("--traffic-close");
    expect(css).not.toContain("--shadow-window");
  });

  it("CPT-25.1 AC1: write each style of type as its size, its leading, its weight, its tracking and its family", () => {
    expect(css).toContain(
      "  --body-size: 13px;\n  --body-leading: 19px;\n  --body-weight: 400;\n  --body-tracking: normal;\n  --body-family: var(--font-ui);",
    );
  });

  it("CPT-25.1 AC1: name first the display face the application serves itself", () => {
    expect(css).toContain(
      '  --font-display: "Bricolage Grotesque Variable", "Bricolage Grotesque", sans-serif;',
    );
  });

  it("CPT-25.1 AC1: are the tokens file of the repository", async () => {
    const tokens = await readPruneTokens(ROOT);
    if (tokens === undefined) {
      throw new Error("The repository has no tokens of Prune A.");
    }
    const written = tokensCss(tokens);
    expect(await readFile(join(ROOT, TOKENS_FILE), "utf8")).toBe(written);
  });

  it("CPT-25.1 AC1: are compared with the tokens file, which the check refuses when it differs", async () => {
    const source = await readFile(join(ROOT, PRUNE_TOKENS_SOURCE), "utf8");
    const root = await aWorkspace()
      .withFile(PRUNE_TOKENS_SOURCE, source)
      .withFile(TOKENS_FILE, ":root {\n  --bg: #fbf4f1;\n}\n")
      .write();

    const findings = await checkTokens(root);

    expect(findings).toContainEqual({
      file: TOKENS_FILE,
      line: 1,
      message: `this file is not what ${PRUNE_TOKENS_SOURCE} writes: run \`pnpm tokens:write\``,
    });
  });
});
