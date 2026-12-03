import { readArchitecture } from "./configuration.ts";
import { judgeFile, judgeImport, type Refusal } from "./import-rules.ts";
import { readImports } from "./imports.ts";
import { listSourceFiles } from "./source-files.ts";

/** A refused file (on its line 1) or a refused import and where it is written, the file by its path from the root of the repository. */
export type Violation = Refusal & {
  readonly file: string;
  readonly line: number;
};

/**
 * Every file and import of the repository at `root` that breaks the architecture it declares in
 * `.paddock/architecture.yaml`; a `CheckFault` when that declaration cannot be held.
 */
export async function checkArchitecture(root: string): Promise<readonly Violation[]> {
  const architecture = await readArchitecture(root);
  const files = await listSourceFiles(root);
  const imports = await readImports(root, files);
  return files.flatMap((file) => {
    const misplaced = judgeFile(architecture, file);
    const refused = (imports.get(file) ?? []).flatMap(({ specifier, line }) => {
      const refusal = judgeImport({ architecture, file, specifier });
      return refusal === undefined ? [] : [{ ...refusal, file, line }];
    });
    return misplaced === undefined ? refused : [{ ...misplaced, file, line: 1 }, ...refused];
  });
}

/** One line of the check's output: `<file>:<line>: <rule>: <message>`. */
export function formatViolation(violation: Violation): string {
  return `${violation.file}:${violation.line}: ${violation.rule}: ${violation.message}`;
}
