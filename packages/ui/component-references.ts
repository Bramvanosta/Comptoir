import { existsSync } from "node:fs";
import process from "node:process";
import { fileURLToPath } from "node:url";

/**
 * Where the reference of each view is kept, `<component>-<state>-light.png`: files of the
 * repository, rendered in the container of `pnpm check:component` and written by
 * `pnpm component:update` alone.
 */
export const REFERENCES_FOLDER = fileURLToPath(new URL("./references", import.meta.url));

/** What a run does with the references. */
export const ReferencesUse = {
  /** A run on a developer's machine, whose rendering is not the one of the references. */
  None: "none",
  Compare: "compare",
  /** Rewrites the references that differ from what is rendered. */
  Update: "update",
} as const;
export type ReferencesUse = (typeof ReferencesUse)[keyof typeof ReferencesUse];

/** The variable scripts/component-in-container.sh says in what the run does with the references. */
const REFERENCES_USE_VARIABLE = "COMPTOIR_COMPONENT_REFERENCES";

// What the image of the container has and a developer's machine has not: its platform and the
// folder it keeps its browsers in.
function isInTheContainer(): boolean {
  return process.platform === "linux" && process.arch === "x64" && existsSync("/ms-playwright");
}

/**
 * What this run does with the references: nothing, unless the container says otherwise. Throws
 * outside the container for anything else: a reference compared or written by another rendering
 * would be wrong.
 */
export function referencesUse(): ReferencesUse {
  const asked = process.env[REFERENCES_USE_VARIABLE];
  const use = [ReferencesUse.Compare, ReferencesUse.Update].find((known) => known === asked);
  if (asked === undefined) {
    return ReferencesUse.None;
  }
  if (use === undefined || !isInTheContainer()) {
    throw new Error(
      "The references are compared and written in the container alone: run `pnpm check:component` or `pnpm component:update`.",
    );
  }
  return use;
}
