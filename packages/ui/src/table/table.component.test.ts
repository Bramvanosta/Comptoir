import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

test("CPT-25.4 AC2: the arrows move the selection of a table from row to row and call the action of each row reached", async ({
  page,
}) => {
  const shown = await openView(page, { component: "table", state: "answered" });
  const table = shown.getByRole("table", { name: "Offres" });
  const rows = table.locator("tbody tr");
  const asked = shown.getByRole("status");

  // The selected row is the stop of the keyboard.
  await page.keyboard.press("Tab");
  await expect(rows.nth(1)).toBeFocused();
  await expect(rows.nth(1)).toShowAFocusRing();
  await expect(rows.nth(1)).toHaveAttribute("aria-current", "true");

  await page.keyboard.press("ArrowDown");
  await expect(rows.nth(2)).toBeFocused();
  await expect(rows.nth(2)).toHaveAttribute("aria-current", "true");
  await expect(rows.nth(1)).not.toHaveAttribute("aria-current");
  await expect(asked).toHaveText("eggs");

  // The last row stays where it is: nothing is asked again.
  await page.keyboard.press("ArrowDown");
  await expect(rows.nth(2)).toBeFocused();
  await expect(asked).toHaveText("eggs");

  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  await expect(rows.first()).toBeFocused();
  await expect(asked).toHaveText("eggs flour butter");

  await rows.nth(2).click();
  await expect(asked).toHaveText("eggs flour butter eggs");
});
