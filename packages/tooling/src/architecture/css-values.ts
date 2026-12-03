export const PartKind = {
  /** A quoted text. */
  String: "string",
  /** `#` and what follows it. */
  Hash: "hash",
  /** A name: a keyword, a custom property (`--name`). */
  Word: "word",
  /** The name of a function, before its parenthesis. */
  Function: "function",
  Number: "number",
} as const;
export type PartKind = (typeof PartKind)[keyof typeof PartKind];

/** One part of the value of a declaration, as it is written. */
export type Part = {
  readonly kind: PartKind;
  readonly text: string;
  /** Of a number: what follows it (`px`, `%`), empty when nothing does. */
  readonly unit: string;
};

const STRING = /"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/;
const ESCAPE = "\\";

// What a value is made of, in the order the alternatives are tried. An address written without
// quotes is read first and dropped whole: nothing in it is a value. A name is tried before a
// number, so that the digits of `--radius-2` stay in the name.
const PART = new RegExp(
  [
    /(?<address>url\(\s*[^"'\s)][^)]*\))/,
    new RegExp(`(?<string>${STRING.source})`),
    /(?<hash>#[0-9a-zA-Z]+)/,
    /(?<name>-{0,2}[a-zA-Z_][\w-]*)(?<call>\()?/,
    /(?<number>[+-]?(?:\d+\.?\d*|\.\d+))(?<unit>%|[a-zA-Z]+)?/,
  ]
    .map((part) => part.source)
    .join("|"),
  "g",
);

/** The parts of the value of a declaration, comments already removed; punctuation is dropped. */
export function partsOf(value: string): readonly Part[] {
  return [...value.matchAll(PART)].flatMap(({ groups = {} }): Part[] => {
    const { string, hash, name, call, number, unit = "" } = groups;
    if (string !== undefined) {
      return [{ kind: PartKind.String, text: string, unit: "" }];
    }
    if (hash !== undefined) {
      return [{ kind: PartKind.Hash, text: hash, unit: "" }];
    }
    if (name !== undefined) {
      const kind = call === undefined ? PartKind.Word : PartKind.Function;
      return [{ kind, text: name, unit: "" }];
    }
    return number === undefined ? [] : [{ kind: PartKind.Number, text: number + unit, unit }];
  });
}

/**
 * Whether a value holds an escape outside a quoted text: `\\72 ed` is `red` to a browser, and
 * the parts above would not say so.
 */
export function holdsEscape(value: string): boolean {
  return value.replaceAll(new RegExp(STRING, "g"), "").includes(ESCAPE);
}
