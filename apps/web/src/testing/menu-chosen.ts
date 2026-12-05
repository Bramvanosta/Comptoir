import type { Page } from "@playwright/test";
import { MENU_ITEM_EVENT } from "../shell/menu-items.ts";

/**
 * Chooses an item of a native menu, by its id in `src-tauri/src/menu.rs`, as the desktop shell
 * tells the window: the event of the menus with the id as its detail. The native menus are not on
 * the stage; `src-tauri/tests/menu.rs` holds which ids they send.
 */
export async function chooseInTheMenu(page: Page, id: string): Promise<void> {
  await page.evaluate(
    ([event, detail]) => window.dispatchEvent(new CustomEvent(event, { detail })),
    [MENU_ITEM_EVENT, id] as const,
  );
}
