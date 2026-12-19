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

test("CPT-29.9 AC4: the first way of a segmented control opens its menu, announced current while chosen; an entry chosen names it, and another way chosen leaves it not current", async ({
  page,
}) => {
  const shown = await openView(page, { component: "segmented", state: "with-menu" });
  const period = shown.getByRole("group", { name: "Période" });
  const month = period.getByRole("button", { name: /^Mois/u });

  await expect(month).toHaveText("Novembre");
  await expect(month).toHaveAttribute("aria-current", "true");
  await expect(month).toHaveAttribute("data-checked", "");
  // "Période" is heard once: the radios of the other ways are a group without a name.
  await expect(period.getByRole("radiogroup")).not.toHaveAttribute("aria-label");
  await month.click();
  await page.getByRole("menuitemradio", { name: "Octobre" }).click();

  await expect(month).toHaveText("Octobre");
  await expect(month).toHaveAccessibleName("Mois : Octobre");
  await period.getByRole("radio", { name: "3 mois" }).click();
  await expect(period.getByRole("radio", { name: "3 mois" })).toBeChecked();
  await expect(month).toHaveAttribute("data-unchecked", "");
  await expect(month).not.toHaveAttribute("aria-current");

  // From the keyboard: the menu opens on its first entry, none checked once another way is chosen.
  await month.focus();
  await page.keyboard.press("ArrowDown");
  await expect(page.getByRole("menuitemradio", { name: "Septembre" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(month).toHaveText("Septembre");
  await expect(month).toHaveAttribute("aria-current", "true");
  await expect(month).toBeFocused();
  await expect(period.getByRole("radio", { checked: true })).toHaveCount(0);
});

test("CPT-29.9 AC4: the menu of the way chosen opens from the keyboard on the month checked", async ({
  page,
}) => {
  const shown = await openView(page, { component: "segmented", state: "with-menu-open" });
  const novembre = page.getByRole("menuitemradio", { name: "Novembre" });

  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(novembre).toBeFocused();
  await expect(novembre).toBeChecked();
  await expect(shown.getByRole("button", { name: /^Mois/u })).toHaveAttribute(
    "aria-expanded",
    "true",
  );
});
