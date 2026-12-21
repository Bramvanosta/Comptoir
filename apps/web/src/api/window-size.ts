import { LogicalSize } from "@tauri-apps/api/dpi";
import { getCurrentWindow } from "@tauri-apps/api/window";

/**
 * Sets the size of the window the page is in, in points, as its page measures it: the window of
 * the notes of an update, as high as what it says. Its capability grants it
 * `core:window:allow-set-size`.
 */
export function sizeTheWindow(width: number, height: number): Promise<void> {
  return getCurrentWindow().setSize(new LogicalSize(width, height));
}
