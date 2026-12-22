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
  await expect(rows.nth(1)).toShowARingInsideTheRow();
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

test("CPT-15.12 AC1: the rows of a table that open their page open on a click and on Enter, and the arrows only move the focus", async ({
  page,
}) => {
  const shown = await openView(page, { component: "table", state: "opened" });
  const table = shown.getByRole("table", { name: "Offres" });
  const rows = table.locator("tbody tr");
  const opened = shown.getByRole("status");

  await page.keyboard.press("Tab");
  await expect(rows.nth(1)).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(rows.nth(2)).toBeFocused();
  // Moving opens nothing, and the row opened last stays selected.
  await expect(opened).toHaveText("");
  await expect(rows.nth(1)).toHaveAttribute("aria-current", "true");

  await page.keyboard.press("Enter");
  await expect(opened).toHaveText("eggs");
  await expect(rows.nth(2)).toHaveAttribute("aria-current", "true");

  await rows.first().click();
  await expect(opened).toHaveText("eggs butter");
});

/** The lines a text takes, as the browser lays it out. */
const linesOf = (element: HTMLElement): number => {
  const range = document.createRange();
  range.selectNodeContents(element);
  return new Set([...range.getClientRects()].map((rect) => Math.round(rect.top))).size;
};

test("CPT-29.6: Enter and the arrows pressed on a button inside a row are the button's: they neither open the row nor move the focus", async ({
  page,
}) => {
  const shown = await openView(page, { component: "table", state: "with-a-control" });
  const table = shown.getByRole("table", { name: "Offres" });
  const button = table.getByRole("button", { name: "Réessayer" });
  const said = shown.getByRole("status");

  await button.focus();
  await page.keyboard.press("ArrowDown");
  await expect(button).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(button).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(said).toHaveText("pressed");
  await expect(button).toBeFocused();

  // The row itself still opens on Enter.
  await table.locator("tbody tr").first().focus();
  await page.keyboard.press("Enter");
  await expect(said).toHaveText("pressed butter");
});

test("CPT-15.15: in a table narrower than what it holds, the day under a price stays on one line, as Prune A's `pa-num` keeps it, and the name gives up its width, its subtitle cut with an ellipsis, so that no cell overflows the table", async ({
  page,
}) => {
  const shown = await openView(page, { component: "table", state: "prices" });
  const frame = shown.locator(".ui-table");
  // As narrow as the column of a screen whose other cells take its width, the comparison of the
  // offers of an article on the fonts of macOS (G-15.1-1).
  await frame.evaluate((element) => {
    element.style.width = "300px";
  });

  for (const day of await frame.locator(".ui-cell-price > small").all()) {
    expect(await day.evaluate(linesOf), (await day.textContent()) ?? "").toBe(1);
  }
  const widths = await frame.evaluate((element) => ({
    frame: element.getBoundingClientRect().width,
    table: element.querySelector("table")?.getBoundingClientRect().width,
    cells: [...element.querySelectorAll("td")].map((cell) => cell.getBoundingClientRect().right),
    right: element.getBoundingClientRect().right,
  }));
  expect(widths.table).toBeLessThanOrEqual(widths.frame);
  for (const right of widths.cells) {
    expect(right).toBeLessThanOrEqual(widths.right);
  }
  const subtitle = frame.locator(".ui-cell-name .ui-row-text > small").last();
  expect(
    await subtitle.evaluate((element) => element.scrollWidth > element.clientWidth),
    "the name's subtitle is cut",
  ).toBe(true);
});

test("Recette 0.3.0-rc.3, CPT-47: the focus ring of a row is drawn inside its cells, whole within the table that clips its sides, and none without the keyboard", async ({
  page,
}) => {
  const shown = await openView(page, { component: "table", state: "answered" });
  const rows = shown.getByRole("table", { name: "Offres" }).locator("tbody tr");

  await page.keyboard.press("Tab");
  await expect(rows.nth(1)).toBeFocused();
  await expect(rows.nth(1)).toShowARingInsideTheRow();
  // No outline is drawn out of the row, where the table would cut it.
  await expect(rows.nth(1)).toHaveCSS("outline-style", "none");
  await expect(rows.nth(2)).not.toShowARingInsideTheRow();

  // A press shows no ring, as on every control.
  await rows.nth(2).click();
  await expect(rows.nth(2)).toBeFocused();
  await expect(rows.nth(2)).not.toShowARingInsideTheRow();
});
