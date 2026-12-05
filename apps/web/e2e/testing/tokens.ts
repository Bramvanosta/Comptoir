import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const TOKENS_FILE = fileURLToPath(
  new URL("../../../../packages/ui/src/tokens.css", import.meta.url),
);
const HEXADECIMAL_COLOUR = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/;
const HEXADECIMAL = 16;

/** The value the tokens file gives a token, as it is written there. */
export async function tokenValue(name: string): Promise<string> {
  const tokens = await readFile(TOKENS_FILE, "utf8");
  // The whole name: `--fg` is not the end of `--side-fg`.
  const [, value] = new RegExp(`(?<![\\w-])${name}:([^;]+);`).exec(tokens) ?? [];
  if (value === undefined) {
    throw new Error(`The tokens file holds no token ${name}.`);
  }
  return value.trim();
}

/** The value the tokens file gives a token in the dark appearance, forced by `[data-theme="dark"]`. */
export async function darkTokenValue(name: string): Promise<string> {
  const tokens = await readFile(TOKENS_FILE, "utf8");
  const [, dark] = /\n\[data-theme="dark"\] \{\n([^}]*)\}/.exec(tokens) ?? [];
  const [, value] = new RegExp(`(?<![\\w-])${name}:([^;]+);`).exec(dark ?? "") ?? [];
  if (value === undefined) {
    throw new Error(`The tokens file holds no token ${name} in the dark appearance.`);
  }
  return value.trim();
}

/** The colour of a token as a browser gives a computed colour: `rgb(251, 243, 240)`. */
export async function tokenColour(name: string): Promise<string> {
  return colourOf(name, await tokenValue(name));
}

/** The colour of a token in the dark appearance, as a browser gives a computed colour. */
export async function darkTokenColour(name: string): Promise<string> {
  return colourOf(name, await darkTokenValue(name));
}

function colourOf(name: string, value: string): string {
  const [, ...channels] = HEXADECIMAL_COLOUR.exec(value) ?? [];
  if (channels.length === 0) {
    throw new Error(`The token ${name} is not a colour of six hexadecimal digits: ${value}.`);
  }
  return `rgb(${channels.map((channel) => Number.parseInt(channel, HEXADECIMAL)).join(", ")})`;
}

/** The families of a font token, in their order, without their quotes. */
export async function tokenFamilies(name: string): Promise<readonly string[]> {
  return familiesOf(await tokenValue(name));
}

/**
 * The families of a font stack, as the tokens file or a browser writes it. WebKit computes
 * `BlinkMacSystemFont`, the name Chrome gives the system font, as `system-ui`: both are written so.
 */
export function familiesOf(stack: string): readonly string[] {
  return stack
    .split(",")
    .map((family) => family.trim().replace(/^["']|["']$/g, ""))
    .map((family) => (family === "BlinkMacSystemFont" ? "system-ui" : family));
}
