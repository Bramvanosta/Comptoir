import type { Locator, Page } from "@playwright/test";
import { expect, reachWithTab } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

// The palette "Aller à" on its gallery view: an example screen whose button opens it on the text
// "tar", its results grouped as Prune A draws them.
const OPEN = { component: "command-palette", state: "open" } as const;

const paletteOf = (page: Page) => page.getByRole("dialog", { name: "Aller à" });
const fieldOf = (page: Page) =>
  paletteOf(page).getByRole("combobox", {
    name: "Chercher une recette, un article ou une commande",
  });
const resultsOf = (page: Page) => paletteOf(page).getByRole("option");

/** Opens the view and the palette from its button with the keyboard, and gives the button. */
async function opened(page: Page): Promise<Locator> {
  const shown = await openView(page, OPEN);
  const button = shown.getByRole("button", { name: "Aller à…" });
  await reachWithTab(page, button);
  await page.keyboard.press("Enter");
  await expect(paletteOf(page)).toBeVisible();
  await expect(fieldOf(page)).toBeFocused();
  return button;
}

test("CPT-25.25 AC1: the palette opens with its field focused, its results grouped under their titles, the first highlighted with what Return does, and the keys at its foot", async ({
  page,
}) => {
  await opened(page);

  await expect(fieldOf(page)).toBeFocused();
  await expect(fieldOf(page)).toHaveValue("tar");
  await expect(paletteOf(page).getByRole("group")).toHaveText([
    /^Recettes/u,
    /^Articles/u,
    /^Commandes/u,
  ]);
  await expect(
    paletteOf(page).getByRole("group", { name: "Recettes" }).getByRole("option"),
  ).toHaveText(["Tartelette citron meringuée Ouvrir⏎", "Tartes et flans catégorie, 4 recettes"]);
  await expect(resultsOf(page).first()).toHaveAttribute("data-highlighted");
  await expect(resultsOf(page).first()).toHaveAttribute("aria-selected", "true");
  await expect(resultsOf(page).last()).toHaveText("Nouvelle recette⌘N");
  await expect(paletteOf(page).getByText("Échap")).toBeVisible();
  await expect(paletteOf(page).getByText("↑ ↓ pour choisir")).toBeVisible();
  await expect(paletteOf(page).getByText("⏎ pour ouvrir")).toBeVisible();
  await expect(paletteOf(page)).not.toContainText("nouvelle fenêtre");
  await expect(paletteOf(page).getByRole("status")).toHaveText("4 résultats");
});

test("CPT-25.25 AC2: the arrows move the highlight round the results while the focus stays in the field, the pointer moves it too, and a text typed shows what the owner finds", async ({
  page,
}) => {
  await opened(page);

  await page.keyboard.press("ArrowDown");
  await expect(resultsOf(page).nth(1)).toHaveAttribute("data-highlighted");
  // Highlighted, a result with nothing said for Return keeps its detail.
  await expect(resultsOf(page).first()).toHaveText("Tartelette citron meringuée 3,74 € / pièce");
  await expect(fieldOf(page)).toHaveAttribute(
    "aria-activedescendant",
    (await resultsOf(page).nth(1).getAttribute("id")) ?? "",
  );
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  await expect(resultsOf(page).last()).toHaveAttribute("data-highlighted");
  await expect(fieldOf(page)).toBeFocused();

  await resultsOf(page).nth(2).hover();
  await expect(resultsOf(page).nth(2)).toHaveAttribute("data-highlighted");

  await fieldOf(page).fill("boî");
  await expect(resultsOf(page)).toHaveText(["Boîte à tartelette Ouvrir⏎"]);
  await fieldOf(page).fill("zzz");
  await expect(resultsOf(page)).toHaveCount(0);
  await expect(paletteOf(page).getByText("Aucun résultat")).toBeVisible();
  await expect(fieldOf(page)).toHaveAttribute("aria-expanded", "false");
});

test("CPT-25.25 AC3: Return chooses the result highlighted, and Escape or a press beside the palette closes it, the focus back on what opened it", async ({
  page,
}) => {
  const button = await opened(page);

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(resultsOf(page).nth(2)).toHaveAttribute("data-highlighted");
  await page.keyboard.press("Enter");
  await expect(paletteOf(page)).toHaveCount(0);
  await expect(page.locator("output")).toHaveText("boite");
  await expect(button).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(fieldOf(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(paletteOf(page)).toHaveCount(0);
  await expect(button).toBeFocused();

  await page.keyboard.press("Enter");
  await resultsOf(page).last().click();
  await expect(page.locator("output")).toHaveText("nouvelle-recette");
  await expect(button).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(paletteOf(page)).toBeVisible();
  await page.mouse.click(5, 600);
  await expect(paletteOf(page)).toHaveCount(0);
});
