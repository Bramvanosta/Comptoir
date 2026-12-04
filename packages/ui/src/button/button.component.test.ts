import type { Locator } from "@playwright/test";
import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

/** What a button is painted with: its background, its border and its text. */
function coloursOf(button: Locator): Promise<string> {
  return button.evaluate((element) => {
    const { backgroundColor, borderColor, color } = getComputedStyle(element);
    return `background ${backgroundColor}, border ${borderColor}, text ${color}`;
  });
}

test("CPT-05.3: a disabled button of each variant looks the same at rest, under the pointer and pressed", async ({
  page,
}) => {
  const shown = await openView(page, { component: "button", state: "disabled" });

  for (const button of await shown.getByRole("button").all()) {
    const atRest = await coloursOf(button);
    await button.hover();
    await expect.poll(() => button.evaluate((element) => element.matches(":hover"))).toBe(true);
    expect(await coloursOf(button), "under the pointer").toBe(atRest);
    await page.mouse.down();
    await expect.poll(() => button.evaluate((element) => element.matches(":active"))).toBe(true);
    expect(await coloursOf(button), "pressed").toBe(atRest);
    await page.mouse.up();
  }
});

test("Q-906: a button as wide as its form has its content in the middle, an icon with its text", async ({
  page,
}) => {
  const shown = await openView(page, { component: "button", state: "wide" });

  for (const button of await shown.getByRole("button").all()) {
    // From the middle of the button to the middle of what it holds, in pixels.
    const offset = await button.evaluate((element) => {
      const held = document.createRange();
      held.selectNodeContents(element);
      const content = held.getBoundingClientRect();
      const box = element.getBoundingClientRect();
      return Math.abs(content.left + content.right - (box.left + box.right)) / 2;
    });
    expect(offset, (await button.textContent()) ?? "").toBeLessThanOrEqual(1);
  }
});

/** From the middle of the button to the middle of its spinner, in pixels. */
async function offsetOfSpinner(button: Locator): Promise<number> {
  const spinner = await button.locator("svg").boundingBox();
  const box = await button.boundingBox();
  if (spinner === null || box === null) {
    return Number.POSITIVE_INFINITY;
  }
  const middle = (one: number, size: number) => one + size / 2;
  return Math.max(
    Math.abs(middle(spinner.x, spinner.width) - middle(box.x, box.width)),
    Math.abs(middle(spinner.y, spinner.height) - middle(box.y, box.height)),
  );
}

test("Q-909: a busy button shows a spinner in its middle at the width it had, says what is under way, keeps the focus and is not pressed again", async ({
  page,
}) => {
  const shown = await openView(page, { component: "busy", state: "once-pressed" });
  const button = shown.getByRole("button", { name: "Enregistrer" });
  const width = (await button.boundingBox())?.width;

  await button.click();

  const busy = shown.getByRole("button", { name: "Enregistrement en cours…", exact: true });
  await expect(busy).toHaveAttribute("aria-busy", "true");
  await expect(busy).toHaveAttribute("aria-disabled", "true");
  await expect(busy).toBeFocused();
  await expect(shown.getByText("Enregistrer", { exact: true })).toBeHidden();
  expect((await busy.boundingBox())?.width).toBe(width);
  expect(await offsetOfSpinner(busy)).toBeLessThanOrEqual(1);
  // Playwright waits for a button that says it is disabled: a person presses it all the same.
  await busy.click({ force: true });
  await page.keyboard.press("Enter");
  await page.keyboard.press("Space");
  await expect(shown.getByRole("status")).toHaveText("1");
});

test("Q-909: the spinner of a busy button turns slowly for a person who asks for less motion", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const shown = await openView(page, { component: "button", state: "busy" });

  const turns = await shown
    .getByRole("button", { name: "Enregistrement en cours…" })
    .locator("svg")
    .evaluate((spinner) =>
      spinner.getAnimations().map((turn) => Number(turn.effect?.getComputedTiming().duration)),
    );

  // One turn in two seconds at the most: a sign that something is under way, never a whirl.
  expect(turns.length).toBeGreaterThan(0);
  for (const milliseconds of turns) {
    expect(milliseconds).toBeGreaterThanOrEqual(2000);
  }
});

test("CPT-25.3 AC4: an icon button is named by its label, which is its tooltip too, and axe finds no violation", async ({
  page,
}) => {
  // openView fails the test on any violation axe finds in the view.
  const shown = await openView(page, { component: "button", state: "icon-button" });

  for (const label of ["Retirer Beurre doux de la recette", "Autres actions"]) {
    const buttons = shown.getByRole("button", { name: label, exact: true });
    await expect(buttons.first()).toBeVisible();
    for (const button of await buttons.all()) {
      await expect(button).toHaveAttribute("title", label);
    }
  }
  await expect(shown.getByRole("button")).toHaveCount(3);
});
