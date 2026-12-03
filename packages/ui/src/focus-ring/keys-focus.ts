/**
 * The class the root element holds while the focus rings of the controls show: the stylesheets
 * draw a ring on `:focus` under it, where `:focus-visible` would be used, which Safari 13.1 lacks.
 */
export const KEYS_FOCUS_CLASS = "ui-keys-focus";

// The keys that, pressed alone, move no focus: a key held for a click (Shift with a click, Command
// with a click) shows no ring.
const MODIFIER_KEYS: ReadonlySet<string> = new Set(["Shift", "Control", "Alt", "Meta"]);

// The documents already followed: a second call adds no second set of listeners.
const followed = new WeakSet<Document>();

/**
 * Shows the focus rings as `:focus-visible` shows them in a browser that has it: the root element
 * holds `KEYS_FOCUS_CLASS` from the first moment and after any key but a modifier pressed alone,
 * and loses it on every press of the pointer, whether the press focuses something or not (Safari
 * focuses no button, link or chip on a press), so that a focus a script moves after a click shows
 * no ring and one it moves after a key does. A control that takes what is typed (an input, a text
 * area) shows its ring however it was focused, by a `:focus` rule of its own. `pointerdown` is not
 * in Safari 13.1: the press is `mousedown`.
 */
export function showFocusRingsFromKeys(document: Document): void {
  if (followed.has(document)) {
    return;
  }
  followed.add(document);
  const root = document.documentElement;
  root.classList.add(KEYS_FOCUS_CLASS);
  document.addEventListener(
    "keydown",
    (event) => {
      if (!MODIFIER_KEYS.has(event.key)) {
        root.classList.add(KEYS_FOCUS_CLASS);
      }
    },
    true,
  );
  document.addEventListener(
    "mousedown",
    () => {
      root.classList.remove(KEYS_FOCUS_CLASS);
    },
    true,
  );
}
