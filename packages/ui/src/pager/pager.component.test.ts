import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

/** The opacity of a control dimmed, `.ui-button[data-disabled]`. */
const DIMMED = "0.45";

test("Recette 0.3.0-rc.3 CPT-43: a carousel moves by its arrows, says where it stands politely, and its arrow at an end is dimmed, keeps the focus and does nothing", async ({
  page,
}) => {
  const shown = await openView(page, { component: "pager", state: "carousel-start" });
  const at = shown.locator(".ui-pager-at");
  const previous = shown.getByRole("button", { name: "Canaux précédents" });
  const next = shown.getByRole("button", { name: "Canaux suivants" });

  await expect(at).toHaveText("1 et 2 sur 3");
  await expect(at).toHaveAttribute("aria-live", "polite");
  await expect(previous).toHaveAttribute("aria-disabled", "true");
  await expect(previous).toHaveCSS("opacity", DIMMED);
  await expect(next).toHaveCSS("opacity", "1");
  // Playwright waits for a control that says it is disabled to be enabled: the press is forced.
  await previous.click({ force: true });
  await expect(at).toHaveText("1 et 2 sur 3");

  await next.focus();
  await page.keyboard.press("Enter");
  await expect(at).toHaveText("2 et 3 sur 3");
  await expect(next).toHaveAttribute("aria-disabled", "true");
  await expect(next).toHaveCSS("opacity", DIMMED);
  await expect(next).toBeFocused();
  await page.keyboard.press("Space");
  await expect(at).toHaveText("2 et 3 sur 3");

  await previous.click();
  await expect(at).toHaveText("1 et 2 sur 3");
});

test("Recette 0.3.0-rc.3 CPT-43: the pages of a file stand between their arrows, the page shown said in words to assistive technology", async ({
  page,
}) => {
  const shown = await openView(page, { component: "pager", state: "pages-end" });
  const at = shown.locator(".ui-pager-at");
  const previous = shown.getByRole("button", { name: "Page précédente" });
  const next = shown.getByRole("button", { name: "Page suivante" });

  await expect(shown.locator(".ui-pager > *")).toHaveCount(3);
  await expect(shown.locator(".ui-pager > *").nth(1)).toHaveClass("ui-pager-at");
  await expect(at).toHaveText("3/3Page 3 sur 3");
  await expect(at.locator("[aria-hidden='true']")).toHaveText("3/3");
  await expect(next).toHaveAttribute("aria-disabled", "true");

  await previous.click();
  await expect(at).toHaveText("2/3Page 2 sur 3");
  await expect(next).toHaveAttribute("aria-disabled", "false");
});
