import { mkdir, mkdtemp, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const ARCHITECTURE = `contexts: [menus, orders]
layers: [domain, application, infrastructure, presentation]
shared: [units]
test-packages: [vitest]
paths: ["packages/{context}/src/{layer}"]
`;

// An example, on a fictional case: a small repository whose every import is allowed, one allowed
// neighbour for each import the check refuses.
const CLEAN_FILES: ReadonlyMap<string, string> = new Map([
  [".paddock/architecture.yaml", ARCHITECTURE],
  ["packages/units/src/index.ts", "export type Money = number;\n"],
  [
    "packages/orders/src/index.ts",
    'export type { OfferComparison } from "./application/compare-offers.ts";\n',
  ],
  [
    "packages/orders/src/application/compare-offers.ts",
    'import type { Offer } from "../domain/offer.ts";\nexport type OfferComparison = { readonly offers: readonly Offer[] };\n',
  ],
  ["packages/orders/src/domain/offer.ts", "export type Offer = { readonly price: number };\n"],
  [
    "packages/menus/src/domain/component.ts",
    "export type Component = { readonly quantity: number };\n",
  ],
  [
    "packages/menus/src/domain/recipe.ts",
    'import type { Money } from "@comptoir/units";\nimport type { Component } from "./component.ts";\nexport type Recipe = { readonly components: readonly Component[]; readonly cost: Money };\n',
  ],
  [
    "packages/menus/src/domain/recipe.test.ts",
    'import { expect, it } from "vitest";\nimport type { Recipe } from "./recipe.ts";\nimport "./testing/a-recipe.ts";\nimport "../testing/recipes-matchers.ts";\n',
  ],
  [
    "packages/menus/src/domain/testing/a-recipe.ts",
    'import type { OfferComparison } from "@comptoir/orders";\nimport type { Recipe } from "../recipe.ts";\n',
  ],
  [
    "packages/menus/src/testing/recipes-matchers.ts",
    'import { expect } from "vitest";\nimport "../infrastructure/recipe-files.ts";\nimport "../domain/testing/a-recipe.ts";\n',
  ],
  [
    "packages/menus/src/application/cost-recipe.ts",
    'import type { OfferComparison } from "@comptoir/orders";\nimport type { Recipe } from "../domain/recipe.ts";\n',
  ],
  [
    "packages/menus/src/infrastructure/recipe-files.ts",
    'import { readFile } from "node:fs/promises";\nimport type { Recipe } from "../domain/recipe.ts";\nimport "../application/cost-recipe.ts";\n',
  ],
  [
    "packages/menus/src/presentation/recipes.ts",
    'export * from "../application/cost-recipe.ts";\nimport "../infrastructure/recipe-files.ts";\n',
  ],
  ["packages/menus/src/index.ts", 'export * from "./presentation/recipes.ts";\n'],
  ["apps/web/src/main.ts", 'import "@comptoir/menus";\n'],
]);

const written: string[] = [];

/** A repository in a temporary folder, clean by default: `withFile` adds or replaces one file, `withoutFile` removes one. */
class WorkspaceBuilder {
  private readonly files = new Map(CLEAN_FILES);

  withFile(path: string, text: string): this {
    this.files.set(path, text);
    return this;
  }

  withoutFile(path: string): this {
    this.files.delete(path);
    return this;
  }

  /** Writes the repository and gives its root. */
  async write(): Promise<string> {
    const root = await realpath(await mkdtemp(join(tmpdir(), "comptoir-architecture-")));
    written.push(root);
    for (const [path, text] of this.files) {
      await mkdir(dirname(join(root, path)), { recursive: true });
      await writeFile(join(root, path), text);
    }
    return root;
  }
}

export function aWorkspace(): WorkspaceBuilder {
  return new WorkspaceBuilder();
}

/** Removes the repositories written since the last call. */
export async function removeWorkspaces(): Promise<void> {
  await Promise.all(written.splice(0).map((root) => rm(root, { recursive: true })));
}
