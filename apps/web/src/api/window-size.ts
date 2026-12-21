import { invoke } from "@tauri-apps/api/core";

/** The label of the window the page is in, as Tauri gives it to the page; `main` without it. */
function currentWindowLabel(): string {
  const internals: unknown = Reflect.get(window, "__TAURI_INTERNALS__");
  const metadata: unknown =
    typeof internals === "object" && internals !== null ? Reflect.get(internals, "metadata") : null;
  const current: unknown =
    typeof metadata === "object" && metadata !== null
      ? Reflect.get(metadata, "currentWindow")
      : null;
  const label: unknown =
    typeof current === "object" && current !== null ? Reflect.get(current, "label") : null;
  return typeof label === "string" ? label : "main";
}

/**
 * Sets the size of the window the page is in, in points, as its page measures it: the window of
 * the notes of an update, as high as what it says. Its capability grants it
 * `core:window:allow-set-size`. The command of Tauri's window plugin is called as
 * `Window.setSize` of `@tauri-apps/api/window` calls it, a logical size, without importing that
 * module, whose resources use `Symbol.asyncDispose`, which the Safari of High Sierra lacks.
 */
export function sizeTheWindow(width: number, height: number): Promise<void> {
  return invoke("plugin:window|set_size", {
    label: currentWindowLabel(),
    value: { Logical: { width, height } },
  });
}
