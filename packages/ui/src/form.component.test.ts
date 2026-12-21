import type { Locator } from "@playwright/test";
import { expect } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";
import { listOf } from "./harness/testing/select.ts";

const EXAMPLE_FORM = { component: "form", state: "example" } as const;
const EMAIL_MISSING = "Écris ton e-mail.";

/** Counts, on the region itself, what is added to it, removed from it or rewritten in it from now on. */
async function countChangesOf(region: Locator): Promise<void> {
  await region.evaluate((element) => {
    element.dataset["changes"] = "0";
    new MutationObserver((changes) => {
      element.dataset["changes"] = String(Number(element.dataset["changes"]) + changes.length);
    }).observe(element, { childList: true, characterData: true, subtree: true });
  });
}

test("CPT-05.3: a field says that it is required, bounds what is typed and tells when it is left", async ({
  page,
}) => {
  const shown = await openView(page, EXAMPLE_FORM);
  const email = shown.getByRole("textbox", { name: "E-mail" });

  await email.focus();
  await page.keyboard.type("patissiere@exemple.test");
  await page.keyboard.press("Tab");

  await expect(email).toHaveJSProperty("required", true);
  await expect(email).toHaveValue("patissiere@exemple.t");
  await expect(shown.getByRole("status")).toHaveText("1");
});

test("CPT-04.3: a field given no value holds what is typed in its input alone, under its name, and writes it in no attribute", async ({
  page,
}) => {
  const shown = await openView(page, EXAMPLE_FORM);
  const email = shown.getByRole("textbox", { name: "E-mail" });

  await email.fill("serveur@exemple.test");
  // A change of the view renders the field again.
  await shown.getByRole("button", { name: "Se connecter" }).click();

  await expect(email).toHaveValue("serveur@exemple.test");
  await expect(email).toHaveAttribute("name", "email");
  expect(await email.getAttribute("value")).toBeNull();
});

test("CPT-05.3: the error of a field is announced once when it appears, describes the input, and a screen brings the focus to the field", async ({
  page,
}) => {
  const shown = await openView(page, EXAMPLE_FORM);
  const email = shown.getByRole("textbox", { name: "E-mail" });
  const announced = shown.locator('[aria-live="polite"]').first();
  const submit = shown.getByRole("button", { name: "Se connecter" });
  await expect(announced).toBeEmpty();

  await submit.click();

  await expect(announced).toHaveText(EMAIL_MISSING);
  await expect(email).toHaveAccessibleDescription(EMAIL_MISSING);
  await expect(email).toBeFocused();
  // The same error given again changes nothing in the region: nothing is announced twice.
  await countChangesOf(announced);
  await submit.click();
  await expect(email).toBeFocused();
  await expect(announced).toHaveAttribute("data-changes", "0");
});

test("CPT-05.3: a select with nothing chosen shows its placeholder at the height of a chosen value, says that it is required, and a screen brings the focus to it", async ({
  page,
}) => {
  const shown = await openView(page, EXAMPLE_FORM);
  const kind = shown.getByRole("combobox", { name: "Type d'article" });
  await expect(kind).toHaveText("Choisis un type");
  await expect(kind).toHaveAttribute("aria-required", "true");
  const heightWithNothingChosen = (await kind.boundingBox())?.height;

  await shown.getByRole("button", { name: "Aller au type" }).click();
  await expect(kind).toBeFocused();
  await page.keyboard.press("Enter");
  await listOf(page).getByRole("option", { name: "Emballages" }).click();

  await expect(kind).toHaveText("Emballages");
  expect((await kind.boundingBox())?.height).toBe(heightWithNothingChosen);
});

test("CPT-05.3: a select whose list has no option is disabled", async ({ page }) => {
  const shown = await openView(page, { component: "select", state: "no-option" });

  await expect(shown.getByRole("combobox", { name: "Fournisseur" })).toBeDisabled();
});

test("CPT-23.11 AC3: a field and a select are named by their label, described by their hint and their error, and invalid while they have the error", async ({
  page,
}) => {
  const shown = await openView(page, { component: "form", state: "described" });
  const price = shown.getByRole("textbox", { name: "Nouveau prix" });
  const kind = shown.getByRole("combobox", { name: "Type d'article" });
  const refuse = shown.getByRole("button", { name: "Refuser" });
  const PRICE_HINT = "Le prix d'un colis, taxes comprises.";
  const KIND_HINT = "Ce qui range l'article dans les listes.";

  await expect(price).toHaveAccessibleDescription(PRICE_HINT);
  await expect(kind).toHaveAccessibleDescription(KIND_HINT);
  for (const control of [price, kind]) {
    await expect(control).not.toHaveAttribute("aria-invalid");
  }

  await refuse.click();
  await expect(price).toHaveAccessibleDescription(`${PRICE_HINT} Écris un montant, comme 9,40.`);
  await expect(kind).toHaveAccessibleDescription(`${KIND_HINT} Choisis le type de cet article.`);
  for (const control of [price, kind]) {
    await expect(control).toHaveAttribute("aria-invalid", "true");
  }

  // The error taken back, the control is valid again and described by its hint alone.
  await refuse.click();
  await expect(price).toHaveAccessibleDescription(PRICE_HINT);
  await expect(kind).toHaveAccessibleDescription(KIND_HINT);
  for (const control of [price, kind]) {
    await expect(control).not.toHaveAttribute("aria-invalid");
  }
});

test("CPT-12.4: a select fitted to its value is as wide as the option it shows, its icon before it, under its label and above its hint", async ({
  page,
}) => {
  const shown = await openView(page, { component: "select", state: "fitted" });
  const zone = shown.getByRole("combobox", { name: "Fuseau horaire" });

  await expect(zone).toHaveText("Europe/Paris, heure de Paris");
  await expect(zone).toHaveAccessibleDescription("Il dit quel jour on est.");
  const [select, field, icon] = [
    await zone.boundingBox(),
    await shown.locator(".ui-field").boundingBox(),
    await zone.locator("svg").first().boundingBox(),
  ];
  if (select === null || field === null || icon === null) {
    throw new Error("the select of the view is not drawn");
  }
  expect(select.width).toBeLessThan(field.width);
  expect(select.x).toBe(field.x);
  expect(icon.width).toBe(15);
});

test("Recette 0.3.0-rc.2 CPT-21: a field that wraps is one line as high as every control, grows with its text, and Return writes no line break", async ({
  page,
}) => {
  const shown = await openView(page, { component: "field", state: "wrapping" });
  const note = shown.getByRole("textbox", { name: "Note de l'offre" });
  await note.fill("Réf. EX-500");
  const oneLine = (await note.boundingBox())?.height ?? 0;
  expect(oneLine).toBe(28);

  await note.press("Enter");
  await page.keyboard.type(
    ", à commander le lundi pour une livraison le jeudi suivant, sans faute",
  );
  await expect(note).toHaveValue(
    "Réf. EX-500, à commander le lundi pour une livraison le jeudi suivant, sans faute",
  );
  expect((await note.boundingBox())?.height ?? 0).toBeGreaterThan(oneLine);

  await note.fill("Réf. EX-500");
  expect((await note.boundingBox())?.height ?? 0).toBe(oneLine);
});
