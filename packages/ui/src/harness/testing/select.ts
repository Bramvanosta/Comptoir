import { expect, type Locator, type Page } from "@playwright/test";

/** The attribute the select gives the option the keyboard or the pointer is on. */
const HIGHLIGHTED_ATTRIBUTE = "data-highlighted";

/** The list of the open select of the page: there is one at most. */
export function listOf(page: Page): Locator {
  return page.getByRole("listbox");
}

/**
 * Waits until the keyboard is on the option: it carries the mark of the highlighted option and it
 * is the active descendant of the select, which keeps the focus.
 */
export async function expectKeyboardOn(option: Locator): Promise<void> {
  await expect(option).toHaveAttribute(HIGHLIGHTED_ATTRIBUTE);
  const id = await option.getAttribute("id");
  const select = option.page().locator(`[role="combobox"][aria-activedescendant="${id}"]`);
  await expect(select).toBeFocused();
}

/** Waits until the option no longer carries the mark of the highlighted option. */
export async function expectNotHighlighted(option: Locator): Promise<void> {
  await expect(option).not.toHaveAttribute(HIGHLIGHTED_ATTRIBUTE);
}

/**
 * Opens the focused select with a key and gives its list once it takes the keys: the list is
 * visible and the keyboard is on the chosen option, the one the select makes active at opening.
 * For a select that has a chosen value.
 */
export async function openWithKey(page: Page, select: Locator, key: string): Promise<Locator> {
  await expect(select).toBeFocused();
  await page.keyboard.press(key);
  const list = listOf(page);
  await expect(list).toBeVisible();
  await expectKeyboardOn(list.getByRole("option", { selected: true }));
  return list;
}
