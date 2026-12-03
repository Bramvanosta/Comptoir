import { ESLintUtils, type TSESTree } from "@typescript-eslint/utils";
import type ts from "typescript";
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
 * between (`ParentNode`). Only the interfaces a default library declares: one the code or a
 * package declares alone, of the same name, is not the browser's.
 */
function interfacesOf(type: ts.Type, checker: ts.TypeChecker, program: ts.Program): string[] {
  const found: string[] = [];
  const seen = new Set<ts.Symbol>();
  const queue: ts.Type[] = type.isUnion() ? [...type.types] : [type];
  for (let next = queue.shift(); next !== undefined; next = queue.shift()) {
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
        const lacking = compat === undefined ? undefined : lackingIn(compat.support, browsers);
        if (owner === undefined || compat === undefined || lacking === undefined) {
          return;
        }
        const support = compat.support[lacking.name];
        const added = [support ?? []]
          .flat()
          .map((statement) => statement.version_added)
          .find((version) => typeof version === "string");
        context.report({
          node: node.property,
          messageId: "lacking",
          data: {
            api: `${owner}.${member}`,
            browser: `${lacking.name.charAt(0).toUpperCase()}${lacking.name.slice(1)} ${lacking.version}`,
            added: added ?? "no version",
          },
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
