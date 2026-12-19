import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

// The tabs drawn as a segmented control keep their own keyboard and role: CPT-05.4 AC3 and
// CPT-23.11 AC1 (choices.component.test.ts, keyboard.component.test.ts) walk them on this look.

test("CPT-25.3 AC2: a segmented control of three ways walked with the arrows chooses each in turn, Space keeps the chosen one, and one is always chosen", async ({
  page,
}) => {
  const shown = await openView(page, { component: "segmented", state: "three" });
  const group = shown.getByRole("radiogroup").first();
  const radio = (name: string) => group.getByRole("radio", { name });

  await page.keyboard.press("Tab");
  await expect(radio("Liste")).toBeFocused();
  await expect(radio("Liste")).toBeChecked();

  await page.keyboard.press("ArrowRight");
  await expect(radio("Tableau")).toBeFocused();
  await expect(radio("Tableau")).toBeChecked();
  await expect(radio("Liste")).not.toBeChecked();

  // From the last way, back to the first.
  await page.keyboard.press("ArrowRight");
  await expect(radio("Cartes")).toBeChecked();

  await page.keyboard.press("ArrowLeft");
  await expect(radio("Tableau")).toBeChecked();

  await page.keyboard.press("Space");
  await expect(radio("Tableau")).toBeChecked();
  await expect(group.getByRole("radio", { checked: true })).toHaveCount(1);

  // The group is one stop of the keyboard: Tab leaves it for the next one.
  await page.keyboard.press("Tab");
  await expect(
    shown.getByRole("radiogroup").nth(1).getByRole("radio", { name: "Cartes" }),
  ).toBeFocused();
});
