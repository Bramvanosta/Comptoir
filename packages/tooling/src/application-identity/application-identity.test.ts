import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import {
  type ApplicationIdentity,
  identityOf,
  scannedIn,
  writingsIn,
  writingsOf,
} from "./application-identity.ts";

const ROOT = fileURLToPath(new URL("../../../../", import.meta.url));

// An example of an application, fictional.
const EXAMPLE: ApplicationIdentity = {
  productName: "Salon Exemple",
  mainBinaryName: "salon",
  identifier: "com.example.salon-exemple",
};

const CONFIGURATION_OF_THE_EXAMPLE = JSON.stringify({
  productName: EXAMPLE.productName,
  mainBinaryName: EXAMPLE.mainBinaryName,
  identifier: EXAMPLE.identifier,
});

const scriptOf = (...lines: readonly string[]) => lines.join("\n");

describe("a line that writes the identity of the application itself", () => {
  it.each([
    ['echo "Salon Exemple"', 'writes the product name "Salon Exemple"'],
    ["(Salon Exemple)", 'writes the product name "Salon Exemple"'],
    [
      "folder=$HOME/Library/Application Support/com.example.salon-exemple.dev",
      'writes the identifier "com.example.salon-exemple"',
    ],
    [
      "socket=/tmp/com_example_salon_exemple_si.sock",
      'writes the identifier "com.example.salon-exemple" as "com_example_salon_exemple"',
    ],
    ['open "target/release/bundle/macos/salon.app"', 'writes the binary "salon" as its bundle'],
    ["codesign Salon.app", 'writes the binary "salon" as its bundle'],
    ["exec Contents/MacOS/salon --version", 'writes the binary "salon" in its bundle'],
  ])("%s is named with its file and its line", (line, what) => {
    expect(writingsOf("scripts/example.sh", scriptOf("#!/bin/sh", line), EXAMPLE)).toEqual([
      `scripts/example.sh:2: ${what}`,
    ]);
  });

  it.each([
    ["the name in capitals, as a variable", "SALON EXEMPLE_FOLDER=/tmp/example"],
    ["the name followed by a letter", "echo Salon Exemples"],
    ["the name after an underscore", "echo _Salon Exemple"],
    ["the name after a letter", "echo MonSalon Exemple"],
    ["the binary as a crate or a variable", "salon_lib SALON_DATA_FOLDER"],
    ["the binary in a longer name of a bundle", "salonnier.app"],
    ["the binary as a word", "cargo build --bin salon"],
  ])("%s is not a writing", (_, line) => {
    expect(writingsOf("scripts/example.sh", line, EXAMPLE)).toEqual([]);
  });

  it("finds a name that holds a character special to a regular expression as written alone", () => {
    const dotted = { ...EXAMPLE, productName: "Salon.Exemple" };

    expect(writingsOf("scripts/example.sh", "SalonXExemple", dotted)).toEqual([]);
    expect(writingsOf("scripts/example.sh", "Salon.Exemple", dotted)).toEqual([
      'scripts/example.sh:1: writes the product name "Salon.Exemple"',
    ]);
  });
});

it("the configuration of the application names its product name, its binary and its identifier", () => {
  expect(() => identityOf('{ "productName": "Salon Exemple", "mainBinaryName": "salon" }')).toThrow(
    "src-tauri/tauri.conf.json names no productName, no mainBinaryName or no identifier",
  );
});

describe("an example of a repository", () => {
  const made: string[] = [];

  afterEach(async () => {
    await Promise.all(made.splice(0).map((folder) => rm(folder, { recursive: true })));
  });

  async function repositoryOf(files: Readonly<Record<string, string>>): Promise<string> {
    const root = await mkdtemp(join(tmpdir(), "application-identity-"));
    made.push(root);
    await Promise.all(
      Object.entries({ "src-tauri/tauri.conf.json": CONFIGURATION_OF_THE_EXAMPLE, ...files }).map(
        async ([file, text]) => {
          await mkdir(dirname(join(root, file)), { recursive: true });
          await writeFile(join(root, file), text);
        },
      ),
    );
    return root;
  }

  it.each([
    [".github/workflows/release.yaml", "name: Salon Exemple"],
    [".github/workflows/release.yml", "name: Salon Exemple"],
    ["scripts/release/sign.sh", 'echo "Salon Exemple"'],
    ["src-tauri/src/shell/menu.rs", 'const NAME: &str = "Salon Exemple";'],
    ["src-tauri/build.rs", 'const FALLBACK: &str = "Salon Exemple";'],
    ["vitest.config.ts", 'const FALLBACK = "Salon Exemple";'],
    ["apps/web/vite.config.ts", 'const FALLBACK = "Salon Exemple";'],
    ["apps/web/index.html", "<title>Salon Exemple</title>"],
    ["apps/web/src/testing/stage/index.html", "<title>Salon Exemple</title>"],
    ["apps/web/src/texts/catalog.ts", 'productName: "Salon Exemple",'],
    ["src-tauri/tauri.macos.conf.json", '{ "bundle": { "publisher": "Salon Exemple" } }'],
  ])("%s is scanned", async (file, text) => {
    const root = await repositoryOf({ [file]: text });

    expect(await writingsIn(root)).toEqual([`${file}:1: writes the product name "Salon Exemple"`]);
  });

  it.each([
    ["apps/web/src/texts/catalog.test.ts"],
    ["src-tauri/tests/startup.rs"],
    ["src-tauri/tauri.conf.json"],
  ])("%s is not scanned", async (file) => {
    const root = await repositoryOf({ [file]: '{ "productName": "Salon Exemple" }' });

    expect((await scannedIn(root)).map((scanned) => scanned.file)).not.toContain(file);
  });

  it.each([
    ["src-tauri/tauri.macos.conf.json", '  "productName": "Salon",', "productName"],
    ["src-tauri/tauri.macos.conf.json", '  "mainBinaryName" : "salon-mac",', "mainBinaryName"],
    ["src-tauri/tauri.linux.conf.json", '  "identifier": "com.example.other",', "identifier"],
    ["src-tauri/Info.plist", "  <key>CFBundleIdentifier</key>", "CFBundleIdentifier"],
    ["src-tauri/Info.plist", "  <key>CFBundleDisplayName</key>", "CFBundleDisplayName"],
  ])("%s restating %s is named with its line", async (file, line, key) => {
    const root = await repositoryOf({ [file]: scriptOf("{", line, "}") });

    expect(await writingsIn(root)).toEqual([
      `${file}:2: restates ${key}, which src-tauri/tauri.conf.json alone writes`,
    ]);
  });
});

describe("the repository", () => {
  it("scans the files that read the identity of the application", async () => {
    const scanned = (await scannedIn(ROOT)).map(({ file }) => file);

    expect(scanned).toEqual(
      expect.arrayContaining([
        ".github/workflows/ci.yml",
        "scripts/icons.sh",
        "src-tauri/build.rs",
        "src-tauri/src/lib.rs",
        "src-tauri/src/commands/about.rs",
        "vitest.config.ts",
        "apps/web/index.html",
        "apps/web/vite.config.ts",
        "apps/web/vite.stage.config.ts",
        "apps/web/product-name.ts",
        "apps/web/src/testing/stage/index.html",
        "apps/web/src/texts/catalog.ts",
        "apps/web/src/api/desktop-client.ts",
      ]),
    );
  });

  it("writes the name, the binary and the identifier of the application in tauri.conf.json alone", async () => {
    expect(await writingsIn(ROOT)).toEqual([]);
  });
});
