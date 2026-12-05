import { describe, expect, it } from "vitest";
import { holdScroll, type ScrolledDocument, type StyledElement } from "./scroll-hold.ts";

/** An element whose inline style is a string of the two properties held, empty at first. */
type HeldElement = StyledElement & { readonly attributes: Set<string> };

function anElement(clientWidth: number, offsetWidth = clientWidth): HeldElement {
  const attributes = new Set<string>();
  const style = { overflow: "", paddingRight: "" };
  return {
    clientWidth,
    offsetWidth,
    attributes,
    style,
    getAttribute: (name) =>
      name === "style" && attributes.has("style")
        ? [style.overflow, style.paddingRight].join("")
        : null,
    removeAttribute: (name) => {
      attributes.delete(name);
    },
  };
}

/**
 * A window of 1,280 pixels whose root is narrower by the scrollbar drawn in it, and a body with
 * 16 pixels of room at its end: an example.
 */
function aDocument(scrollbar: number) {
  const root = anElement(1280 - scrollbar);
  const body = anElement(1280 - scrollbar);
  root.attributes.add("style");
  body.attributes.add("style");
  const document: ScrolledDocument<HeldElement> = {
    documentElement: root,
    body,
    defaultView: { innerWidth: 1280, getComputedStyle: () => ({ paddingRight: "16px" }) },
  };
  return { document, root, body };
}

describe("holdScroll", () => {
  it("hides what the root overflows and gives it back once the last hold is released", () => {
    const { document, root } = aDocument(0);
    const first = holdScroll(document);
    const second = holdScroll(document);
    expect(root.style.overflow).toBe("hidden");
    first();
    first();
    expect(root.style.overflow).toBe("hidden");
    second();
    expect(root.style.overflow).toBe("");
    expect(root.attributes.has("style")).toBe(false);
  });

  it("makes up for a scrollbar drawn in the window with as much room at the end of the body", () => {
    const { document, body } = aDocument(15);
    const release = holdScroll(document);
    expect(body.style.paddingRight).toBe("31px");
    release();
    expect(body.style.paddingRight).toBe("");
  });

  it("leaves the room of the body as it is without a scrollbar in the window", () => {
    const { document, body } = aDocument(0);
    const release = holdScroll(document);
    expect(body.style.paddingRight).toBe("");
    release();
  });

  it("holds a column that scrolls on its own too, its scrollbar made up for at its end", () => {
    const { document } = aDocument(0);
    const column = anElement(1033, 1048);
    const release = holdScroll(document, [column]);
    expect([column.style.overflow, column.style.paddingRight]).toEqual(["hidden", "31px"]);
    release();
    expect([column.style.overflow, column.style.paddingRight]).toEqual(["", ""]);
    expect(column.attributes.has("style")).toBe(false);
  });
});
