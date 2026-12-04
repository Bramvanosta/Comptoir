import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

test("CPT-25.4 AC4: a grid of icons searched shows what its search answers to what is typed, and Return chooses the icon highlighted", async ({
  page,
}) => {
  const shown = await openView(page, { component: "icon-grid", state: "chosen" });
  const field = shown.getByRole("combobox", { name: "Chercher une icône" });
  const grid = shown.getByRole("listbox", { name: "Icônes" });
  const options = grid.getByRole("option");
  const chosen = shown.getByRole("status");

  await expect(options).toHaveCount(8);

  await field.focus();
  await page.keyboard.type("tarte");
  // What the search of the gallery answers to "tarte": the icons a word of whose name starts with it.
  await expect(options).toHaveText([
    /^Tartelette/u,
    /^Tartetarte$/u,
    /^Tarte saléepizza$/u,
    /^Cercle à tartecercle$/u,
  ]);
  await expect(options.first()).toHaveAttribute("aria-selected", "true");
  await expect(field).toHaveAttribute(
    "aria-activedescendant",
    (await options.first().getAttribute("id")) ?? "",
  );

  await page.keyboard.press("ArrowRight");
  await expect(options.nth(1)).toHaveAttribute("aria-selected", "true");
  await expect(field).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(chosen).toHaveText("tarte");
});

test("CPT-25.24: the icon its object has is drawn as selected and highlighted first, and a search that answers no icon says so in the grid's place", async ({
  page,
}) => {
  const shown = await openView(page, { component: "icon-grid", state: "searched" });
  const grid = shown.getByRole("listbox", { name: "Icônes" });
  const options = grid.getByRole("option");

  await expect(options.nth(1)).toHaveAttribute("aria-current", "true");
  await expect(options.nth(1)).toHaveAttribute("aria-selected", "true");
  await expect(options.first()).toHaveAttribute("aria-selected", "false");

  await shown.getByRole("combobox", { name: "Chercher une icône" }).fill("exemple introuvable");
  await expect(shown.getByText("Aucune icône ne correspond.")).toBeVisible();
  await expect(grid).toBeHidden();
});
