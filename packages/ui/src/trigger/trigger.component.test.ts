import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

test("CPT-25.17: a text of a subtitle that opens a popover is named by its owner, as high as a target a pointer finds, and opens what it changes, the focus in it", async ({
  page,
}) => {
  const shown = await openView(page, { component: "popover", state: "text" });
  const trigger = shown.getByRole("button", { name: "Rendement : 12 pièces par fournée" });
  const popover = page.getByRole("dialog", { name: "Rendement" });

  await expect(trigger).toHaveText("12 pièces par fournée");
  expect((await trigger.boundingBox())?.height).toBeGreaterThanOrEqual(24);
  await trigger.click();
  await expect(popover).toBeVisible();
  await expect(popover.getByRole("textbox", { name: "Rendement" })).toBeFocused();
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
});

test("CPT-25.24: the badge of an object that opens a popover is named by its owner and opens what it changes, the focus in it", async ({
  page,
}) => {
  const shown = await openView(page, { component: "popover", state: "badge" });
  const trigger = shown.getByRole("button", { name: "Icône : Tartelette" });
  const popover = page.getByRole("dialog", { name: "Icône de la recette" });

  await expect(trigger).toHaveAttribute("data-colour", "gold");
  await trigger.click();
  await expect(popover).toBeVisible();
  await expect(popover.getByRole("textbox", { name: "Chercher une icône" })).toBeFocused();
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press("Escape");
  await expect(popover).toBeHidden();
  await expect(trigger).toBeFocused();
});
