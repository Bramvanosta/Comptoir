import type { Locator, Page } from "@playwright/test";
import { expect } from "./harness/testing/focus-ring.ts";
import { checkView, openView, test } from "./harness/testing/gallery.ts";

const MODAL_NEAR_THE_EDGE = { component: "layer", state: "modal" } as const;

type Box = {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
};

/** Lets two frames go by: a focus given back late (focus-trap waits one) has then been given. */
async function afterTwoFrames(page: Page): Promise<void> {
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      }),
  );
}

async function boxOf(element: Locator): Promise<Box> {
  const box = await element.boundingBox();
  if (box === null) {
    throw new Error("The element is not drawn.");
  }
  return box;
}

/** The popup lies above its trigger, its right edge on the trigger's, and inside the window. */
async function expectAboveItsTrigger(page: Page, popup: Locator, trigger: Locator): Promise<void> {
  await expect
    .poll(
      async () => {
        const placed = await boxOf(popup);
        const opener = await boxOf(trigger);
        const window = page.viewportSize();
        return (
          placed.y + placed.height <= opener.y &&
          Math.abs(placed.x + placed.width - (opener.x + opener.width)) < 1 &&
          placed.y >= 0 &&
          window !== null &&
          placed.x + placed.width <= window.width
        );
      },
      { message: "the popup is above its trigger, inside the window" },
    )
    .toBe(true);
}

/**
 * The value of `aria-hidden` on each sibling of the popup and of each of its ancestors, the
 * popup open or not: it opens in the overlay layer of the fixture.
 */
async function hiddenAround(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const said: string[] = [];
    const lineage: Element[] = [];
    for (
      let node = document.querySelector(".at-the-bottom-end .ui-overlay-layer");
      node !== null;
      node = node.parentElement
    ) {
      lineage.push(node);
    }
    for (const node of lineage) {
      for (const child of node.children) {
        if (!lineage.includes(child) && child.getAttribute("role") !== "dialog") {
          // What the owner was told changes as the test goes: the output is named by its tag alone.
          const text = child.tagName === "OUTPUT" ? "" : (child.textContent?.slice(0, 20) ?? "");
          said.push(`${child.tagName} ${text}: ${child.getAttribute("aria-hidden") ?? "-"}`);
        }
      }
    }
    return said;
  });
}

test("CPT-23.11 AC4: a modal popup of the layer opened near the edge of the window is placed on the side with room, holds the focus, hides the page and gives both back", async ({
  page,
}) => {
  const shown = await openView(page, MODAL_NEAR_THE_EDGE);
  // Not by its role: hidden from assistive technology while the popup is open.
  const trigger = shown.locator("button", { hasText: "Ouvrir" });
  const popup = page.getByRole("dialog", { name: "Exemple" });
  const first = popup.getByRole("button", { name: "Premier" });
  const close = popup.getByRole("button", { name: "Fermer" });
  const before = await hiddenAround(page);
  expect(before).toContain("P Note déjà cachée: true");

  await trigger.focus();
  await page.keyboard.press("Enter");
  await expect(popup).toBeVisible();
  // Asked under its trigger, which has no room under it: above it, on the side with room.
  await expectAboveItsTrigger(page, popup, trigger);
  await expect(popup).toHaveAttribute("data-side", "top");

  // The focus goes in, and Tab and Shift Tab go round what the popup holds.
  await expect(first).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(close).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(first).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(close).toBeFocused();

  // Every sibling of the popup and of its ancestors is hidden from assistive technology, and the
  // page, open, passes the checks.
  await expect
    .poll(() => hiddenAround(page))
    .toEqual(before.map((line) => line.replace(/: (?:-|true)$/u, ": true")));
  await expect(shown.getByRole("button", { name: "Avant" })).toHaveCount(0);
  await checkView(page, MODAL_NEAR_THE_EDGE);

  // The window resized, the trigger moves with it and the popup follows.
  const placedBefore = await boxOf(popup);
  await page.setViewportSize({ width: 900, height: 600 });
  await expect.poll(async () => (await boxOf(popup)).x).not.toBe(placedBefore.x);
  await expectAboveItsTrigger(page, popup, trigger);

  // Escape is reported; its owner closes the popup, the focus is back on the trigger and the
  // page as it was, the note hidden before still hidden.
  await page.keyboard.press("Escape");
  await expect(popup).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect.poll(() => hiddenAround(page)).toEqual(before);
  await expect(shown.locator("output")).toHaveText("escape");

  // Closed from inside, the same.
  await page.keyboard.press("Enter");
  await expect(first).toBeFocused();
  await close.click();
  await expect(popup).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect.poll(() => hiddenAround(page)).toEqual(before);
  await expect(shown.locator("output")).toHaveText("escape closed");
});

test("CPT-23.11 AC4: a press outside a modal popup of the layer is reported to its owner, the focus left where the press put it, and a press on its trigger is not reported", async ({
  page,
}) => {
  const shown = await openView(page, MODAL_NEAR_THE_EDGE);
  const trigger = shown.locator("button", { hasText: "Ouvrir" });
  const popup = page.getByRole("dialog", { name: "Exemple" });
  const told = shown.locator("output");
  const note = shown.locator("input");

  // On nothing that takes the focus: it goes back to the trigger.
  await trigger.click();
  await expect(popup).toBeVisible();
  await page.mouse.click(5, 5);
  await expect(popup).toBeHidden();
  await expect(told).toHaveText("outside");
  await expect(trigger).toBeFocused();

  // On a field: the field keeps the focus.
  await trigger.click();
  await expect(popup.getByRole("button", { name: "Premier" })).toBeFocused();
  await note.click();
  await expect(popup).toBeHidden();
  await expect(told).toHaveText("outside outside");
  await afterTwoFrames(page);
  await expect(note).toBeFocused();

  // On the trigger, which opens and closes the popup itself: not reported.
  await trigger.click();
  await expect(popup).toBeVisible();
  await trigger.click();
  await expect(popup).toBeHidden();
  await expect(told).toHaveText("outside outside");
  await expect(trigger).toBeFocused();
});

test("CPT-23.11 AC4: a popup that is not modal gives the focus back to its trigger only from inside itself, never from where a press put it", async ({
  page,
}) => {
  const shown = await openView(page, { component: "layer", state: "not-modal" });
  const trigger = shown.getByRole("button", { name: "Catégorie" });
  const popup = page.getByRole("dialog", { name: "Catégorie de la recette" });
  const inside = popup.getByRole("button", { name: "Tartes" });
  const note = shown.getByRole("textbox", { name: "Note" });
  const told = shown.locator("output");

  // Nothing else is hidden: the popup is not modal.
  await trigger.click();
  await expect(popup).toBeVisible();
  await expect(note).toBeVisible();
  await expect(popup).toHaveAttribute("data-side", "bottom");
  await inside.focus();
  // Escape while a text is composed is the text's, and so is the one WebKit sends just after the
  // end of the composition, in the same task.
  await inside.evaluate((element) => {
    const pressEscape = (): boolean =>
      element.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    element.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
    pressEscape();
    element.dispatchEvent(new CompositionEvent("compositionend", { bubbles: true }));
    pressEscape();
  });
  await expect(popup).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(popup).toBeHidden();
  await expect(trigger).toBeFocused();

  // Closed by a press on a field: the field keeps the focus.
  await trigger.click();
  await inside.focus();
  await note.click();
  await expect(popup).toBeHidden();
  await afterTwoFrames(page);
  await expect(note).toBeFocused();

  // Closed by Escape while the focus is on the field: the field keeps it.
  await trigger.click();
  await note.focus();
  await page.keyboard.press("Escape");
  await expect(popup).toBeHidden();
  await afterTwoFrames(page);
  await expect(note).toBeFocused();
  await expect(told).toHaveText("escape outside escape");
});

test("CPT-23.11 AC4: layers opened one from another take Escape from the innermost alone, after what has the focus inside, and a press in the upper one is inside the lower", async ({
  page,
}) => {
  const shown = await openView(page, { component: "layer", state: "nested" });
  const trigger = shown.getByRole("button", { name: "Catégorie" });
  const popover = page.getByRole("dialog", { name: "Catégorie de la recette" });
  const name = popover.getByRole("textbox", { name: "Nom de la catégorie" });
  // Not by its role: hidden from assistive technology while the dialog is open.
  const deletion = popover.locator("button", { hasText: "Supprimer la catégorie" });
  const dialog = page.getByRole("dialog", { name: "Supprimer la catégorie" });
  const told = shown.locator("output");

  await trigger.click();
  await expect(popover).toBeVisible();

  // Escape in the inline field puts the name back, and the popover stays open.
  await name.click();
  await name.fill("Tartes et flans");
  await page.keyboard.press("Escape");
  await expect(name).toHaveValue("Tartes");
  await expect(popover).toBeVisible();
  await expect(told).toHaveText("");

  // The dialog opened from the popover takes Escape alone and gives the focus back to its
  // trigger, inside the popover, which stays open.
  await deletion.focus();
  await page.keyboard.press("Enter");
  await expect(dialog.getByRole("button", { name: "Annuler" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(popover).toBeVisible();
  await expect(deletion).toBeFocused();
  await expect(told).toHaveText("dialog:escape");

  // A press in the dialog is a press inside the popover too.
  await page.keyboard.press("Enter");
  await dialog.getByRole("button", { name: "Annuler" }).click();
  await expect(dialog).toBeHidden();
  await expect(popover).toBeVisible();
  await expect(deletion).toBeFocused();
  await expect(told).toHaveText("dialog:escape dialog:cancel");

  // Then Escape is the popover's, and the focus goes back to its trigger.
  await page.keyboard.press("Escape");
  await expect(popover).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(told).toHaveText("dialog:escape dialog:cancel popover:escape");
});

test("CPT-23.11 AC4: a popup whose trigger leaves the page is told, and the focus goes where its owner says; one whose owner takes no Escape leaves it to the page", async ({
  page,
}) => {
  const shown = await openView(page, { component: "layer", state: "trigger-gone" });
  const popup = page.getByRole("dialog", { name: "Ligne" });

  await shown.getByRole("button", { name: "Farine de blé" }).click();
  await expect(popup.getByRole("button", { name: "Retirer la ligne" })).toBeFocused();

  // Its owner takes no Escape: the layer leaves it to the page, and the popup stays open.
  await page.evaluate(() => {
    window.addEventListener("keydown", (event) => {
      document.body.dataset["escapeTaken"] = String(event.defaultPrevented);
    });
  });
  await page.keyboard.press("Escape");
  await expect(page.locator("body")).toHaveAttribute("data-escape-taken", "false");
  await expect(popup).toBeVisible();

  await page.keyboard.press("Enter");

  await expect(popup).toBeHidden();
  await expect(shown.locator("output")).toHaveText("trigger-gone");
  await expect(shown.getByRole("button", { name: "Ajouter une ligne" })).toBeFocused();
});
