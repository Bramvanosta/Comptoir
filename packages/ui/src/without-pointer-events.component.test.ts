import { expect, reachWithTab } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";
import { listOf } from "./harness/testing/select.ts";
import { withoutPointerEvents } from "./harness/testing/without-pointer-events.ts";

// The WebKit of High Sierra, Safari 11.1, sends no pointer events: what the pointer does there
// reaches the components by the events of the mouse alone.
test.beforeEach(async ({ page }) => {
  await withoutPointerEvents(page);
});

test("High Sierra: the entry of a menu the pointer moves over is highlighted and takes the focus", async ({
  page,
}) => {
  const shown = await openView(page, { component: "overlays", state: "menu" });
  expect(await page.evaluate(() => "PointerEvent" in window)).toBe(false);
  await shown.getByRole("button", { name: "Autres actions" }).click();
  const entry = page.getByRole("menu").getByRole("menuitem", { name: "Supprimer la recette" });

  await entry.hover();

  await expect(entry).toBeFocused();
  await expect(entry).toHaveAttribute("data-highlighted");
});

test("High Sierra: the option of a select the pointer moves over is the active one", async ({
  page,
}) => {
  const shown = await openView(page, { component: "keyboard", state: "select" });
  await shown.getByRole("combobox", { name: "Type d'article" }).click();
  const option = listOf(page).getByRole("option", { name: "Emballages" });

  await option.hover();

  await expect(option).toHaveAttribute("data-highlighted");
});

test("High Sierra: the result of the palette the pointer moves over is highlighted", async ({
  page,
}) => {
  const shown = await openView(page, { component: "command-palette", state: "open" });
  const button = shown.getByRole("button", { name: "Aller à" });
  await reachWithTab(page, button);
  await page.keyboard.press("Enter");
  const results = page.getByRole("dialog", { name: "Aller à" }).getByRole("option");
  await expect(results.first()).toBeVisible();

  await results.nth(2).hover();

  await expect(results.nth(2)).toHaveAttribute("data-highlighted");
});

test("High Sierra: the proposal the pointer moves over is highlighted", async ({ page }) => {
  const shown = await openView(page, { component: "proposal-field", state: "rest" });
  await reachWithTab(
    page,
    shown.getByRole("combobox", { name: "Ajouter un article ou une recette" }),
  );
  await page.keyboard.type("cit");
  const proposals = shown.getByRole("listbox", { name: "Propositions" }).getByRole("option");
  await expect(proposals).toHaveCount(3);

  await proposals.nth(2).hover();

  await expect(proposals.nth(2)).toHaveAttribute("data-highlighted");
});

test("High Sierra: a grip dragged with the mouse and let go asks to move the step where it was let go", async ({
  page,
}) => {
  const shown = await openView(page, { component: "step-row", state: "asked" });
  const grip = shown.getByRole("button", { name: "Déplacer l'étape 2" });
  const first = await shown.getByRole("button", { name: "Déplacer l'étape 1" }).boundingBox();

  await grip.hover();
  await page.mouse.down();
  await expect(grip).toHaveAttribute("data-dragged");
  await page.mouse.move((first?.x ?? 0) + 4, (first?.y ?? 0) + 4);
  await page.mouse.up();

  await expect(shown.getByRole("status")).toHaveText("2 dropped");
  await expect(grip).not.toHaveAttribute("data-dragged");
});
