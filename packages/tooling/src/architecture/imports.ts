import { ChildProcess } from "node:child_process";
import { once } from "node:events";
import { join } from "node:path";
import {
  isCallExpression,
  isExportDeclaration,
  isExternalModuleReference,
  isIdentifier,
  isImportDeclaration,
  isImportEqualsDeclaration,
  isImportTypeNode,
  isLiteralTypeNode,
  isNoSubstitutionTemplateLiteral,
  isStringLiteral,
  type Node,
  type SourceFile,
  SyntaxKind,
} from "typescript/unstable/ast";
import { skipTrivia } from "typescript/unstable/ast/scanner";
import { API } from "typescript/unstable/async";
import { CheckFault } from "./fault.ts";

/** An import as a file writes it; without a specifier when it is not a plain string. */
export type WrittenImport = {
  readonly specifier: string | undefined;
  readonly line: number;
};

/** The TypeScript process that reads the files, and how long the whole reading may take. */
export type Compiler = {
  /** The executable to start; the one of the installed `typescript` package when none is given. */
  readonly executable: string | undefined;
  readonly timeLimitMs: number;
};

/** Ample: three thousand files are read in a second or two. */
const INSTALLED_COMPILER: Compiler = { executable: undefined, timeLimitMs: 30_000 };

/**
 * The imports of each file, read with the TypeScript compiler (its `unstable` JavaScript API,
 * which may change with a later version): `import` and `export ... from` declarations, type-only
 * or not, `import = require()`, `import()` and `require()` calls and `import()` types.
 *
 * The asynchronous API, not the synchronous one, whose `close` can make the compiler process
 * print `context canceled` on the error output. A process that has not answered within the time
 * limit is stopped, and the reading ends on a `CheckFault`.
 */
export async function readImports(
  root: string,
  files: readonly string[],
  compiler: Compiler = INSTALLED_COMPILER,
): Promise<ReadonlyMap<string, readonly WrittenImport[]>> {
  const api = new API(
    compiler.executable === undefined ? {} : { tsserverPath: compiler.executable },
  );
  let timer: NodeJS.Timeout | undefined;
  const silence = new Promise<undefined>((resolve) => {
    timer = setTimeout(() => resolve(undefined), compiler.timeLimitMs);
  });
  try {
    const read = await Promise.race([importsThrough(api, root, files), silence]);
    if (read === undefined) {
      const stopped = await stopProcessOf(api);
      const limit = `did not answer within ${compiler.timeLimitMs / 1000} s`;
      throw new CheckFault(
        stopped === undefined
          ? `the TypeScript process ${limit}: it could not be stopped`
          : `the TypeScript process ${stopped} ${limit}: it was stopped`,
      );
    }
    return read;
  } finally {
    clearTimeout(timer);
    await api.close();
  }
}

async function importsThrough(
  api: API,
  root: string,
  files: readonly string[],
): Promise<ReadonlyMap<string, readonly WrittenImport[]>> {
  const paths = files.map((file) => join(root, file));
  const snapshot = await api.updateSnapshot({ openFiles: paths });
  const read = new Map<string, readonly WrittenImport[]>();
  for (const file of files) {
    const path = join(root, file);
    const project = await snapshot.getDefaultProjectForFile(path);
    const source = await project?.program.getSourceFile(path);
    if (source === undefined) {
      throw new Error(`${file}: the TypeScript compiler could not read this file`);
    }
    read.set(file, importsOf(source));
  }
  return read;
}

/**
 * Kills the process the API started, waits for its end and gives its identifier. The API keeps
 * that process to itself and its `close` only ends the input of the process, which a process that
 * hangs never reads: so it is taken from the API's private fields, and nothing is given when it is
 * not found there.
 */
async function stopProcessOf(api: API): Promise<number | undefined> {
  const client: unknown = Reflect.get(api, "client");
  const started: unknown =
    typeof client === "object" && client !== null ? Reflect.get(client, "process") : undefined;
  if (!(started instanceof ChildProcess)) {
    return undefined;
  }
  if (started.exitCode === null && started.signalCode === null) {
    const ended = once(started, "exit");
    started.kill("SIGKILL");
    await ended;
  }
  return started.pid;
}

function importsOf(source: SourceFile): readonly WrittenImport[] {
  const imports: WrittenImport[] = [];
  const visit = (node: Node): void => {
    const specifier = specifierOf(node);
    if (specifier !== undefined) {
      const start = skipTrivia(source.text, node.pos);
      imports.push({
        specifier: literalOf(specifier),
        line: source.getLineAndCharacterOfPosition(start).line + 1,
      });
    }
    node.forEachChild(visit);
  };
  visit(source);
  return imports;
}

const REQUIRE = "require";

/** The node that names the imported module, or nothing when `node` is not an import. */
function specifierOf(node: Node): Node | undefined {
  if (isImportDeclaration(node) || isExportDeclaration(node)) {
    return node.moduleSpecifier;
  }
  if (isImportEqualsDeclaration(node)) {
    return isExternalModuleReference(node.moduleReference)
      ? node.moduleReference.expression
      : undefined;
  }
  if (isCallExpression(node) && isImportCall(node.expression)) {
    // Without an argument the call itself stands for a specifier that cannot be read.
    return node.arguments.at(0) ?? node;
  }
  if (isImportTypeNode(node)) {
    return isLiteralTypeNode(node.argument) ? node.argument.literal : node.argument;
  }
  return undefined;
}

function isImportCall(called: Node): boolean {
  return (
    called.kind === SyntaxKind.ImportKeyword || (isIdentifier(called) && called.text === REQUIRE)
  );
}

function literalOf(node: Node): string | undefined {
  return isStringLiteral(node) || isNoSubstitutionTemplateLiteral(node) ? node.text : undefined;
}
