import { execFile } from "node:child_process";
import { writeFile } from "node:fs/promises";
import { join, posix } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import type { Architecture } from "./architecture.ts";
import { checkArchitecture } from "./check-architecture.ts";
import { CheckFault } from "./fault.ts";
import { judgeImport, Rule } from "./import-rules.ts";
import { readImports } from "./imports.ts";
import { aWorkspace, removeWorkspaces } from "./testing/workspace-builder.ts";

// An example, on a fictional case.
const architecture: Architecture = {
  contexts: ["menus", "orders"],
  layers: ["domain", "application", "infrastructure", "presentation"],
  shared: ["units"],
  testPackages: ["vitest"],
  paths: ["packages/{context}/src/{layer}"],
  entries: new Map([
    ["orders", ["./offer-rule", "./testing", "./testing/an-offer"]],
    ["units", ["./rounding", "./testing"]],
  ]),
  developmentOnly: new Map([
    ["packages/units", ["fast-check", "@example/builders"]],
    ["apps/web", ["@comptoir/till"]],
  ]),
};

const DOMAIN_FILE = "packages/menus/src/domain/recipe.ts";
const DOMAIN_TEST_FILE = "packages/menus/src/domain/recipe.test.ts";
const DOMAIN_BUILDER_FILE = "packages/menus/src/domain/testing/a-recipe.ts";
const TESTING_FILE = "packages/menus/src/testing/recipes-matchers.ts";
const APPLICATION_FILE = "packages/menus/src/application/cost-recipe.ts";
const INFRASTRUCTURE_FILE = "packages/menus/src/infrastructure/recipe-files.ts";
const ENTRY_FILE = "packages/menus/src/index.ts";
const APP_FILE = "apps/web/src/main.ts";
const JOURNEY_FILE = "apps/web/e2e/home.e2e.test.ts";
const JOURNEY_SETUP_FILE = "apps/web/e2e/testing/global-setup.ts";
const ORDERS_ENTRIES =
  '"@comptoir/orders", "@comptoir/orders/offer-rule", "@comptoir/orders/testing", "@comptoir/orders/testing/an-offer"';
const UNITS_ENTRIES = '"@comptoir/units", "@comptoir/units/rounding", "@comptoir/units/testing"';

function judge(file: string, specifier: string | undefined) {
  return judgeImport({ architecture, file, specifier });
}

describe("the layers of a context", () => {
  it("AC1: refuses an import from the domain layer into the infrastructure layer", () => {
    expect(judge(DOMAIN_FILE, "../infrastructure/recipe-files.ts")).toEqual({
      rule: Rule.Layers,
      message:
        '"../infrastructure/recipe-files.ts" is in the infrastructure layer: the domain layer imports only domain',
    });
  });

  it("AC1: refuses an import from the application layer into a later layer", () => {
    expect(judge(APPLICATION_FILE, "../presentation/recipes.ts")).toEqual({
      rule: Rule.Layers,
      message:
        '"../presentation/recipes.ts" is in the presentation layer: the application layer imports only domain, application',
    });
  });

  it.each([
    ["a file of a layer", DOMAIN_FILE, "../index.ts"],
    ["a file of a layer", APPLICATION_FILE, "../index.ts"],
    ["a file of a layer, by the folder of the entry,", APPLICATION_FILE, ".."],
    ["a file of a layer, by the name of its package,", INFRASTRUCTURE_FILE, "@comptoir/menus"],
    ["a test file", DOMAIN_TEST_FILE, "../index.ts"],
    ["a file of the testing folder", TESTING_FILE, "@comptoir/menus"],
  ])(
    "AC1: refuses %s that imports the public entry of its own context",
    (_what, file, specifier) => {
      expect(judge(file, specifier)).toEqual({
        rule: Rule.Layers,
        message: `"${specifier}" is the public entry of the menus context: a file of a context does not import the entry of its own context`,
      });
    },
  );

  it.each([
    ["a file of a layer", APPLICATION_FILE, "../costing.ts"],
    ["a test file", DOMAIN_TEST_FILE, "../costing.ts"],
    ["the public entry", ENTRY_FILE, "./costing.ts"],
  ])("AC1: refuses %s that imports a file outside every layer", (_what, file, specifier) => {
    expect(judge(file, specifier)).toEqual({
      rule: Rule.Layers,
      message: `"${specifier}" is outside every layer of the menus context`,
    });
  });

  it("AC1: refuses an import from the domain layer of a file outside every context", () => {
    expect(judge(DOMAIN_FILE, "../../../tooling/src/quantity.ts")).toEqual({
      rule: Rule.Layers,
      message:
        '"../../../tooling/src/quantity.ts" is outside the domain layer: a domain layer imports only its own files',
    });
  });

  it("AC4: allows an import of the same layer or of a layer before it", () => {
    expect(judge(DOMAIN_FILE, "./component.ts")).toBeUndefined();
    expect(judge(INFRASTRUCTURE_FILE, "../domain/recipe.ts")).toBeUndefined();
    expect(judge(INFRASTRUCTURE_FILE, "../application/cost-recipe.ts")).toBeUndefined();
    expect(judge(ENTRY_FILE, "./presentation/recipes.ts")).toBeUndefined();
    expect(judge(ENTRY_FILE, "./application/cost-recipe.ts")).toBeUndefined();
  });
});

describe("the public entry of a context", () => {
  it("AC2: refuses a deep path of another context's package", () => {
    expect(judge(APPLICATION_FILE, "@comptoir/orders/src/domain/offer.ts")).toEqual({
      rule: Rule.Contexts,
      message: `"@comptoir/orders/src/domain/offer.ts" is a deep path of the orders context: enter it through an entry its package.json declares (${ORDERS_ENTRIES})`,
    });
  });

  it("names the public entry alone for a context that declares no other", () => {
    expect(judge(APP_FILE, "@comptoir/menus/src/domain/recipe.ts")).toEqual({
      rule: Rule.Contexts,
      message:
        '"@comptoir/menus/src/domain/recipe.ts" is a deep path of the menus context: enter it through an entry its package.json declares ("@comptoir/menus")',
    });
  });

  it("allows an entry the package.json of another context declares beside its public one", () => {
    expect(judge(APPLICATION_FILE, "@comptoir/orders/offer-rule")).toBeUndefined();
    expect(judge(APP_FILE, "@comptoir/orders/offer-rule")).toBeUndefined();
  });

  it.each([
    ["a file of its layers", "packages/orders/src/application/compare-offers.ts"],
    ["a test file of its own", "packages/orders/src/domain/offer.test.ts"],
  ])("refuses a declared entry of a context to %s", (_what, file) => {
    expect(judge(file, "@comptoir/orders/offer-rule")).toEqual({
      rule: Rule.Layers,
      message:
        '"@comptoir/orders/offer-rule" is an entry of the orders context: a file of a context does not import the entry of its own context',
    });
  });

  it("AC2: refuses a relative path into another context", () => {
    expect(judge(APPLICATION_FILE, "../../../orders/src/index.ts")).toEqual({
      rule: Rule.Contexts,
      message:
        '"../../../orders/src/index.ts" enters the orders context by a relative path: import its public entry "@comptoir/orders"',
    });
  });

  it("AC2: refuses a relative path into a context from a file outside every context", () => {
    expect(judge(APP_FILE, "../../../packages/menus/src/domain/recipe.ts")).toEqual({
      rule: Rule.Contexts,
      message:
        '"../../../packages/menus/src/domain/recipe.ts" enters the menus context by a relative path: import its public entry "@comptoir/menus"',
    });
  });

  it("refuses a deep path of a shared package", () => {
    expect(judge(APPLICATION_FILE, "@comptoir/units/src/money.ts")).toEqual({
      rule: Rule.Contexts,
      message: `"@comptoir/units/src/money.ts" is a deep path of the shared package units: enter it through an entry its package.json declares (${UNITS_ENTRIES})`,
    });
  });

  it("allows an entry the package.json of a shared package declares, also in a domain layer", () => {
    expect(judge(APPLICATION_FILE, "@comptoir/units/rounding")).toBeUndefined();
    expect(judge(DOMAIN_FILE, "@comptoir/units/rounding")).toBeUndefined();
  });

  it.each([
    ["a file of a context", DOMAIN_FILE, "../../../units/src/index.ts"],
    ["a file outside every context", APP_FILE, "../../../packages/units/src/money.ts"],
  ])("refuses a relative path into a shared package from %s", (_what, file, specifier) => {
    expect(judge(file, specifier)).toEqual({
      rule: Rule.Contexts,
      message: `"${specifier}" enters the shared package units by a relative path: import its public entry "@comptoir/units"`,
    });
  });

  it("AC4: allows a shared package its own files", () => {
    expect(judge("packages/units/src/index.ts", "./money.ts")).toBeUndefined();
    expect(
      judge("packages/units/src/money.test.ts", "@comptoir/units/src/money.ts"),
    ).toBeUndefined();
  });

  it("AC4: allows the public entry of another context", () => {
    expect(judge(APPLICATION_FILE, "@comptoir/orders")).toBeUndefined();
    expect(judge(APP_FILE, "@comptoir/menus")).toBeUndefined();
  });
});

describe("a domain layer", () => {
  const refusal = (specifier: string) => ({
    rule: Rule.Domain,
    message: `"${specifier}" is not allowed in a domain layer, which imports no framework, no ORM and no Node module: only its own files and the shared packages of @comptoir (@comptoir/units)`,
  });

  it.each([
    ["a Node IO module", "node:fs/promises"],
    ["a Node module without its prefix", "fs"],
    ["a framework, an example", "hono"],
    ["an ORM, an example", "drizzle-orm"],
    ["another context", "@comptoir/orders"],
  ])("AC3: refuses %s", (_what, specifier) => {
    expect(judge(DOMAIN_FILE, specifier)).toEqual(refusal(specifier));
  });

  it("AC3: refuses a test package outside test code", () => {
    expect(judge(DOMAIN_FILE, "vitest")).toEqual(refusal("vitest"));
  });

  it("AC4: allows a shared package", () => {
    expect(judge(DOMAIN_FILE, "@comptoir/units")).toBeUndefined();
  });

  it("AC4: allows a Node module and a package in the other layers", () => {
    expect(judge(INFRASTRUCTURE_FILE, "node:fs/promises")).toBeUndefined();
    expect(judge(APPLICATION_FILE, "hono")).toBeUndefined();
  });
});

describe("test code", () => {
  it.each([
    ["a test file", DOMAIN_TEST_FILE],
    ["a file of a testing folder in a layer", DOMAIN_BUILDER_FILE],
    ["a file of the testing folder beside the layers", TESTING_FILE],
  ])(
    "AC4: allows %s to import every layer and the testing folders of its context",
    (_what, file) => {
      const toward = (target: string) => {
        const path = posix.relative(posix.dirname(file), target);
        return path.startsWith(".") ? path : `./${path}`;
      };

      expect(judge(file, toward(INFRASTRUCTURE_FILE))).toBeUndefined();
      expect(judge(file, toward("packages/menus/src/presentation/recipes.ts"))).toBeUndefined();
      expect(judge(file, toward("packages/menus/src/testing/a-kitchen.ts"))).toBeUndefined();
      expect(
        judge(file, toward("packages/menus/src/domain/testing/a-component.ts")),
      ).toBeUndefined();
    },
  );

  it("AC4: allows the test code of a domain layer to import a test package, a shared package and the public entry of another context", () => {
    expect(judge(DOMAIN_TEST_FILE, "vitest")).toBeUndefined();
    expect(judge(DOMAIN_TEST_FILE, "@comptoir/units")).toBeUndefined();
    expect(judge(DOMAIN_BUILDER_FILE, "@comptoir/orders")).toBeUndefined();
  });

  it.each([
    ["a Node IO module", "node:fs/promises"],
    ["a framework, an example", "hono"],
  ])("AC3: refuses %s in the test code of a domain layer", (_what, specifier) => {
    expect(judge(DOMAIN_TEST_FILE, specifier)).toEqual({
      rule: Rule.Domain,
      message: `"${specifier}" is not allowed in the test code of a domain layer, which imports only the test packages (vitest), the shared packages of @comptoir (@comptoir/units) and the public entry of another context`,
    });
  });

  it("AC2: refuses test code that enters another context other than by its public entry", () => {
    expect(judge(DOMAIN_TEST_FILE, "@comptoir/orders/src/domain/offer.ts")?.rule).toBe(
      Rule.Contexts,
    );
    expect(judge(TESTING_FILE, "../../../orders/src/testing/an-offer.ts")?.rule).toBe(
      Rule.Contexts,
    );
  });

  it.each([
    ["a test file", "packages/menus/src/application/cost-recipe.test.ts"],
    ["a test file of a domain layer", DOMAIN_TEST_FILE],
    ["a file of a testing folder", TESTING_FILE],
    ["a journey", JOURNEY_FILE],
    ["a file of the testing folder of the journeys", JOURNEY_SETUP_FILE],
  ])(
    "allows %s to import the testing entry of a context and of a shared package",
    (_what, file) => {
      expect(judge(file, "@comptoir/orders/testing")).toBeUndefined();
      expect(judge(file, "@comptoir/orders/testing/an-offer")).toBeUndefined();
      expect(judge(file, "@comptoir/units/testing")).toBeUndefined();
    },
  );

  it.each([
    ["a file of a layer", APPLICATION_FILE, "@comptoir/orders/testing", "orders context"],
    ["a file of a domain layer", DOMAIN_FILE, "@comptoir/units/testing", "shared package units"],
    ["the public entry", ENTRY_FILE, "@comptoir/orders/testing", "orders context"],
    [
      "a file of a layer, by an entry under the testing one",
      APPLICATION_FILE,
      "@comptoir/orders/testing/an-offer",
      "orders context",
    ],
    ["a file outside every context", APP_FILE, "@comptoir/orders/testing", "orders context"],
    ["a file outside every context", APP_FILE, "@comptoir/units/testing", "shared package units"],
  ])("refuses %s that imports a testing entry", (_what, file, specifier, owner) => {
    expect(judge(file, specifier)).toEqual({
      rule: Rule.Testing,
      message: `"${specifier}" is the testing entry of the ${owner}: it is test code, which production code does not import`,
    });
  });

  it.each([
    ["a file of a layer", APPLICATION_FILE, "../testing/recipes-matchers.ts"],
    ["a file of a layer", DOMAIN_FILE, "./testing/a-recipe.ts"],
    ["a file of a layer", DOMAIN_FILE, "./recipe.test.ts"],
    ["the public entry", ENTRY_FILE, "./testing/recipes-matchers.ts"],
    ["a file outside every context", APP_FILE, "./testing/a-page.ts"],
  ])("refuses %s that imports test code", (_what, file, specifier) => {
    expect(judge(file, specifier)).toEqual({
      rule: Rule.Testing,
      message: `"${specifier}" is test code: production code imports no test file and no file of a testing folder`,
    });
  });
});

describe("production code", () => {
  const UNITS_FILE = "packages/units/src/money.ts";
  const refusal = (specifier: string, folder: string) => ({
    rule: Rule.Dependencies,
    message: `"${specifier}" is in the devDependencies of ${folder}/package.json alone, installed for its tests and its tools: production code imports only a package its dependencies list`,
  });

  it.each([
    ["a package", "fast-check"],
    ["a path inside a package", "fast-check/arbitraries"],
    ["a package of a scope", "@example/builders"],
    ["a path inside a package of a scope", "@example/builders/money"],
  ])("refuses %s its package.json lists in devDependencies alone", (_what, specifier) => {
    expect(judge(UNITS_FILE, specifier)).toEqual(refusal(specifier, "packages/units"));
  });

  it("refuses a package of the workspace an application lists in devDependencies alone", () => {
    expect(judge(APP_FILE, "@comptoir/till")).toEqual(refusal("@comptoir/till", "apps/web"));
  });

  it.each([
    ["a test file", "packages/units/src/money.test.ts"],
    ["a type test", "packages/units/src/money.test-d.ts"],
    ["a file of a testing folder", "packages/units/src/testing/examples.ts"],
    ["a journey", JOURNEY_FILE],
    ["a configuration beside the source folders of the package", "packages/units/vitest.config.ts"],
  ])("allows %s to import what devDependencies list", (_what, file) => {
    expect(judge(file, "fast-check")).toBeUndefined();
    expect(judge(file, "@comptoir/till")).toBeUndefined();
    expect(judge(file, "vitest")).toBeUndefined();
  });

  it("allows a package another package lists in devDependencies, and one whose name only starts alike", () => {
    expect(judge(APPLICATION_FILE, "fast-check")).toBeUndefined();
    expect(judge(UNITS_FILE, "fast-checker")).toBeUndefined();
  });

  it.each([
    ["a test package", "vitest"],
    ["a path inside a test package", "vitest/config"],
  ])("refuses %s, whatever its package.json lists", (_what, specifier) => {
    expect(judge(APPLICATION_FILE, specifier)).toEqual({
      rule: Rule.Testing,
      message: `"${specifier}" is a test package (vitest): production code does not import it`,
    });
  });
});

describe("an import the check cannot follow", () => {
  it.each([DOMAIN_FILE, DOMAIN_TEST_FILE, APP_FILE])(
    "refuses in %s a specifier that is not a plain string",
    (file) => {
      expect(judge(file, undefined)).toEqual({
        rule: Rule.Layers,
        message: "this import cannot be followed: its specifier is not a plain string",
      });
    },
  );

  it("refuses a specifier that starts with #", () => {
    expect(judge(APPLICATION_FILE, "#orders/offer")).toEqual({
      rule: Rule.Layers,
      message:
        '"#orders/offer" cannot be followed: a specifier that starts with # is resolved by the `imports` of a package.json',
    });
  });
});

describe("the check of a repository", () => {
  afterEach(removeWorkspaces);

  async function refusedIn(files: ReadonlyMap<string, string>) {
    const workspace = aWorkspace();
    for (const [path, text] of files) {
      workspace.withFile(path, text);
    }
    const violations = await checkArchitecture(await workspace.write());
    return violations.map(({ file, line, rule }) => ({ file, line, rule }));
  }

  it("AC3: reads `import = require`, `require` and an import whose specifier is computed", async () => {
    const refused = await refusedIn(
      new Map([
        ["packages/menus/src/domain/label.cts", '\nimport fs = require("node:fs");\n'],
        ["packages/menus/src/domain/portion.cts", 'export import fs = require("node:fs");\n'],
        ["packages/menus/src/domain/season.ts", 'const fs = require("node:fs");\n'],
        [
          "packages/menus/src/domain/unit.ts",
          'const name = "node:fs";\nexport const fs = await import(name);\nexport type Files = import(name).Stats;\nrequire(name);\n',
        ],
      ]),
    );

    expect(refused).toEqual([
      { file: "packages/menus/src/domain/label.cts", line: 2, rule: Rule.Domain },
      { file: "packages/menus/src/domain/portion.cts", line: 1, rule: Rule.Domain },
      { file: "packages/menus/src/domain/season.ts", line: 1, rule: Rule.Domain },
      { file: "packages/menus/src/domain/unit.ts", line: 2, rule: Rule.Layers },
      { file: "packages/menus/src/domain/unit.ts", line: 3, rule: Rule.Layers },
      { file: "packages/menus/src/domain/unit.ts", line: 4, rule: Rule.Layers },
    ]);
  });

  it("AC3: reads the JavaScript files", async () => {
    const refused = await refusedIn(
      new Map([
        ["packages/menus/src/domain/label.js", 'import "node:fs";\n'],
        ["packages/menus/src/domain/portion.jsx", 'import "node:fs";\n'],
        ["packages/menus/src/domain/season.mjs", 'import "node:fs";\n'],
        ["packages/menus/src/domain/unit.cjs", 'require("node:fs");\n'],
      ]),
    );

    expect(refused).toEqual([
      { file: "packages/menus/src/domain/label.js", line: 1, rule: Rule.Domain },
      { file: "packages/menus/src/domain/portion.jsx", line: 1, rule: Rule.Domain },
      { file: "packages/menus/src/domain/season.mjs", line: 1, rule: Rule.Domain },
      { file: "packages/menus/src/domain/unit.cjs", line: 1, rule: Rule.Domain },
    ]);
  });

  it("CPT-04.3: reads neither what a build wrote nor an installed package, which are not the project's sources", async () => {
    const root = await aWorkspace()
      .withFile("apps/web/dist/assets/index-0a1b2c3d.js", "const page = name;\nimport(page);\n")
      .withFile("apps/web/node_modules/example/index.js", "import(name);\n")
      .withFile("apps/web/src/main.ts", "import(name);\n")
      .write();

    const violations = await checkArchitecture(root);

    expect(violations.map(({ file, line, rule }) => ({ file, line, rule }))).toEqual([
      { file: "apps/web/src/main.ts", line: 1, rule: Rule.Layers },
    ]);
  });

  it("AC1, AC2, AC3: names the file, the line and the rule of each refused import", async () => {
    const root = await aWorkspace()
      .withFile(
        "packages/menus/src/domain/yield.ts",
        '// An example.\nimport type { Component } from "./component.ts";\nimport type { Files } from "../infrastructure/recipe-files.ts";\n',
      )
      .withFile(
        "packages/menus/src/application/list-offers.ts",
        'export type Offers = import("@comptoir/orders/src/domain/offer.ts").Offer[];\n',
      )
      .withFile(
        "packages/menus/src/domain/technical-sheet.ts",
        '\n\nexport async function print() {\n  await import("node:fs");\n}\n',
      )
      .withFile(
        "packages/menus/src/application/print-recipe.ts",
        'export type { Recipe } from "../domain/recipe.ts";\nexport * from "../presentation/recipes.ts";\n',
      )
      .write();

    const violations = await checkArchitecture(root);

    expect(violations.map(({ file, line, rule }) => ({ file, line, rule }))).toEqual([
      { file: "packages/menus/src/application/list-offers.ts", line: 1, rule: Rule.Contexts },
      { file: "packages/menus/src/application/print-recipe.ts", line: 2, rule: Rule.Layers },
      { file: "packages/menus/src/domain/technical-sheet.ts", line: 4, rule: Rule.Domain },
      { file: "packages/menus/src/domain/yield.ts", line: 3, rule: Rule.Layers },
    ]);
  });

  it("AC2: reads the applications as it reads the packages", async () => {
    const root = await aWorkspace()
      .withFile(
        "apps/web/src/main.ts",
        'import "@comptoir/menus";\nimport "@comptoir/menus/src/domain/recipe.ts";\n',
      )
      .write();

    expect(await checkArchitecture(root)).toEqual([
      {
        file: "apps/web/src/main.ts",
        line: 2,
        rule: Rule.Contexts,
        message:
          '"@comptoir/menus/src/domain/recipe.ts" is a deep path of the menus context: enter it through an entry its package.json declares ("@comptoir/menus")',
      },
    ]);
  });

  it("reads the entries of a context and of a shared package in the `exports` of their package.json", async () => {
    // Examples, on a fictional case.
    const manifest = (name: string) =>
      `${JSON.stringify({
        name,
        exports: {
          ".": "./src/index.ts",
          "./offer-rule": "./src/domain/offer.ts",
          "./testing": "./src/testing/index.ts",
        },
      })}\n`;
    const root = await aWorkspace()
      .withFile("packages/orders/package.json", manifest("@comptoir/orders"))
      .withFile("packages/units/package.json", manifest("@comptoir/units"))
      .withFile(
        "apps/web/src/main.ts",
        'import "@comptoir/orders/offer-rule";\nimport "@comptoir/units/offer-rule";\nimport "@comptoir/orders/testing";\nimport "@comptoir/orders/src/domain/offer.ts";\n',
      )
      .withFile(
        "apps/web/e2e/home.e2e.test.ts",
        'import "@comptoir/orders/testing";\nimport "@comptoir/units/testing";\n',
      )
      .write();

    expect(await checkArchitecture(root)).toEqual([
      {
        file: "apps/web/src/main.ts",
        line: 3,
        rule: Rule.Testing,
        message:
          '"@comptoir/orders/testing" is the testing entry of the orders context: it is test code, which production code does not import',
      },
      {
        file: "apps/web/src/main.ts",
        line: 4,
        rule: Rule.Contexts,
        message:
          '"@comptoir/orders/src/domain/offer.ts" is a deep path of the orders context: enter it through an entry its package.json declares ("@comptoir/orders", "@comptoir/orders/offer-rule", "@comptoir/orders/testing")',
      },
    ]);
  });

  it("reads what the package.json of each package and application lists in devDependencies alone", async () => {
    // Examples, on a fictional case.
    const manifest = `${JSON.stringify({
      dependencies: { "exact-numbers": "1.0.0" },
      peerDependencies: { "number-formats": "1.0.0" },
      optionalDependencies: { "fast-numbers": "1.0.0" },
      devDependencies: {
        "exact-numbers": "1.0.0",
        "number-formats": "1.0.0",
        "fast-numbers": "1.0.0",
        "fast-check": "1.0.0",
      },
    })}\n`;
    const imports =
      'import "exact-numbers";\nimport "number-formats";\nimport "fast-numbers";\nimport "fast-check";\n';
    const root = await aWorkspace()
      .withFile("packages/units/package.json", manifest)
      .withFile("packages/units/src/money.ts", imports)
      .withFile("packages/units/src/money.test.ts", imports)
      .withFile("packages/units/vitest.config.ts", imports)
      .withFile("apps/web/package.json", manifest)
      .withFile("apps/web/src/price.ts", imports)
      .withFile("packages/menus/src/application/cost-recipe.ts", imports)
      .write();

    const violations = await checkArchitecture(root);

    expect(violations.map(({ file, line, rule }) => ({ file, line, rule }))).toEqual([
      { file: "apps/web/src/price.ts", line: 4, rule: Rule.Dependencies },
      { file: "packages/units/src/money.ts", line: 4, rule: Rule.Dependencies },
    ]);
  });

  it("AC1: refuses a file of a context outside its layers, its public entry and its testing folder", async () => {
    const root = await aWorkspace()
      .withFile("packages/menus/src/costing.ts", '\nimport "./infrastructure/recipe-files.ts";\n')
      .withFile("packages/menus/src/costing.test.ts", 'import "./costing.ts";\n')
      .write();

    expect(await checkArchitecture(root)).toEqual([
      {
        file: "packages/menus/src/costing.test.ts",
        line: 1,
        rule: Rule.Layers,
        message:
          "this file is outside every layer of the menus context: beside the layers sit only the public entry packages/menus/src/index.ts and the folder packages/menus/src/testing/",
      },
      {
        file: "packages/menus/src/costing.test.ts",
        line: 1,
        rule: Rule.Layers,
        message: '"./costing.ts" is outside every layer of the menus context',
      },
      {
        file: "packages/menus/src/costing.ts",
        line: 1,
        rule: Rule.Layers,
        message:
          "this file is outside every layer of the menus context: beside the layers sit only the public entry packages/menus/src/index.ts and the folder packages/menus/src/testing/",
      },
    ]);
  });

  it("AC4: allows a context its files beside its source folder, such as a configuration of the package", async () => {
    const root = await aWorkspace()
      .withFile("packages/menus/vitest.config.ts", "export default {};\n")
      .write();

    expect(await checkArchitecture(root)).toEqual([]);
  });

  it("AC4: allows in the test code of a domain layer the test packages the repository declares", async () => {
    const root = await aWorkspace()
      .withFile(
        ".paddock/architecture.yaml",
        'contexts: [menus, orders]\nlayers: [domain, application, infrastructure, presentation]\nshared: [units]\ntest-packages: [vitest, fast-check]\npaths: ["packages/{context}/src/{layer}"]\n',
      )
      .withFile("packages/menus/src/domain/recipe.test.ts", 'import "fast-check";\n')
      .write();

    expect(await checkArchitecture(root)).toEqual([]);
  });

  it("AC4: finds nothing in a repository without any such import", async () => {
    const root = await aWorkspace().write();

    expect(await checkArchitecture(root)).toEqual([]);
  });
});

describe("the reading of the imports", () => {
  afterEach(removeWorkspaces);

  it("stops a TypeScript process that does not answer, and says so", async () => {
    const root = await aWorkspace().write();
    const executable = join(root, "silent-compiler");
    await writeFile(executable, "#!/bin/sh\nexec sleep 60\n", { mode: 0o755 });

    const reading = readImports(root, ["apps/web/src/main.ts"], { executable, timeLimitMs: 250 });

    const fault = await reading.catch((thrown: unknown) => thrown);
    expect(fault).toBeInstanceOf(CheckFault);
    const [, silentProcess] =
      /^the TypeScript process (\d+) did not answer within 0\.25 s: it was stopped$/.exec(
        String(fault instanceof Error ? fault.message : fault),
      ) ?? [];
    expect(() => process.kill(Number(silentProcess), 0)).toThrow("ESRCH");
  });
});

describe("the command", () => {
  afterEach(removeWorkspaces);

  const MAIN = fileURLToPath(new URL("./main.ts", import.meta.url));

  // The run ends with the test that asked for it: `signal` is the one of the test, which Vitest
  // aborts when the test times out. A run killed by a signal is a failure, never a passing run.
  function runCheckIn(
    root: string,
    signal: AbortSignal,
  ): Promise<{ code: number; output: string }> {
    return new Promise((resolve, reject) => {
      execFile(process.execPath, [MAIN], { cwd: root, signal }, (error, stdout, stderr) => {
        if (error === null) {
          resolve({ code: 0, output: stdout + stderr });
        } else if (typeof error.code === "number") {
          resolve({ code: error.code, output: stdout + stderr });
        } else {
          reject(error);
        }
      });
    });
  }

  it("AC1: fails and prints one line for a refused import", async ({ signal }) => {
    const root = await aWorkspace()
      .withFile(
        "packages/menus/src/domain/yield.ts",
        'import "./component.ts";\nimport "../infrastructure/recipe-files.ts";\n',
      )
      .write();

    expect(await runCheckIn(root, signal)).toEqual({
      code: 1,
      output:
        'packages/menus/src/domain/yield.ts:2: layers: "../infrastructure/recipe-files.ts" is in the infrastructure layer: the domain layer imports only domain\n',
    });
  });

  const DECLARATION = ".paddock/architecture.yaml";
  const declaring = (changed: Readonly<Record<string, string>>) =>
    Object.entries({
      contexts: "[menus, orders]",
      layers: "[domain, application, infrastructure, presentation]",
      shared: "[units]",
      "test-packages": "[vitest]",
      paths: '["packages/{context}/src/{layer}"]',
      ...changed,
    })
      .map(([key, value]) => `${key}: ${value}\n`)
      .join("");

  const unheldDeclarations: readonly (readonly [
    string,
    Readonly<Record<string, string>>,
    string,
  ])[] = [
    [
      "no path",
      { paths: "[]" },
      "`paths` needs at least one path, such as packages/{context}/src/{layer}",
    ],
    [
      "paths that are not a list",
      { paths: "packages/{context}/src/{layer}" },
      "`paths` needs a list of names, such as [domain, application]",
    ],
    [
      "a path without its context",
      { paths: '["packages/menus/src/{layer}"]' },
      'the path "packages/menus/src/{layer}" needs {context} and {layer}',
    ],
    [
      "a path without its layer",
      { paths: '["packages/{context}/src"]' },
      'the path "packages/{context}/src" needs {context} and {layer}',
    ],
    [
      "layers without the domain",
      { layers: "[application, infrastructure]" },
      "`layers` needs the layer domain",
    ],
    [
      "contexts that are not names",
      { contexts: "[menus, 12]" },
      "`contexts` needs a list of names, such as [domain, application]",
    ],
    [
      "shared packages that are not a list",
      { shared: "units" },
      "`shared` needs a list of names, such as [domain, application]",
    ],
    [
      "test packages that are not a list",
      { "test-packages": "{ vitest: true }" },
      "`test-packages` needs a list of names, such as [domain, application]",
    ],
  ];

  it.for(unheldDeclarations)(
    "fails in one line on a declaration with %s",
    async ([_what, changed, message], { signal }) => {
      const root = await aWorkspace().withFile(DECLARATION, declaring(changed)).write();

      expect(await runCheckIn(root, signal)).toEqual({
        code: 1,
        output: `${DECLARATION}: ${message}\n`,
      });
    },
  );

  it("fails in one line on a package.json of a context that is not JSON", async ({ signal }) => {
    const root = await aWorkspace().withFile("packages/orders/package.json", "{\n").write();

    expect(await runCheckIn(root, signal)).toEqual({
      code: 1,
      output: "packages/orders/package.json: this file is not JSON\n",
    });
  });

  it("fails in one line on a package.json of another package that is not JSON", async ({
    signal,
  }) => {
    const root = await aWorkspace().withFile("apps/web/package.json", "{\n").write();

    expect(await runCheckIn(root, signal)).toEqual({
      code: 1,
      output: "apps/web/package.json: this file is not JSON\n",
    });
  });

  it("fails in one line without a declaration", async ({ signal }) => {
    const root = await aWorkspace().withoutFile(DECLARATION).write();

    expect(await runCheckIn(root, signal)).toEqual({
      code: 1,
      output: `${DECLARATION}: this file is missing\n`,
    });
  });

  it("fails in one line on a declaration that is not YAML", async ({ signal }) => {
    const root = await aWorkspace().withFile(DECLARATION, "contexts: [menus\n").write();

    const { code, output } = await runCheckIn(root, signal);

    expect(code).toBe(1);
    expect(output).toMatch(/^\.paddock\/architecture\.yaml: this file is not YAML: [^\n]+\n$/);
  });

  it("AC4: passes and prints nothing without any such import", async ({ signal }) => {
    const root = await aWorkspace().write();

    expect(await runCheckIn(root, signal)).toEqual({ code: 0, output: "" });
  });
});
