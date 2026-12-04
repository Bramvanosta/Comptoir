import type { Locator } from "@playwright/test";
import { expect } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";

/** The label as it is drawn, its letters in the case a person reads them. */
function drawnTextOf(label: Locator): Promise<string> {
  return label.evaluate((element) =>
    // biome-ignore lint/performance/useDomNodeTextContent: the text as drawn, in its case, is what is read.
    element instanceof HTMLElement ? element.innerText : "",
  );
}

test("Q-904: an optional field says so after its label, in lower case and once, and is not required", async ({
  page,
}) => {
  const shown = await openView(page, { component: "field", state: "optional" });
  const note = shown.getByRole("textbox", { name: "Note (facultatif)", exact: true });

  await expect(note).toHaveJSProperty("required", false);
  expect(await drawnTextOf(shown.locator("label"))).toBe("Note (facultatif)");
});

test("Q-904: an optional select says so after its label, in lower case and once, and is not required", async ({
  page,
}) => {
  const shown = await openView(page, { component: "select", state: "optional" });
  const kind = shown.getByRole("combobox", { name: "Type d'article (facultatif)", exact: true });

  await expect(kind).not.toHaveAttribute("aria-required", "true");
  expect(await drawnTextOf(shown.locator(".ui-label"))).toBe("Type d'article (facultatif)");
});

test("Q-904: a required field and a required select show nothing more than their label", async ({
  page,
}) => {
  const shown = await openView(page, { component: "form", state: "example" });

  await expect(shown.getByRole("textbox", { name: "E-mail", exact: true })).toBeVisible();
  await expect(shown.getByRole("combobox", { name: "Type d'article", exact: true })).toBeVisible();
  expect(await drawnTextOf(shown.locator(".ui-label").first())).toBe("E-mail");
});
