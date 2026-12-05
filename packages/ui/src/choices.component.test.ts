import { expect } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";

test("CPT-05.4 AC3: filter chips walked with the arrow keys choose as they move, tell their owner, and say which is chosen", async ({
  page,
}) => {
  const shown = await openView(page, { component: "choices", state: "filter-chips" });
  const group = shown.getByRole("radiogroup", { name: "Catégorie" });
  const chip = (name: string) => group.getByRole("radio", { name });
  const told = shown.getByRole("status");
  const all = chip("Toutes 10");
  const toComplete = chip("À compléter 1");
  const tartes = chip("Tartes et flans 2");
  const bases = chip("Bases 4");

  await page.keyboard.press("Tab");
  await expect(all).toBeFocused();
  await expect(all).toBeChecked();

  await page.keyboard.press("ArrowRight");
  await expect(toComplete).toBeFocused();
  await expect(toComplete).toBeChecked();
  await expect(all).not.toBeChecked();
  await expect(told).toHaveText("a-completer");

  await page.keyboard.press("ArrowRight");
  await expect(tartes).toBeFocused();
  await expect(tartes).toBeChecked();
  await expect(group.getByRole("radio", { checked: true })).toHaveCount(1);
  await expect(told).toHaveText("tartes");

  // From the first chip, back to the last.
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await expect(bases).toBeFocused();
  await expect(bases).toBeChecked();
  await expect(told).toHaveText("bases");

  // Tab leaves the group: the chips are one stop of the keyboard, not one each.
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Tab");
  await expect(bases).toBeFocused();
});

test("CPT-05.4 AC3: tabs walked with the arrow keys show the panel of each as they move, tell their owner, and say which is chosen", async ({
  page,
}) => {
  const shown = await openView(page, { component: "choices", state: "tabs" });
  const list = shown.getByRole("tablist", { name: "Achats" });
  const articles = list.getByRole("tab", { name: "Articles" });
  const suppliers = list.getByRole("tab", { name: "Fournisseurs" });
  const panel = shown.getByRole("tabpanel");
  const told = shown.getByRole("status");

  await page.keyboard.press("Tab");
  await expect(articles).toBeFocused();
  await expect(list.getByRole("tab", { selected: true })).toHaveText("Articles");
  await expect(shown.getByRole("tabpanel", { name: "Articles" })).toHaveText(
    "Les articles achetés, avec le prix de leur offre préférée.",
  );

  await page.keyboard.press("ArrowRight");
  await expect(suppliers).toBeFocused();
  await expect(list.getByRole("tab", { selected: true })).toHaveText("Fournisseurs");
  await expect(told).toHaveText("fournisseurs");
  await expect(panel).toHaveCount(1);
  await expect(shown.getByRole("tabpanel", { name: "Fournisseurs" })).toHaveText(
    "Les fournisseurs, avec le nombre de leurs offres.",
  );

  // From the last tab, back to the first.
  await page.keyboard.press("ArrowRight");
  await expect(articles).toBeFocused();
  await expect(list.getByRole("tab", { selected: true })).toHaveText("Articles");
  await expect(told).toHaveText("articles");

  await page.keyboard.press("ArrowLeft");
  await expect(suppliers).toBeFocused();
  await expect(list.getByRole("tab", { selected: true })).toHaveText("Fournisseurs");

  // Tab leaves the list for the panel it shows: the tabs are one stop of the keyboard.
  await page.keyboard.press("Tab");
  await expect(shown.getByRole("tabpanel", { name: "Fournisseurs" })).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(suppliers).toBeFocused();
});

test("CPT-05.4 AC3: the two-way switch walked with the arrow keys chooses the other way, tells its owner, says which is chosen, and always keeps one", async ({
  page,
}) => {
  const shown = await openView(page, { component: "choices", state: "two-way-switch" });
  const group = shown.getByRole("radiogroup", { name: "Mode" });
  const sheet = group.getByRole("radio", { name: "Fiche technique" });
  const editing = group.getByRole("radio", { name: "Édition" });
  const told = shown.getByRole("status");

  await page.keyboard.press("Tab");
  await expect(sheet).toBeFocused();
  await expect(sheet).toBeChecked();

  await page.keyboard.press("ArrowRight");
  await expect(editing).toBeFocused();
  await expect(editing).toBeChecked();
  await expect(sheet).not.toBeChecked();
  await expect(told).toHaveText("edition");

  // Pressing the chosen way keeps it chosen: the switch is never left without a way.
  await page.keyboard.press("Space");
  await expect(editing).toBeChecked();
  await expect(group.getByRole("radio", { checked: true })).toHaveCount(1);

  // From the last way, back to the first.
  await page.keyboard.press("ArrowRight");
  await expect(sheet).toBeFocused();
  await expect(sheet).toBeChecked();
  await expect(told).toHaveText("fiche");

  await page.keyboard.press("ArrowLeft");
  await expect(editing).toBeChecked();
  await expect(told).toHaveText("edition");
});

for (const { state, label, first, second, last } of [
  {
    state: "filter-chips",
    label: "Catégorie",
    first: "Toutes 10",
    second: "À compléter 1",
    last: "Bases 4",
  },
  {
    state: "two-way-switch",
    label: "Mode",
    first: "Fiche technique",
    second: "Édition",
    last: "Édition",
  },
] as const) {
  test(`CPT-23.11 AC2: the ${state} moves the checked choice with the focus on every arrow, is one stop of the keyboard, and says each choice a radio, checked or not`, async ({
    page,
  }) => {
    const shown = await openView(page, { component: "choices", state });
    const group = shown.getByRole("radiogroup", { name: label });
    const radios = group.locator("button");

    /** The choice given has the focus and is the only one checked, and the only stop of the group. */
    async function expectChecked(name: string): Promise<void> {
      const choice = group.getByRole("radio", { name });
      await expect(choice).toBeFocused();
      await expect(choice).toHaveAttribute("aria-checked", "true");
      await expect(choice).toHaveAttribute("tabindex", "0");
      await expect(group.locator('[aria-checked="true"]')).toHaveCount(1);
      await expect(group.locator('[tabindex="0"]')).toHaveCount(1);
    }

    // Every choice is a button that says its role and whether it is checked.
    for (const radio of await radios.all()) {
      await expect(radio).toHaveAttribute("role", "radio");
      await expect(radio).toHaveAttribute("aria-checked", /^(true|false)$/u);
    }

    await page.keyboard.press("Tab");
    await expectChecked(first);
    await page.keyboard.press("ArrowDown");
    await expectChecked(second);
    await page.keyboard.press("ArrowUp");
    await expectChecked(first);
    // Before the first, round to the last.
    await page.keyboard.press("ArrowUp");
    await expectChecked(last);

    // The group is one stop: Shift Tab leaves it, Tab comes back to the checked choice.
    await page.keyboard.press("Shift+Tab");
    await expect(group.locator(":focus")).toHaveCount(0);
    await page.keyboard.press("Tab");
    await expectChecked(last);
  });
}

test("A chip's badge is as far from its left edge as from its top and its bottom", async ({
  page,
}) => {
  const shown = await openView(page, { component: "choices", state: "filter-chips" });
  const chip = shown.getByRole("radio", { name: "Tartes et flans 2" });
  const gaps = await chip.evaluate((element) => {
    const outer = element.getBoundingClientRect();
    const badge = element.querySelector(".ui-badge")?.getBoundingClientRect();
    if (badge === undefined) throw new Error("the chip has no badge");
    return {
      left: Math.round(badge.left - outer.left),
      top: Math.round(badge.top - outer.top),
      bottom: Math.round(outer.bottom - badge.bottom),
    };
  });

  expect(gaps.left).toBe(gaps.top);
  expect(gaps.bottom).toBe(gaps.top);
});
