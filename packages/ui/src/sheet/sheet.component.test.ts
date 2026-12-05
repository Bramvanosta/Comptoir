import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

test("CPT-25.5 AC2: an open sheet keeps the focus past its last control, and Escape closes it and gives the focus back to what opened it", async ({
  page,
}) => {
  const shown = await openView(page, { component: "sheet", state: "created" });
  const trigger = shown.getByRole("button", { name: "Nouveau fournisseur" });
  const sheet = page.getByRole("dialog", { name: "Nouveau fournisseur" });

  await trigger.focus();
  await page.keyboard.press("Enter");
  await expect(sheet).toBeVisible();
  await expect(sheet).toHaveAccessibleDescription(
    "Son nom, et ce qu'il faut savoir pour commander.",
  );
  const name = sheet.getByRole("textbox", { name: "Nom" });
  await expect(name).toBeFocused();

  // Tab goes round what it holds: its last control, then its first again; Shift Tab back.
  for (const control of [
    sheet.getByRole("textbox", { name: "Note" }),
    sheet.getByRole("button", { name: "Annuler" }),
    sheet.getByRole("button", { name: "Créer le fournisseur" }),
    name,
  ]) {
    await page.keyboard.press("Tab");
    await expect(control).toBeFocused();
  }
  await page.keyboard.press("Shift+Tab");
  await expect(sheet.getByRole("button", { name: "Créer le fournisseur" })).toBeFocused();

  // The page under it is hidden from assistive technology while it is open.
  await expect(page.getByRole("button", { name: "Nouveau fournisseur" })).toHaveCount(0);

  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(shown.locator("output")).toHaveText("");
});

test("CPT-25.16: the list of a select in a sheet opens inside the sheet, and a press on an option chooses it, the sheet open", async ({
  page,
}) => {
  const shown = await openView(page, { component: "sheet", state: "with-a-select" });
  await shown.getByRole("button", { name: "Nouvelle recette" }).click();
  const sheet = page.getByRole("dialog", { name: "Nouvelle recette" });
  const select = sheet.getByRole("combobox", { name: "Type d'article" });

  await select.click();
  await expect(sheet.getByRole("listbox")).toBeVisible();
  await sheet.getByRole("option", { name: "Emballages" }).click();

  await expect(select).toHaveText("Emballages");
  await expect(sheet.getByRole("listbox")).toHaveCount(0);
  await expect(sheet).toBeVisible();
});

test("CPT-25.23: an entry of a menu after its separator, and a sheet it opens with no trigger of its own, which gives the focus back to the menu's button", async ({
  page,
}) => {
  const shown = await openView(page, { component: "sheet", state: "from-a-menu" });
  const button = shown.getByRole("button", { name: "Nouvelle recette" });
  const sheet = page.getByRole("dialog", { name: "Nouvelle recette" });

  await button.click();
  await expect(page.getByRole("menuitem")).toHaveText(["Recette vide⌘N", "Depuis une photo…⇧⌘N"]);
  await expect(page.getByRole("menu").getByRole("separator")).toHaveCount(1);
  await page.getByRole("menuitem", { name: "Recette vide" }).click();

  await expect(sheet).toBeVisible();
  await expect(sheet.getByRole("textbox", { name: "Nom" })).toBeFocused();
  await expect(page.getByRole("button", { name: "Nouvelle recette" })).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
  await expect(button).toBeFocused();
});
