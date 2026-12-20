import type { Locator, Page } from "@playwright/test";
import { expect } from "./stage.ts";

/**
 * Opens the form of a new price of the offer of this supplier from "Changer le prix" of its menu
 * "…" (CPT-8 of the acceptance of 0.3.0-rc.1), once the panel of the prices of the preferred
 * offer read them, as a person does; gives the form, in the card of the offer.
 */
export async function openThePriceForm(page: Page, supplier: string): Promise<Locator> {
  await expect(
    page
      .getByRole("region", { name: "Prix de l'offre retenue" })
      .locator(".article-prices-since, .article-prices-none")
      .first(),
  ).toBeVisible();
  await page.getByRole("button", { name: `Autres actions, l'offre ${supplier}` }).click();
  await page.getByRole("menuitem", { name: "Changer le prix" }).click();
  const form = page.getByRole("form", {
    name: `Changer le prix de l'offre ${supplier}`,
  });
  await expect(form.getByRole("textbox", { name: "Nouveau prix HT" })).toBeFocused();
  return form;
}
