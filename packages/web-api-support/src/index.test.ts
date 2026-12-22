import { mkdir, mkdtemp, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { findUnsupportedWebApis, WebApiReadingFault } from "./index.ts";

process.env.BROWSERSLIST_IGNORE_OLD_DATA = "1";

// Examples, on a fictional case: a project whose target is Safari 13.1, the DOM of TypeScript.
const PROJECT = "tsconfig.json";
const CONFIG = JSON.stringify({
  compilerOptions: {
    target: "es2019",
    lib: ["es2019", "dom", "dom.iterable"],
    strict: true,
    noEmit: true,
    skipLibCheck: true,
    types: [],
  },
  include: ["src"],
});

const written: string[] = [];

/** A project of examples in a temporary folder, for a target; gives its root. */
async function aProject(
  files: Readonly<Record<string, string>>,
  target = "safari >= 13.1",
): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), "comptoir-web-apis-")));
  written.push(root);
  const all = {
    "package.json": JSON.stringify({ browserslist: target }),
    [PROJECT]: CONFIG,
    ...files,
  };
  for (const [path, text] of Object.entries(all)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), text);
  }
  return root;
}

/** What is found in the files of a project, each as `<file>:<line> <rule> <api>`. */
async function foundIn(
  files: Readonly<Record<string, string>>,
  target?: string,
): Promise<readonly string[]> {
  const root = await aProject(files, target);
  const found = await findUnsupportedWebApis({ root, project: PROJECT, files: Object.keys(files) });
  return found.map(({ file, line, rule, api }) => `${file}:${line} ${rule} ${api}`);
}

describe("the Web APIs of a project read against Safari 13.1", () => {
  afterEach(async () => {
    await Promise.all(written.splice(0).map((root) => rm(root, { recursive: true })));
  });

  it("finds a global Safari 13.1 lacks, with its sentence", async () => {
    const root = await aProject({ "src/copy.ts": "export const copy = structuredClone({});\n" });
    expect(
      await findUnsupportedWebApis({ root, project: PROJECT, files: ["src/copy.ts"] }),
    ).toEqual([
      {
        file: "src/copy.ts",
        line: 1,
        rule: "compat",
        api: "structuredClone",
        message: "structuredClone is not supported in Safari 13.1",
      },
    ]);
  });

  it("passes what Safari 13.1 has: ResizeObserver", async () => {
    const watch =
      "export const watch = (element: Element) =>\n  new ResizeObserver(() => undefined).observe(element);\n";
    expect(await foundIn({ "src/watch.ts": watch })).toEqual([]);
  });

  it("finds a member of the DOM Safari 13.1 lacks, read on the type of its receiver", async () => {
    const members = [
      "export const clear = (element: HTMLElement) => element.replaceChildren();",
      'export const open = () => document.querySelector("dialog")?.showModal();',
      "export const shut = (element: HTMLElement) => {\n  element.inert = true;\n};",
      "export const stop = (signal: AbortSignal) => signal.throwIfAborted();",
      'export const named = (element: HTMLDivElement) => element["replaceChildren"]();',
      "export const either = (element: HTMLDialogElement | HTMLDetailsElement) =>\n  element.replaceChildren();",
    ].join("\n");
    expect(await foundIn({ "src/members.ts": `${members}\n` })).toEqual([
      "src/members.ts:1 member Element.replaceChildren",
      "src/members.ts:2 member HTMLDialogElement.showModal",
      "src/members.ts:4 member HTMLElement.inert",
      "src/members.ts:6 member AbortSignal.throwIfAborted",
      "src/members.ts:7 member Element.replaceChildren",
      "src/members.ts:9 member Element.replaceChildren",
    ]);
  });

  it("passes the members Safari 13.1 has, and a member of the code that has a name of the DOM", async () => {
    const members = [
      "export const append = (element: HTMLElement) => element.append(document.createTextNode(''));",
      "export const show = (element: HTMLElement) => element.focus();",
      "export const aborted = (signal: AbortSignal) => signal.aborted;",
      "type Dialog = { readonly showModal: () => void };",
      "export const open = (dialog: Dialog) => dialog.showModal();",
      "interface AbortSignal {\n  throwIfAborted(): void;\n}",
      "export const stop = (signal: AbortSignal) => signal.throwIfAborted();",
    ].join("\n");
    expect(await foundIn({ "src/members.ts": `${members}\n` })).toEqual([]);
  });

  it("finds a member of the DOM read on an intersection, as React types the target of an event", async () => {
    const capture =
      "export const capture = (target: EventTarget & HTMLButtonElement) =>\n  target.setPointerCapture(1);\n";
    expect(await foundIn({ "src/capture.ts": capture }, "safari >= 11.1")).toEqual([
      "src/capture.ts:2 member Element.setPointerCapture",
    ]);
  });

  it("finds a member the target has in part, unless its part is taken", async () => {
    const files = {
      "src/ratio.ts":
        "export const ratio = (view: Window & typeof globalThis) => view.devicePixelRatio;\n",
    };
    expect(await foundIn(files, "safari >= 11.1")).toEqual([
      "src/ratio.ts:1 member Window.devicePixelRatio",
    ]);
    const root = await aProject(files, "safari >= 11.1");
    expect(
      await findUnsupportedWebApis({
        root,
        project: PROJECT,
        files: Object.keys(files),
        partialTaken: ["Window.devicePixelRatio"],
      }),
    ).toEqual([]);
  });

  it("finds an event Safari 11.1 never sends, as a prop of an element of the DOM and as the name given to a listener", async () => {
    const events = [
      "export const Row = () => <div onPointerMove={() => undefined} onMouseMove={() => undefined} />;",
      "export const Grip = () => <button type='button' onPointerDownCapture={() => undefined} />;",
      "export const listen = (listener: () => void) => {",
      '  document.addEventListener("pointerdown", listener, true);',
      '  window.removeEventListener("pointerup", listener);',
      '  document.addEventListener("mousedown", listener, true);',
      "};",
    ].join("\n");
    expect(await foundIn({ "src/events.tsx": `${events}\n` }, "safari >= 11.1")).toEqual([
      "src/events.tsx:1 event Element.pointermove_event",
      "src/events.tsx:2 event Element.pointerdown_event",
      "src/events.tsx:4 event Element.pointerdown_event",
      "src/events.tsx:5 event Element.pointerup_event",
    ]);
  });

  it("passes an event chosen at run time, the prop of a component, and pointer events where the target sends them", async () => {
    const chosen = [
      "const Menu = (_: { readonly onPointerMove: () => void }) => null;",
      "export const Shown = () => <Menu onPointerMove={() => undefined} />;",
      'const press = "PointerEvent" in window ? "pointerdown" : "mousedown";',
      "export const listen = (listener: () => void) => document.addEventListener(press, listener);",
    ].join("\n");
    expect(await foundIn({ "src/chosen.tsx": `${chosen}\n` }, "safari >= 11.1")).toEqual([]);
    const later =
      'export const listen = (listener: () => void) =>\n  document.addEventListener("pointerdown", listener);\n';
    expect(await foundIn({ "src/later.ts": later })).toEqual([]);
  });

  it("finds a global declared by hand, which would hide it", async () => {
    const declared = [
      "declare const crypto: { randomUUID(): string };",
      "export const newId = () => crypto.randomUUID();",
      "declare function structuredClone<T>(value: T): T;",
      "declare global {\n  interface Window {\n    readonly example: string;\n  }\n}",
    ].join("\n");
    expect(await foundIn({ "src/declared.ts": `${declared}\n` })).toEqual([
      "src/declared.ts:1 declared crypto",
      "src/declared.ts:3 declared structuredClone",
      "src/declared.ts:4 declared global",
    ]);
  });

  it("refuses a comment that would turn a rule off", async () => {
    const root = await aProject({
      "src/copy.ts":
        "// eslint-disable-next-line compat/compat\nexport const copy = structuredClone({});\n",
    });
    await expect(
      findUnsupportedWebApis({ root, project: PROJECT, files: ["src/copy.ts"] }),
    ).rejects.toThrow(
      new WebApiReadingFault(
        "src/copy.ts:1: '// eslint-disable-next-line compat/compat' has no effect because you have 'noInlineConfig' setting in your config.",
      ),
    );
  });

  it("refuses a file it cannot parse, with its file and its line", async () => {
    const root = await aProject({ "src/broken.ts": "export const broken = ;\n" });
    await expect(
      findUnsupportedWebApis({ root, project: PROJECT, files: ["src/broken.ts"] }),
    ).rejects.toThrow(
      new WebApiReadingFault("src/broken.ts:1: Parsing error: Expression expected."),
    );
  });
});
