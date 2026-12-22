import type { Locator, Page } from "@playwright/test";
import { KEYS_FOCUS_CLASS } from "./focus-ring/keys-focus.ts";
import { expect } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";

/** Waits until the focus is on an element inside the one given. */
async function expectFocusIn(element: Locator): Promise<void> {
  await expect
    .poll(() => element.evaluate((node) => node.contains(document.activeElement)), {
      message: "the focus is inside",
    })
    .toBe(true);
}

/** Closes what is open with Escape and sees it gone, the focus back on what opened it. */
async function closeWithEscape(page: Page, opened: Locator, trigger: Locator): Promise<void> {
  await page.keyboard.press("Escape");
  await expect(opened).toBeHidden();
  await expect(trigger).toBeFocused();
}

test("CPT-05.4 AC2: a menu opened takes the focus to its first entry, closes on Escape and gives the focus back to its trigger", async ({
  page,
}) => {
  const shown = await openView(page, { component: "overlays", state: "menu" });
  const trigger = shown.getByRole("button", { name: "Autres actions" });
  const menu = page.getByRole("menu");
  const told = shown.locator("output");

  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(menu).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: "Dupliquer" })).toBeFocused();
  await closeWithEscape(page, menu, trigger);

  // Opened with the pointer, it takes the focus too.
  await trigger.click();
  await expect(menu).toBeVisible();
  await expectFocusIn(menu);
  await closeWithEscape(page, menu, trigger);

  // An entry chosen with the keyboard is told to the owner, and the menu closes the same way.
  await page.keyboard.press("Enter");
  await expect(menu.getByRole("menuitem", { name: "Dupliquer" })).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(menu.getByRole("menuitem", { name: "Supprimer la recette" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(menu).toBeHidden();
  await expect(told).toHaveText("supprimer");
  await expect(trigger).toBeFocused();
});

test("CPT-05.4 AC2: a popover opened takes the focus to its first control, closes on Escape and gives the focus back to its trigger", async ({
  page,
}) => {
  const shown = await openView(page, { component: "overlays", state: "popover" });
  const trigger = shown.getByRole("button", { name: "Tartes et flans" });
  const popover = page.getByRole("dialog", { name: "Catégorie de la recette" });

  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(popover).toBeVisible();
  await expect(popover.getByRole("textbox", { name: "Nouvelle catégorie" })).toBeFocused();
  await closeWithEscape(page, popover, trigger);

  await trigger.click();
  await expect(popover).toBeVisible();
  await expect(popover.getByRole("textbox", { name: "Nouvelle catégorie" })).toBeFocused();
  await closeWithEscape(page, popover, trigger);
});

test("CPT-05.4 AC2: a destructive confirmation opened takes the focus to its cancel, keeps it, closes on Escape and gives it back to its trigger", async ({
  page,
}) => {
  const shown = await openView(page, { component: "overlays", state: "dialog" });
  const trigger = shown.getByRole("button", { name: "Supprimer la recette" });
  const dialog = page.getByRole("alertdialog", { name: "Supprimer la recette ?" });
  const cancel = dialog.getByRole("button", { name: "Garder la recette" });
  const confirm = dialog.getByRole("button", { name: "Supprimer", exact: true });
  const confirmed = shown.locator("output");

  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toBeVisible();
  await expect(dialog).toHaveAccessibleDescription(
    "La tarte au citron sera retirée de la carte et de la liste des recettes.",
  );
  await expect(cancel).toBeFocused();

  // The focus stays in the dialog: nothing behind it is reached.
  await page.keyboard.press("Tab");
  await expect(confirm).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(cancel).toBeFocused();

  await closeWithEscape(page, dialog, trigger);
  await expect(confirmed).toHaveText("0");

  // The cancel closes it the same way, confirming nothing.
  await page.keyboard.press("Enter");
  await expect(cancel).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(confirmed).toHaveText("0");

  // Opened with the pointer, it takes the focus to its cancel too; confirming tells the owner.
  await trigger.click();
  await expect(cancel).toBeFocused();
  await confirm.click();
  await expect(dialog).toBeHidden();
  await expect(confirmed).toHaveText("1");
  await expect(trigger).toBeFocused();
});

test("CPT-05.4 AC2: a dialog opened is drawn over what the page stacks with a z-index", async ({
  page,
}) => {
  const shown = await openView(page, { component: "dialog", state: "stacked" });
  const band = shown.getByText("Un bandeau que la page pose au-dessus de son contenu.");

  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("alertdialog", { name: "Supprimer la recette ?" })).toBeVisible();
  const isBandOnTop = await band.evaluate((element) => {
    const box = element.getBoundingClientRect();
    const onTop = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    return element.contains(onTop);
  });
  expect(isBandOnTop).toBe(false);
});

test("CPT-05.4 AC2: a confirmation that removes nothing opened takes the focus to its confirming action", async ({
  page,
}) => {
  const shown = await openView(page, { component: "dialog", state: "confirm" });
  const trigger = shown.getByRole("button", { name: "Dupliquer" });
  const dialog = page.getByRole("alertdialog", { name: "Dupliquer la recette ?" });
  const confirm = dialog.getByRole("button", { name: "Dupliquer" });

  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toBeVisible();
  await expect(confirm).toBeFocused();
  await closeWithEscape(page, dialog, trigger);

  await trigger.click();
  await expect(confirm).toBeFocused();
});

test("CPT-23.13 AC2: a menu open closes on Escape, on Tab and on a press outside without choosing, the focus back on its button", async ({
  page,
}) => {
  const shown = await openView(page, { component: "overlays", state: "menu" });
  const trigger = shown.getByRole("button", { name: "Autres actions" });
  const menu = page.getByRole("menu");
  const told = shown.locator("output");

  /** Opens the menu from its button with Enter and moves to its second item. */
  async function openOnTheSecondItem(): Promise<void> {
    await page.keyboard.press("Enter");
    await expect(menu).toBeVisible();
    await page.keyboard.press("ArrowDown");
    await expect(menu.getByRole("menuitem", { name: "Supprimer la recette" })).toBeFocused();
  }

  /** The menu is closed, nothing chosen, the focus on its button. */
  async function expectClosedWithoutChoosing(): Promise<void> {
    await expect(menu).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await expect(told).toHaveText("");
  }

  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  await openOnTheSecondItem();
  await page.keyboard.press("Escape");
  await expectClosedWithoutChoosing();

  await openOnTheSecondItem();
  await page.keyboard.press("Tab");
  await expectClosedWithoutChoosing();

  // A press on nothing, beside the view.
  await openOnTheSecondItem();
  const box = await shown.boundingBox();
  await page.mouse.click((box?.x ?? 0) + 4, (box?.y ?? 0) + (box?.height ?? 0) - 4);
  await expectClosedWithoutChoosing();
});

/** Lets two frames go by: a focus given back late (focus-trap waits one) has then been given. */
async function afterTwoFrames(page: Page): Promise<void> {
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      }),
  );
}

/**
 * Each element outside the dialog that is a sibling of the dialog or of one of its ancestors, with
 * its `aria-hidden`: every one when the dialog is open, nothing hidden when it is not.
 */
async function aroundTheDialog(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const said: string[] = [];
    const lineage: Element[] = [];
    for (
      let node = document.querySelector(".ui-overlay-layer");
      node !== null;
      node = node.parentElement
    ) {
      lineage.push(node);
    }
    for (const node of lineage) {
      for (const child of node.children) {
        if (
          !lineage.includes(child) &&
          !child.contains(document.querySelector("[role=alertdialog]"))
        ) {
          said.push(
            `${child.tagName}.${child.className}: ${child.getAttribute("aria-hidden") ?? "-"}`,
          );
        }
      }
    }
    return said;
  });
}

/**
 * What the page is, but for the dialog: its markup, its styles and how far it is scrolled. The
 * class of the root that says whether the rings show follows the last key or press, not the dialog.
 */
async function thePage(page: Page): Promise<string> {
  return page.evaluate((keysFocus) => {
    const root = document.documentElement.cloneNode(true);
    if (!(root instanceof Element)) {
      throw new Error("A copy of the root element is an element.");
    }
    root.classList.remove(keysFocus);
    if (root.classList.length === 0) {
      root.removeAttribute("class");
    }
    return `${window.scrollY} ${root.outerHTML.replace(/ aria-expanded="\w+"/g, "")}`;
  }, KEYS_FOCUS_CLASS);
}

const DIALOG_ON_A_LONG_PAGE = { component: "overlays", state: "dialog-on-a-long-page" } as const;

test("CPT-23.12 AC1: a confirmation dialog opened from a button holds the focus on its least destructive button, hides the page and keeps it from scrolling, named by its title", async ({
  page,
}) => {
  const shown = await openView(page, DIALOG_ON_A_LONG_PAGE);
  // Not by its role: hidden from assistive technology while the dialog is open.
  const trigger = shown.locator("button", { hasText: "Supprimer la recette" });
  const dialog = page.getByRole("alertdialog", { name: "Supprimer la recette ?" });
  const cancel = dialog.getByRole("button", { name: "Garder la recette" });
  const confirm = dialog.getByRole("button", { name: "Supprimer", exact: true });

  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  const scrolled = await page.evaluate(() => window.scrollY);
  expect(scrolled).toBeGreaterThan(0);
  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  await page.keyboard.press("Enter");

  await expect(dialog).toBeVisible();
  await expect(dialog).toHaveAttribute("aria-modal", "true");
  await expect(dialog).toHaveAccessibleDescription(
    "La tarte au citron sera retirée de la carte et de la liste des recettes.",
  );
  await expect(cancel).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(confirm).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(cancel).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(confirm).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(cancel).toBeFocused();

  const around = await aroundTheDialog(page);
  expect(around.length).toBeGreaterThan(0);
  expect(around.filter((said) => !said.endsWith(": true"))).toEqual([]);
  await expect(page.getByRole("button", { name: "Supprimer la recette" })).toHaveCount(0);

  // Neither the wheel nor a press beside the dialog scrolls the page or takes the focus.
  await page.mouse.move(20, 20);
  await page.mouse.wheel(0, -400);
  await afterTwoFrames(page);
  expect(await page.evaluate(() => window.scrollY)).toBe(scrolled);
  await page.mouse.click(20, 20);
  await expect(dialog).toBeVisible();
  await expect(cancel).toBeFocused();
});

test("CPT-23.12 AC2: a confirmation dialog closed by Escape or its cancel confirms nothing and leaves the page as it was, the focus on its button; confirmed, it tells it once", async ({
  page,
}) => {
  const shown = await openView(page, DIALOG_ON_A_LONG_PAGE);
  const trigger = shown.getByRole("button", { name: "Supprimer la recette" });
  const dialog = page.getByRole("alertdialog", { name: "Supprimer la recette ?" });
  const cancel = dialog.getByRole("button", { name: "Garder la recette" });
  const confirm = dialog.getByRole("button", { name: "Supprimer", exact: true });
  const confirmed = shown.locator("output");

  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  const before = await thePage(page);

  /** The dialog is closed, nothing confirmed, the focus on its button, the page as it was. */
  async function expectClosedAsItWas(): Promise<void> {
    await expect(dialog).toBeHidden();
    await afterTwoFrames(page);
    await expect(trigger).toBeFocused();
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await expect(confirmed).toHaveText("0");
    expect(await thePage(page)).toBe(before);
  }

  await page.keyboard.press("Enter");
  await expect(cancel).toBeFocused();
  await page.keyboard.press("Escape");
  await expectClosedAsItWas();

  await page.keyboard.press("Enter");
  await expect(cancel).toBeFocused();
  await page.keyboard.press("Enter");
  await expectClosedAsItWas();

  await trigger.click();
  await expect(cancel).toBeFocused();
  await cancel.click();
  await expectClosedAsItWas();

  await page.keyboard.press("Enter");
  await expect(cancel).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(confirm).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await afterTwoFrames(page);
  await expect(confirmed).toHaveText("1");
  await expect(trigger).toBeFocused();
  expect(await thePage(page)).toBe(before.replace("<output>0</output>", "<output>1</output>"));
});

test("CPT-23.12 AC3: a popover opened near the edge of the window is placed on the side with room, says it is open and closes on Escape or a press outside, the focus back on its trigger", async ({
  page,
}) => {
  const shown = await openView(page, { component: "overlays", state: "popover-at-the-edge" });
  const trigger = shown.getByRole("button", { name: "Tartes et flans" });
  const popover = page.getByRole("dialog", { name: "Catégorie de la recette" });
  const field = popover.getByRole("textbox", { name: "Nouvelle catégorie" });

  /** Opens the popover with the keyboard and sees it above its trigger, inside the window. */
  async function openAboveTheTrigger(): Promise<void> {
    await page.keyboard.press("Enter");
    await expect(popover).toBeVisible();
    await expect(field).toBeFocused();
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
    await expect(trigger).toHaveAttribute(
      "aria-controls",
      (await popover.getAttribute("id")) ?? "",
    );
    await expect
      .poll(
        async () => {
          const placed = await popover.boundingBox();
          const opener = await trigger.boundingBox();
          const window = page.viewportSize();
          return (
            placed !== null &&
            opener !== null &&
            window !== null &&
            placed.y + placed.height <= opener.y &&
            placed.y >= 0 &&
            placed.x >= 0 &&
            placed.x + placed.width <= window.width
          );
        },
        { message: "the popover is above its trigger, inside the window" },
      )
      .toBe(true);
  }

  /** The popover is closed, its trigger focused and saying so. */
  async function expectClosed(): Promise<void> {
    await expect(popover).toBeHidden();
    await expect(trigger).toBeFocused();
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await expect(trigger).not.toHaveAttribute("aria-controls");
  }

  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  await openAboveTheTrigger();
  await page.keyboard.press("Escape");
  await expectClosed();

  await openAboveTheTrigger();
  await shown.getByText("Une note à côté de la catégorie.").click();
  await expectClosed();
});

test("CPT-23.12 AC3: a popover opened on a page scrolled to its end leaves the page where it was, and Tab out of it closes it, the focus where Tab took it", async ({
  page,
}) => {
  const shown = await openView(page, { component: "overlays", state: "popover-on-a-long-page" });
  const trigger = shown.getByRole("button", { name: "Tartes et flans" });
  const popover = page.getByRole("dialog", { name: "Catégorie de la recette" });
  const next = shown.getByRole("button", { name: "Suivant" });

  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  const scrolled = await page.evaluate(() => window.scrollY);
  expect(scrolled).toBeGreaterThan(0);
  await page.keyboard.press("Tab");
  await expect(trigger).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(popover.getByRole("textbox", { name: "Nouvelle catégorie" })).toBeFocused();
  expect(await page.evaluate(() => window.scrollY)).toBe(scrolled);

  await page.keyboard.press("Tab");
  await expect(popover.getByRole("button", { name: "Créer" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(popover).toBeHidden();
  await expect(next).toBeFocused();
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  expect(await page.evaluate(() => window.scrollY)).toBe(scrolled);
});

test("CPT-25.5 AC4: a context menu open is walked with the arrows over its separator and chooses with Return, as the menu of CPT-23.13 does", async ({
  page,
}) => {
  const shown = await openView(page, { component: "overlays", state: "context-menu" });
  const trigger = shown.getByRole("button", { name: "Autres actions" });
  const menu = page.getByRole("menu");
  const entry = (name: string) => menu.getByRole("menuitem", { name });
  const told = shown.locator("output");

  await trigger.focus();
  await page.keyboard.press("Enter");
  await expect(entry("Dupliquer")).toBeFocused();
  await expect(menu.getByRole("separator")).toHaveCount(1);

  // Down past the separator to what removes, then round to the first, and back up round.
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(entry("Supprimer la recette")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(entry("Dupliquer")).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  await expect(entry("Imprimer la fiche")).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(menu).toBeHidden();
  await expect(told).toHaveText("imprimer");
  await expect(trigger).toBeFocused();
});

/**
 * Makes the page as the WebKit of High Sierra, that of Safari 11.1, which has no pointer events:
 * no `PointerEvent`, and none of its events reaches the page, a press being only `mousedown`.
 */
async function withoutPointerEvents(page: Page): Promise<void> {
  await page.addInitScript(() => {
    Reflect.deleteProperty(window, "PointerEvent");
    for (const type of ["pointerdown", "pointerup", "pointermove", "pointerover", "pointerout"]) {
      window.addEventListener(type, (event) => event.stopImmediatePropagation(), true);
    }
  });
}

test("CPT-44: in a WebKit without pointer events, as that of High Sierra, a menu and a popover open close on a press outside", async ({
  page,
}) => {
  await withoutPointerEvents(page);
  const menuView = await openView(page, { component: "overlays", state: "menu" });
  expect(await page.evaluate(() => "PointerEvent" in window)).toBe(false);
  const menuButton = menuView.getByRole("button", { name: "Autres actions" });
  const menu = page.getByRole("menu");
  await menuButton.click();
  await expect(menu).toBeVisible();
  const box = await menuView.boundingBox();
  await page.mouse.click((box?.x ?? 0) + 4, (box?.y ?? 0) + (box?.height ?? 0) - 4);
  await expect(menu).toBeHidden();
  await expect(menuButton).toHaveAttribute("aria-expanded", "false");

  const popoverView = await openView(page, { component: "overlays", state: "popover-at-the-edge" });
  const trigger = popoverView.getByRole("button", { name: "Tartes et flans" });
  const popover = page.getByRole("dialog", { name: "Catégorie de la recette" });
  await trigger.click();
  await expect(popover).toBeVisible();
  await popoverView.getByText("Une note à côté de la catégorie.").click();
  await expect(popover).toBeHidden();
  await expect(trigger).toBeFocused();
});
