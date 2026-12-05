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

test("CPT-25.17: a grip dragged with the pointer and let go asks to move the step where it was let go", async ({
  page,
}) => {
  const shown = await openView(page, { component: "step-row", state: "asked" });
  const grip = shown.getByRole("button", { name: "Déplacer l'étape 2" });
  const asked = shown.getByRole("status");
  const first = await shown.getByRole("button", { name: "Déplacer l'étape 1" }).boundingBox();

  await grip.hover();
  await page.mouse.down();
  await page.mouse.move((first?.x ?? 0) + 4, (first?.y ?? 0) + 4);
  await page.mouse.up();

  await expect(asked).toHaveText("2 dropped");
  // The grip of a step whose owner takes no drop asks nothing when it is let go.
  await shown.getByRole("button", { name: "Déplacer l'étape 1" }).click();
  await expect(asked).toHaveText("2 dropped");
});
