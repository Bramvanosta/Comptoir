import { type Declaration as CssDeclaration, CssSyntaxError, parse } from "postcss";
import {
  COLOUR_FUNCTIONS,
  COLOUR_NAMES,
  COLOUR_PROPERTIES,
  GRADIENT_FUNCTION,
} from "./colour-names.ts";
import { holdsEscape, type Part, PartKind, partsOf } from "./css-values.ts";

/** The one stylesheet that holds literal values, by its path from the root of the repository. */
export const TOKENS_FILE = "packages/ui/src/tokens.css";

/** What a stylesheet other than the tokens may not write as a literal value. */
export const Literal = {
  /** A colour written with its numbers, refused in every property. */
  Colour: "colour",
  /** A colour written by its name, which is one only where a colour is taken. */
  ColourName: "colour name",
  /** In `font-family`: every name is a family. */
  FontFamily: "font family",
  /** In the `font` shorthand: a name that is none of its keywords is a family. */
  Font: "font",
  Radius: "radius",
} as const;
export type Literal = (typeof Literal)[keyof typeof Literal];

/** A line of a stylesheet the check refuses. */
export type Finding = {
  readonly file: string;
  readonly line: number;
  readonly message: string;
};

type Declaration = {
  readonly file: string;
  readonly line: number;
  readonly property: string;
  readonly parts: readonly Part[];
  /** Whether the value holds an escape, which hides its parts. */
  readonly isEscaped: boolean;
};

const CUSTOM_PROPERTY_PREFIX = "--";
// Also as the browsers first named it: `-webkit-border-top-left-radius`, `-moz-border-radius-topleft`.
const RADIUS_PROPERTY =
  /^(?:-webkit-|-moz-)?border-(?:[a-z]+-[a-z]+-)?radius(?:-(?:top|bottom)(?:left|right))?$/;
// A font face gives a family its name: it writes one, where every other rule uses one.
const FONT_FACE = "font-face";
const WIDE_KEYWORDS = ["inherit", "initial", "unset", "revert", "revert-layer"];
// The keywords of the `font` shorthand that are not a family: style, variant, weight, stretch
// and size.
const FONT_KEYWORDS: ReadonlySet<string> = new Set([
  ...WIDE_KEYWORDS,
  ..."normal italic oblique small-caps bold bolder lighter".split(" "),
  ..."ultra-condensed extra-condensed condensed semi-condensed".split(" "),
  ..."semi-expanded expanded extra-expanded ultra-expanded".split(" "),
  ..."xx-small x-small small medium large x-large xx-large xxx-large smaller larger".split(" "),
]);

function isCustomProperty(name: string): boolean {
  return name.startsWith(CUSTOM_PROPERTY_PREFIX);
}

function isLiteralName(part: Part, keywords: readonly string[] | ReadonlySet<string>): boolean {
  const isKeyword = new Set(keywords).has(part.text.toLowerCase());
  return part.kind === PartKind.Word && !isCustomProperty(part.text) && !isKeyword;
}

/** For each kind of literal, whether a part of a value writes one. */
const WRITES: Readonly<Record<Literal, (part: Part) => boolean>> = {
  [Literal.Colour]: (part) =>
    part.kind === PartKind.Hash ||
    (part.kind === PartKind.Function && COLOUR_FUNCTIONS.has(part.text.toLowerCase())),
  [Literal.ColourName]: (part) =>
    part.kind === PartKind.Word && COLOUR_NAMES.has(part.text.toLowerCase()),
  [Literal.FontFamily]: (part) =>
    part.kind === PartKind.String || isLiteralName(part, WIDE_KEYWORDS),
  [Literal.Font]: (part) => part.kind === PartKind.String || isLiteralName(part, FONT_KEYWORDS),
  // A number without a unit is no radius: it is 0, or a factor inside `calc()`.
  [Literal.Radius]: (part) =>
    part.kind === PartKind.Number && part.unit !== "" && Number.parseFloat(part.text) !== 0,
};

function takesColour({ property, parts }: Declaration): boolean {
  const drawsGradient = parts.some(
    (part) => part.kind === PartKind.Function && GRADIENT_FUNCTION.test(part.text.toLowerCase()),
  );
  return isCustomProperty(property) || COLOUR_PROPERTIES.has(property) || drawsGradient;
}

function shapeLiteralsOf(property: string): readonly Literal[] {
  if (property === "font-family") {
    return [Literal.FontFamily];
  }
  if (property === "font") {
    return [Literal.Font];
  }
  return RADIUS_PROPERTY.test(property) ? [Literal.Radius] : [];
}

/**
 * The literals a declaration may not hold whatever uses it: a colour written with its numbers
 * anywhere, the name of a colour where a colour is taken.
 */
function ownLiteralsOf(declaration: Declaration): readonly Literal[] {
  const colours = takesColour(declaration)
    ? [Literal.Colour, Literal.ColourName]
    : [Literal.Colour];
  return [...colours, ...shapeLiteralsOf(declaration.property)];
}

function declarationsIn(css: string): readonly CssDeclaration[] {
  const declarations: CssDeclaration[] = [];
  parse(css).walkDecls((declaration) => {
    declarations.push(declaration);
  });
  return declarations;
}

function isOfFontFace({ parent }: CssDeclaration): boolean {
  return parent?.type === "atrule" && parent.name.toLowerCase() === FONT_FACE;
}

function declarationOf(file: string, { prop, value, source }: CssDeclaration): Declaration {
  return {
    file,
    line: source?.start?.line ?? 1,
    property: isCustomProperty(prop) ? prop : prop.toLowerCase(),
    parts: partsOf(value),
    isEscaped: holdsEscape(value),
  };
}

/** The declarations of a stylesheet, or the finding that says it cannot be read. */
function readDeclarations(file: string, css: string): readonly Declaration[] | Finding {
  try {
    return declarationsIn(css)
      .filter((declaration) => !isOfFontFace(declaration))
      .map((declaration) => declarationOf(file, declaration));
  } catch (error) {
    if (!(error instanceof CssSyntaxError)) {
      throw error;
    }
    return { file, line: error.line ?? 1, message: `this stylesheet is not CSS: ${error.reason}` };
  }
}

/**
 * Gives each custom property a declaration reads the literals that declaration may not hold, and
 * says whether one of them learnt a literal.
 */
function passOnLiterals(
  declaration: Declaration,
  known: Map<string, ReadonlySet<Literal>>,
): boolean {
  const passedOn = [...ownLiteralsOf(declaration), ...(known.get(declaration.property) ?? [])];
  const read = declaration.parts.filter((part) => isCustomProperty(part.text));
  const haveGrown = read.map(({ text }) => {
    const before = known.get(text) ?? new Set();
    const after = new Set([...before, ...passedOn]);
    known.set(text, after);
    return after.size > before.size;
  });
  return haveGrown.includes(true);
}

/**
 * What each custom property may not hold, for the declarations that read it: a custom property
 * read by `border-radius` is a radius, and so is the one that custom property reads in turn.
 */
function literalsOfCustomProperties(
  declarations: readonly Declaration[],
): ReadonlyMap<string, ReadonlySet<Literal>> {
  const known = new Map<string, ReadonlySet<Literal>>();
  let hasGrown = true;
  while (hasGrown) {
    hasGrown = declarations.map((declaration) => passOnLiterals(declaration, known)).includes(true);
  }
  return known;
}

/** The custom properties a tokens file declares, given its text; none when it is not CSS. */
export function tokensDeclaredBy(css: string): ReadonlySet<string> {
  const declarations = readDeclarations(TOKENS_FILE, css);
  return Array.isArray(declarations) ? tokensOf(declarations) : new Set();
}

/** The custom properties the tokens file declares. */
function tokensOf(declarations: readonly Declaration[]): ReadonlySet<string> {
  const ofTokensFile = declarations.filter(
    ({ file, property }) => file === TOKENS_FILE && isCustomProperty(property),
  );
  return new Set(ofTokensFile.map(({ property }) => property));
}

function literalsOf(
  declaration: Declaration,
  ofCustomProperties: ReadonlyMap<string, ReadonlySet<Literal>>,
): readonly Finding[] {
  const { file, line, property, parts } = declaration;
  if (declaration.isEscaped) {
    const message = `${property} holds an escape (a backslash outside a text), so the check cannot read its value: write it without one`;
    return [{ file, line, message }];
  }
  const refused = new Set([
    ...ownLiteralsOf(declaration),
    ...(ofCustomProperties.get(property) ?? []),
  ]);
  return [...refused].flatMap((literal) => {
    const written = parts.find(WRITES[literal]);
    if (written === undefined) {
      return [];
    }
    const message = `${property} holds the literal ${literal} ${written.text}: only ${TOKENS_FILE} holds one, the others read its tokens`;
    return [{ file, line, message }];
  });
}

/**
 * The literal colours, fonts and radii of stylesheets, each given by its path and its text, and
 * the tokens one of them declares again; the tokens file may hold literals, so it gives no
 * finding. The stylesheets are judged together: a custom property is refused a literal radius in
 * one for being read by a `border-radius` in another.
 */
export function findLiterals(stylesheets: ReadonlyMap<string, string>): readonly Finding[] {
  const read = [...stylesheets].map(([file, css]) => readDeclarations(file, css));
  const unreadable = read.filter((result): result is Finding => !Array.isArray(result));
  const declarations = read.flatMap((result) => (Array.isArray(result) ? result : []));
  const ofCustomProperties = literalsOfCustomProperties(declarations);
  const tokens = tokensOf(declarations);
  const refused = declarations
    .filter(({ file }) => file !== TOKENS_FILE)
    .flatMap((declaration) => {
      if (!tokens.has(declaration.property)) {
        return literalsOf(declaration, ofCustomProperties);
      }
      const { file, line, property } = declaration;
      const message = `${property} is a token of ${TOKENS_FILE}: only that file declares it, the others read it`;
      return [{ file, line, message }];
    });
  return [...unreadable, ...refused];
}
