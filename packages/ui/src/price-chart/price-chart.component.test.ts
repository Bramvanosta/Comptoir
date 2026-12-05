import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

// The compact chart of a price history Bram validated at the acceptance of 0.1.0-rc.5 (entry 32),
// on the fictional butter of the gallery.

test("Recette rc.5, entry 32: only the current price, the lowest and the highest carry an amount, the other changes a small point, and the axis marks the days given", async ({
  page,
}) => {
  const shown = await openView(page, { component: "price-chart", state: "tooltip" });
  const drawing = shown.getByRole("img", { name: "Prix du beurre doux depuis février" });

  await expect(drawing.locator(".ui-price-chart-current")).toHaveText("9,20 €");
  await expect(drawing.locator(".ui-price-chart-extreme")).toHaveText(["max 9,40 €", "min 8,60 €"]);
  // A point at each change, none for the price carried in at the start.
  await expect(drawing.locator(".ui-price-chart-point")).toHaveCount(5);
  await expect(drawing.locator(".ui-price-chart-day")).toHaveText(["avr. 2026", "juil.", "oct."]);
});

test("Recette rc.5, entry 32: the current price that is the highest says so after its amount", async ({
  page,
}) => {
  const shown = await openView(page, { component: "price-chart", state: "steps" });
  const drawing = shown.getByRole("img");

  await expect(drawing.locator(".ui-price-chart-current")).toHaveText("8,90 € max");
  await expect(drawing.locator(".ui-price-chart-extreme")).toHaveText(["min 8,20 €"]);
});

test("Recette rc.5, entry 32: a point under the pointer shows a tooltip with its day, its value and what a click does, and a click opens its price", async ({
  page,
}) => {
  const shown = await openView(page, { component: "price-chart", state: "tooltip" });
  const tip = shown.locator(".ui-price-chart-tip");

  await shown.getByRole("button", { name: "8,60 € le 21 avr. 2026" }).hover();
  await expect(tip).toHaveText("21 avr. 2026, 8,60 € / kgCliquer pour corriger");
  await expect(shown.locator(".ui-price-chart-guide")).toHaveCount(1);

  await shown.getByRole("button", { name: "8,60 € le 21 avr. 2026" }).click();
  await expect(page.getByRole("dialog", { name: "Prix du 21 avr. 2026" })).toBeVisible();

  // Closed with a key, the focus back on the point, the pointer away: the tooltip says it again.
  await page.mouse.move(0, 0);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(tip).toBeVisible();
});
