import { ESLintUtils, type TSESTree } from "@typescript-eslint/utils";
import type ts from "typescript";
import type { CompatStatement } from "@mdn/browser-compat-data";
import { type Browser, lackingIn, memberOf } from "./support.ts";

const createRule = ESLintUtils.RuleCreator.withoutDocs;

function isBrowser(value: unknown): value is Browser {
  return (
    typeof value === "object" &&
    value !== null &&
    "name" in value &&
    typeof value.name === "string" &&
    "version" in value &&
    typeof value.version === "string"
  );
}

function browsersOf(settings: Readonly<Record<string, unknown>>): readonly Browser[] {
  // A setting of its own: `eslint-plugin-compat` reads `browsers` as a browserslist query.
  const { webApiBrowsers } = settings;
  return Array.isArray(webApiBrowsers) ? webApiBrowsers.filter(isBrowser) : [];
}

function partialTakenOf(settings: Readonly<Record<string, unknown>>): ReadonlySet<string> {
  const { webApiPartialTaken } = settings;
  return new Set(
    Array.isArray(webApiPartialTaken)
      ? webApiPartialTaken.filter((api): api is string => typeof api === "string")
      : [],
  );
}

function memberName(node: TSESTree.MemberExpression): string | undefined {
  if (!node.computed) {
    return node.property.type === "Identifier" ? node.property.name : undefined;
  }
  return node.property.type === "Literal" && typeof node.property.value === "string"
    ? node.property.value
    : undefined;
}

/**
 * The interfaces of the DOM a receiver is typed by, then those they extend, nearest first: an
 * `HTMLDialogElement`, then `HTMLElement`, `Element`, `Node`, `EventTarget`, and the mixins
 * between (`ParentNode`); for a union or an intersection, those of each of its types. Only the interfaces a default library declares: one the code or a
 * package declares alone, of the same name, is not the browser's.
 */
function interfacesOf(type: ts.Type, checker: ts.TypeChecker, program: ts.Program): string[] {
  const found: string[] = [];
  const seen = new Set<ts.Symbol>();
  const queue: ts.Type[] = [type];
  for (let next = queue.shift(); next !== undefined; next = queue.shift()) {
    // A union or an intersection, as React types `event.currentTarget` (`EventTarget &
    // HTMLButtonElement`), is read through each of its types.
    if (next.isUnionOrIntersection()) {
      queue.push(...next.types);
      continue;
    }
    const symbol = checker.getApparentType(next).getSymbol();
    if (symbol === undefined || seen.has(symbol)) {
      continue;
    }
    seen.add(symbol);
    // Declared by a default library; a package may add to it (`interface HTMLElement` of a
    // package of types), which leaves it the browser's.
    const declarations = symbol.getDeclarations() ?? [];
    if (
      !declarations.some((declaration) =>
        program.isSourceFileDefaultLibrary(declaration.getSourceFile()),
      )
    ) {
      continue;
    }
    found.push(symbol.getName());
    const declared = checker.getDeclaredTypeOfSymbol(symbol);
    if (declared.isClassOrInterface()) {
      queue.push(...(checker.getBaseTypes(declared) ?? []));
    }
  }
  return found;
}

/** What the sentence of a lack says: the API, the browser that lacks it and the version that added it. */
function lackingData(
  api: string,
  compat: CompatStatement,
  lacking: Browser,
): Record<string, string> {
  const added = [compat.support[lacking.name] ?? []]
    .flat()
    .map((statement) => statement.version_added)
    .find((version) => typeof version === "string");
  return {
    api,
    browser: `${lacking.name.charAt(0).toUpperCase()}${lacking.name.slice(1)} ${lacking.version}`,
    added: added ?? "no version",
  };
}

/**
 * A member of an interface of the DOM that a browser of the target lacks, read on the type of
 * its receiver: `element.replaceChildren()`, `dialog.showModal()`, `element.inert`. The member is
 * looked up as `api.<Interface>.<member>` in `@mdn/browser-compat-data`, on the nearest interface
 * of the receiver the data lists it on.
 */
export const memberRule = createRule({
  meta: {
    type: "problem",
    schema: [],
    messages: { lacking: "{{api}} is not supported in {{browser}} (added in {{added}})" },
  },
  defaultOptions: [],
  create(context) {
    const services = ESLintUtils.getParserServices(context);
    const checker = services.program.getTypeChecker();
    const browsers = browsersOf(context.settings);
    const partialTaken = partialTakenOf(context.settings);
    return {
      MemberExpression(node) {
        const member = memberName(node);
        if (member === undefined) {
          return;
        }
        const receiver = services.getTypeAtLocation(node.object);
        const interfaces = interfacesOf(
          checker.getNonNullableType(receiver),
          checker,
          services.program,
        );
        const owner = interfaces.find((name) => memberOf(name, member) !== undefined);
        const compat = owner === undefined ? undefined : memberOf(owner, member);
        const lacking =
          compat === undefined
            ? undefined
            : lackingIn(compat.support, browsers, partialTaken.has(`${owner}.${member}`));
        if (owner === undefined || compat === undefined || lacking === undefined) {
          return;
        }
        context.report({
          node: node.property,
          messageId: "lacking",
          data: lackingData(`${owner}.${member}`, compat, lacking),
        });
      },
    };
  },
});

function declaredNames(node: TSESTree.VariableDeclaration): string {
  return node.declarations
    .map(({ id }) => (id.type === "Identifier" ? id.name : "a pattern"))
    .join(", ");
}

/**
 * A declaration by hand of what the browser is said to have (`declare const`, `var`, `let`,
 * `function`, `class`, `declare global`, in a declaration file too): which hides a global the target lacks from the
 * check of the Web APIs, as `declare const crypto` would hide `crypto.randomUUID`.
 */
export const declaredRule = createRule({
  meta: {
    type: "problem",
    schema: [],
    messages: {
      declared:
        "{{name}} is declared by hand, which hides from the check what the browser has: take the types of the DOM",
    },
  },
  defaultOptions: [],
  create(context) {
    const report = (node: TSESTree.Node, name: string) =>
      context.report({ node, messageId: "declared", data: { name } });
    return {
      VariableDeclaration(node) {
        if (node.declare) {
          report(node, declaredNames(node));
        }
      },
      TSDeclareFunction(node) {
        if (node.declare) {
          report(node, node.id?.name ?? "a function");
        }
      },
      ClassDeclaration(node) {
        if (node.declare) {
          report(node, node.id?.name ?? "a class");
        }
      },
      // `declare global`; `declare module "i18next"` adds to the types of a package, no global.
      TSModuleDeclaration(node) {
        if (node.kind === "global") {
          report(node, "global");
        }
      },
    };
  },
});

/** The interfaces an event is looked up on after those of its target: an element's first. */
const EVENT_TARGETS: readonly string[] = ["Element", "HTMLElement", "Document", "Window"];

/** The React props whose event the DOM names otherwise. */
const EVENT_OF_A_PROP: Readonly<Record<string, string>> = { doubleclick: "dblclick" };

const EVENT_PROP = /^on([A-Z][A-Za-z]*?)(?:Capture)?$/;
const LISTENING: ReadonlySet<string> = new Set(["addEventListener", "removeEventListener"]);

/** The first of the interfaces the data lists the event on, with what it says of the event. */
function eventOf(
  interfaces: readonly string[],
  event: string,
): { readonly api: string; readonly compat: CompatStatement } | undefined {
  for (const name of [...interfaces, ...EVENT_TARGETS]) {
    const compat = memberOf(name, `${event}_event`);
    if (compat !== undefined) {
      return { api: `${name}.${event}_event`, compat };
    }
  }
  return undefined;
}

/**
 * An event a browser of the target never sends, which a handler would wait for in vain: a React
 * prop of an element of the DOM (`<div onPointerMove>`, the event `pointermove`), and an event
 * written as the name given to `addEventListener` or `removeEventListener`
 * (`document.addEventListener("pointerdown", ...)`). The event is looked up as
 * `api.<Interface>.<event>_event` in `@mdn/browser-compat-data`, on the interfaces of the target
 * of a listener, then on those of an element. An event chosen at run time from what the browser
 * has is passed by a name not written in the call, as `packages/ui`'s `pointer.ts` does.
 */
export const eventRule = createRule({
  meta: {
    type: "problem",
    schema: [],
    messages: { lacking: "{{api}} is not supported in {{browser}} (added in {{added}})" },
  },
  defaultOptions: [],
  create(context) {
    const services = ESLintUtils.getParserServices(context);
    const checker = services.program.getTypeChecker();
    const browsers = browsersOf(context.settings);
    const report = (node: TSESTree.Node, interfaces: readonly string[], event: string): void => {
      const found = eventOf(interfaces, event);
      const lacking = found === undefined ? undefined : lackingIn(found.compat.support, browsers);
      if (found !== undefined && lacking !== undefined) {
        context.report({
          node,
          messageId: "lacking",
          data: lackingData(found.api, found.compat, lacking),
        });
      }
    };
    return {
      JSXAttribute(node) {
        const element = node.parent.type === "JSXOpeningElement" ? node.parent.name : undefined;
        // An element of the DOM is written in lower case; a component takes props of its own.
        const isOfTheDom = element?.type === "JSXIdentifier" && /^[a-z]/.test(element.name);
        const prop = node.name.type === "JSXIdentifier" ? EVENT_PROP.exec(node.name.name) : null;
        if (!isOfTheDom || prop === null) {
          return;
        }
        const named = (prop[1] ?? "").toLowerCase();
        report(node.name, [], EVENT_OF_A_PROP[named] ?? named);
      },
      CallExpression(node) {
        const [event] = node.arguments;
        if (
          node.callee.type !== "MemberExpression" ||
          !LISTENING.has(memberName(node.callee) ?? "") ||
          event?.type !== "Literal" ||
          typeof event.value !== "string"
        ) {
          return;
        }
        const target = checker.getNonNullableType(services.getTypeAtLocation(node.callee.object));
        report(event, interfacesOf(target, checker, services.program), event.value);
      },
    };
  },
});
