import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

test("CPT-25.4 AC3: with its grip focused, Alt and an arrow ask to move the step one place, as the steps of CPT-07.9 ask it", async ({
  page,
}) => {
  const shown = await openView(page, { component: "step-row", state: "asked" });
  const grip = shown.getByRole("button", { name: "Déplacer l'étape 2" });
  const asked = shown.getByRole("status");

  await grip.focus();
  await page.keyboard.press("Alt+ArrowUp");
  await expect(asked).toHaveText("2 up");
  await page.keyboard.press("Alt+ArrowDown");
  await expect(asked).toHaveText("2 up, 2 down");
  // The grip keeps the focus: the owner moves the step, and the row with it.
  await expect(grip).toBeFocused();

  // A key that does not move asks nothing.
  await page.keyboard.press("Alt+ArrowLeft");
  await expect(asked).toHaveText("2 up, 2 down");
});
