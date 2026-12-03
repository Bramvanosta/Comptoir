import {
  findJavaScriptFiles,
  findWebApiFindings,
  readSafariProject,
  type ScriptFinding,
} from "./scripts.ts";
import { findShowingInterfaceFindings } from "./showing-interface.ts";

function said({ file, line, message }: ScriptFinding): string {
  return `${file}:${line}: ${message}`;
}

/**
 * What the check refuses in the scripts of the repository at `root`, one line per finding with its
 * file, its line and its message: types, Web APIs, Biome, then the files of JavaScript none of them
 * reads. None when it passes.
 */
export async function checkScripts(root: string): Promise<readonly string[]> {
  const project = readSafariProject(root);
  const findings = [
    ...project.findings,
    ...(await findWebApiFindings(root, project.files)),
    ...findShowingInterfaceFindings(root),
    ...(await findJavaScriptFiles(root)),
  ];
  return findings.map(said);
}
