import { TOKENS_FILE, tokensDeclaredBy } from "./tokens-only.ts";

export const MOCKUPS_FOLDER = "mockups";
// The archive: the directions that were compared, which show palettes that were not kept, and the
// mockups of M1, M2, IA1 and the brand, drawn on the tokens before Prune A, whose reference
// replaces them (docs/design/prune-a/); each keeps the copy of the tokens it was validated on.
export const ARCHIVED_MOCKUPS: readonly string[] = [
  "directions.html",
  "brand.html",
  "m1.html",
  "m2.html",
  "ia1.html",
];

/**
 * A mockup is published as one file, so it cannot link the tokens file: it carries a copy of it
 * between these two comments of its `<style>`.
 */
export const BLOCK_START = `/* tokens: start (a copy of ${TOKENS_FILE}, written by \`pnpm mockups:tokens\`, never by hand) */`;
export const BLOCK_END = "/* tokens: end */";

type Block = {
  /** Where the copy starts and ends in the mockup, the two comments left outside. */
  readonly from: number;
  readonly to: number;
  /** The line of the comment that opens the block. */
  readonly line: number;
};

function blockOf(html: string): Block | undefined {
  const start = html.indexOf(BLOCK_START);
  const end = html.indexOf(BLOCK_END, start);
  if (start === -1 || end === -1) {
    return undefined;
  }
  return { from: start + BLOCK_START.length, to: end, line: lineAt(html, start) };
}

/** What a mockup lacks to hold a copy of the tokens, in words; nothing when it has its two comments. */
export function lackOf(html: string): string | undefined {
  const start = html.indexOf(BLOCK_START);
  if (start === -1 && !html.includes(BLOCK_END)) {
    return `the comments "${BLOCK_START}" and "${BLOCK_END}" around its copy of ${TOKENS_FILE}`;
  }
  if (start === -1) {
    return `the comment "${BLOCK_START}" that starts its copy of ${TOKENS_FILE}`;
  }
  return html.includes(BLOCK_END, start)
    ? undefined
    : `the comment "${BLOCK_END}" after the one that starts its copy of ${TOKENS_FILE}`;
}

/** The mockup with the tokens as its copy, or nothing when it has no block to write them in. */
export function withTokens(html: string, tokens: string): string | undefined {
  const block = blockOf(html);
  if (block === undefined) {
    return undefined;
  }
  return `${html.slice(0, block.from)}\n${tokens.trim()}\n${html.slice(block.to)}`;
}

/** A reason a mockup does not carry the tokens as they are, with the line that says where. */
export type MockupRefusal = { readonly line: number; readonly message: string };

// What a mockup is made of around its styles, in the order the alternatives are tried: what a
// comment or a script holds is no style, even when it reads like one.
const STYLE = /<!--.*?-->|<script\b.*?<\/script\s*>|<style\b[^>]*>(?<css>.*?)<\/style\s*>/dgis;
const DECLARED_NAME = /(?<![\w-])(?<name>--[\w-]+)\s*:/g;

function lineAt(html: string, index: number): number {
  return html.slice(0, index).split("\n").length;
}

function isInStyle(html: string, block: Block): boolean {
  return [...html.matchAll(STYLE)].some(({ indices }) => {
    const [from, to] = indices?.groups?.["css"] ?? [];
    return from !== undefined && to !== undefined && from <= block.from && block.to <= to;
  });
}

function secondCopies(html: string): readonly MockupRefusal[] {
  const others = [...html.matchAll(new RegExp(RegExp.escape(BLOCK_START), "g"))].slice(1);
  return others.map(({ index }) => ({
    line: lineAt(html, index),
    message: "this mockup holds a second copy of the tokens: a mockup holds exactly one",
  }));
}

/** The tokens the mockup declares outside its copy of them, a style attribute included. */
function tokensDeclaredOutside(
  html: string,
  block: Block,
  tokens: ReadonlySet<string>,
): readonly MockupRefusal[] {
  return [...html.matchAll(DECLARED_NAME)].flatMap(({ index, groups }) => {
    const name = groups?.["name"] ?? "";
    if (!tokens.has(name) || (block.from <= index && index < block.to)) {
      return [];
    }
    const message = `${name} is a token of ${TOKENS_FILE}: a mockup declares it only in its copy of that file`;
    return [{ line: lineAt(html, index), message }];
  });
}

/**
 * Why a mockup does not carry the tokens as they are: it holds exactly one copy of them, in its
 * style, equal to the tokens file, and declares none of them anywhere else. Nothing when it does.
 */
export function judgeMockup(html: string, tokens: string): readonly MockupRefusal[] {
  const block = blockOf(html);
  if (block === undefined) {
    const message = `this mockup has no copy of ${TOKENS_FILE} between the comments "${BLOCK_START}" and "${BLOCK_END}" of its style`;
    return [{ line: 1, message }];
  }
  const copies = secondCopies(html);
  if (copies.length > 0) {
    return copies;
  }
  if (!isInStyle(html, block)) {
    const message = `the copy of ${TOKENS_FILE} this mockup carries is not in a \`<style>\` element, so the mockup does not use it`;
    return [{ line: block.line, message }];
  }
  if (withTokens(html, tokens) !== html) {
    const message = `the tokens of this mockup differ from ${TOKENS_FILE}: change that file, then run \`pnpm mockups:tokens\``;
    return [{ line: block.line, message }];
  }
  return tokensDeclaredOutside(html, block, tokensDeclaredBy(tokens));
}
