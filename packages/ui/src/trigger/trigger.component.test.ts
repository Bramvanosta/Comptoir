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

test("CPT-11.7: a pop-up that opens a popover shows its icon before the entry chosen, its border in the warning when the choice misses something, and opens what changes it, the focus in it", async ({
  page,
}) => {
  const shown = await openView(page, { component: "popover", state: "pop-up" });
  const oven = shown.getByRole("button", { name: "Appareil de l'étape 2 : Four ventilé" });
  const unknown = shown.getByRole("button", { name: "Appareil de l'étape 3 : Four à sole" });
  const popover = page.getByRole("dialog", { name: "Appareil de l'étape 3" });

  await expect(oven).toHaveText("Four ventilé");
  await expect(oven.locator(".ui-select-value svg")).toHaveCount(1);
  await expect(oven).not.toHaveAttribute("data-warned");
  await expect(unknown).toHaveAttribute("data-warned", "");
  const border = await unknown.evaluate((element) => getComputedStyle(element).borderTopColor);
  const warn = await unknown.evaluate((element) => {
    const probe = document.createElement("span");
    probe.style.color = "var(--warn)";
    element.append(probe);
    const colour = getComputedStyle(probe).color;
    probe.remove();
    return colour;
  });
  expect(border).toBe(warn);
  await unknown.click();
  await expect(popover).toBeVisible();
  await expect(
    popover.getByRole("textbox", { name: "Chercher ou créer un appareil" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(popover).toBeHidden();
  await expect(unknown).toBeFocused();
});
