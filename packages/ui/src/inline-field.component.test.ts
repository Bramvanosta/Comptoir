import type { Locator, Page } from "@playwright/test";
import { expect } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";

const KEPT = "Livraison le mardi.";

/** The note of the fixture, what its owner was told it committed, and its switch of refusal. */
async function showTheNote(page: Page): Promise<{
  readonly note: Locator;
  readonly commits: () => Promise<unknown>;
  readonly refuse: Locator;
}> {
  const shown = await openView(page, { component: "editing", state: "note" });
  const told = shown.locator("output");
  return {
    note: shown.getByRole("textbox", { name: "Note du fournisseur" }),
    commits: async () => JSON.parse((await told.textContent()) ?? ""),
    refuse: shown.getByRole("button", { name: "Refuser les envois" }),
  };
}

/** Types a note of two lines at the end of the one kept, Enter between them. */
async function typeTwoLines(page: Page, note: Locator): Promise<void> {
  await note.fill("");
  await page.keyboard.type("Livraison le mercredi.");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Commande la veille.");
}

const TWO_LINES = "Livraison le mercredi.\nCommande la veille.";

for (const modifier of ["Control", "Meta"]) {
  test(`CPT-06.6: in an inline field of several lines, Enter writes a line break and ${modifier} with Enter commits the lines once`, async ({
    page,
  }) => {
    const { note, commits } = await showTheNote(page);

    await typeTwoLines(page, note);
    await expect.poll(commits).toEqual([]);
    await page.keyboard.press(`${modifier}+Enter`);
    await expect.poll(commits).toEqual([TWO_LINES]);
    await expect(note).toBeFocused();
    // Leaving the field after the commit sends nothing more.
    await note.blur();

    await expect(note).toHaveValue(TWO_LINES);
    await expect.poll(commits).toEqual([TWO_LINES]);
  });
}

test("CPT-06.6: in an inline field of several lines, Escape puts the lines kept back and commits nothing", async ({
  page,
}) => {
  const { note, commits } = await showTheNote(page);

  await typeTwoLines(page, note);
  await page.keyboard.press("Escape");
  await note.blur();

  await expect(note).toHaveValue(KEPT);
  await expect.poll(commits).toEqual([]);
});

test("CPT-06.6: lines an inline field of several lines did not keep are said refused, not sent again by leaving the field, and sent again by Control with Enter", async ({
  page,
}) => {
  const { note, commits, refuse } = await showTheNote(page);
  await refuse.click();

  await typeTwoLines(page, note);
  await page.keyboard.press("Control+Enter");
  await expect(note).toHaveAccessibleDescription("La note n'a pas été enregistrée.");
  await note.blur();
  await expect.poll(commits).toEqual([TWO_LINES]);

  await refuse.click();
  await note.focus();
  await page.keyboard.press("Control+Enter");

  await expect(note).toHaveAccessibleDescription("");
  await expect.poll(commits).toEqual([TWO_LINES, TWO_LINES]);
});

/** The size of the control of an inline field, in pixels. */
async function sizeOf(
  control: Locator,
): Promise<{ readonly width: number; readonly height: number }> {
  return await control.evaluate((element) => {
    const { width, height } = element.getBoundingClientRect();
    return { width, height };
  });
}

/**
 * The size `field-sizing: content` gives the control, which Chromium has: a copy of the field put
 * beside it, without what sizes it otherwise, holding what the control holds.
 */
async function sizeFieldSizingGives(
  control: Locator,
): Promise<{ readonly width: number; readonly height: number }> {
  return await control.evaluate((element) => {
    const field = element.closest(".ui-inline-field");
    const copy = field?.querySelector(".ui-inline-copy");
    if (!(element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement)) {
      throw new Error("The control of an inline field is an input or a text area.");
    }
    if (field === null || field === undefined || copy === null || copy === undefined) {
      throw new Error("An inline field holds its control and its copy.");
    }
    const beside = field.cloneNode(true);
    if (!(beside instanceof HTMLElement)) {
      throw new Error("A copy of an element is an element.");
    }
    beside.querySelector(".ui-inline-copy")?.remove();
    const sized = beside.querySelector(".ui-inline-input");
    if (!(sized instanceof HTMLInputElement || sized instanceof HTMLTextAreaElement)) {
      throw new Error("The copy of the field holds its control.");
    }
    sized.value = element.value;
    sized.style.setProperty("field-sizing", "content");
    sized.style.setProperty("width", "auto");
    sized.style.setProperty("min-width", getComputedStyle(copy).minWidth);
    field.after(beside);
    const { width, height } = sized.getBoundingClientRect();
    beside.remove();
    return { width, height };
  });
}

/** Types each text in the control and expects the size `field-sizing: content` gives it. */
async function expectSizedAsTyped(
  control: Locator,
  texts: readonly string[],
): Promise<readonly { readonly width: number; readonly height: number }[]> {
  const sizes = [];
  for (const text of texts) {
    await control.fill(text);
    const size = await sizeOf(control);
    expect(size, `the size of the field holding ${JSON.stringify(text)}`).toEqual(
      await sizeFieldSizingGives(control),
    );
    sizes.push(size);
  }
  return sizes;
}

test("CPT-23.16 AC4: an inline field grows and shrinks with what is typed, as wide as field-sizing makes it and no wider than its place", async ({
  page,
}) => {
  const shown = await openView(page, { component: "inline-field", state: "rest" });
  const note = shown.getByRole("textbox", { name: "Note de Beurre doux" });
  const place = await sizeOf(shown.locator(".column"));

  const [kept, longer, longest, empty, again] = await expectSizedAsTyped(note, [
    "pour les moules",
    "pour les moules et les cercles",
    "pour les moules et les cercles, à beurrer la veille, puis à garder au froid jusqu'au matin",
    "",
    "pour les moules",
  ]);

  expect(longer?.width).toBeGreaterThan(kept?.width ?? 0);
  expect(longest?.width).toBeLessThanOrEqual(place.width);
  expect(empty?.width).toBeLessThan(kept?.width ?? 0);
  expect(again).toEqual(kept);
});

test("CPT-23.16 AC4: the title and the lines of an inline field grow and shrink in height with what they hold, as field-sizing makes them", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const title = await openView(page, { component: "inline-field", state: "title" });
  const name = title.getByRole("textbox", { name: "Nom de la recette" });

  const [short, wrapped, shortAgain] = await expectSizedAsTyped(name, [
    "Tartelette",
    "Tartelette citron meringuée aux zestes de citron vert",
    "Tartelette",
  ]);
  expect(wrapped?.height).toBeGreaterThan(short?.height ?? 0);
  expect(shortAgain).toEqual(short);

  const lines = await openView(page, { component: "inline-field", state: "lines" });
  const note = lines.getByRole("textbox", { name: "Note du fournisseur" });
  const [one, three, oneAgain] = await expectSizedAsTyped(note, [
    "Livraison le mardi.",
    "Livraison le mardi.\nCommande avant midi la veille.\n",
    "Livraison le mardi.",
  ]);
  expect(three?.height).toBeGreaterThan(one?.height ?? 0);
  expect(oneAgain).toEqual(one);
});
