import type { Locator } from "@playwright/test";
import { expect, reachWithTab } from "./harness/testing/focus-ring.ts";
import { checkView, openView, test } from "./harness/testing/gallery.ts";
import { expectKeyboardOn, listOf, openWithKey } from "./harness/testing/select.ts";

const KEYBOARD_SELECT = { component: "keyboard", state: "select" } as const;

function nextControlOf(shown: Locator): Locator {
  return shown.getByRole("button", { name: "Suivant" });
}

test("CPT-05.3 AC2: a button is reached with Tab, shows its focus, is activated with Enter and with Space, and is left with Tab", async ({
  page,
}) => {
  const shown = await openView(page, { component: "keyboard", state: "button" });
  const activations = shown.getByRole("status");

  await reachWithTab(page, shown.getByRole("button", { name: "Ajouter une part" }));
  await page.keyboard.press("Enter");
  await expect(activations).toHaveText("1");
  await page.keyboard.press("Space");
  await expect(activations).toHaveText("2");
  await page.keyboard.press("Tab");

  await expect(nextControlOf(shown)).toBeFocused();
});

test("CPT-23.16 AC3: a control focused with Tab shows its ring, and one focused by a click shows none", async ({
  page,
}) => {
  const shown = await openView(page, { component: "keyboard", state: "button" });
  const button = shown.getByRole("button", { name: "Ajouter une part" });
  const next = nextControlOf(shown);

  await next.click();
  await expect(next).toBeFocused();
  await expect(next).not.toShowAFocusRing();
  await page.keyboard.press("Shift+Tab");
  await expect(button).toBeFocused();
  await expect(button).toShowAFocusRing();
  await next.click();

  await expect(next).toBeFocused();
  await expect(next).not.toShowAFocusRing();
  await expect(button).not.toShowAFocusRing();
});

test("CPT-23.16 AC3: a press that focuses nothing, as Safari's on a button, hides the rings of a focus a script then moves, a modifier alone shows none, and Escape shows them", async ({
  page,
}) => {
  const shown = await openView(page, { component: "keyboard", state: "button" });
  const button = shown.getByRole("button", { name: "Ajouter une part" });
  const next = nextControlOf(shown);
  // Safari gives a button no focus on a press: the press is kept from focusing it, as there.
  await next.evaluate((element) => {
    element.addEventListener("mousedown", (event) => event.preventDefault());
  });
  const focusByScript = () => button.evaluate((element) => element.focus());

  await next.click();
  await expect(next).not.toBeFocused();
  await focusByScript();
  await expect(button).toBeFocused();
  await expect(button).not.toShowAFocusRing();
  await page.keyboard.press("Shift");
  await expect(button).not.toShowAFocusRing();
  await page.keyboard.press("Escape");

  await expect(button).toShowAFocusRing();
});

test("CPT-05.3 AC2: a field is reached with Tab, shows its focus, takes what is typed, and is left with Tab", async ({
  page,
}) => {
  const shown = await openView(page, { component: "keyboard", state: "field" });
  const field = shown.getByRole("textbox", { name: "Nom" });

  await reachWithTab(page, field);
  await page.keyboard.type("Minoterie exemple");
  await expect(field).toHaveValue("Minoterie exemple");
  await page.keyboard.press("Tab");

  await expect(nextControlOf(shown)).toBeFocused();
});

test("CPT-05.3 AC2: a select is reached with Tab, shows its focus, is opened, moved in and chosen from with the keyboard, and is left with Tab", async ({
  page,
}) => {
  const shown = await openView(page, KEYBOARD_SELECT);
  const select = shown.getByRole("combobox", { name: "Type d'article" });

  await reachWithTab(page, select);
  const list = await openWithKey(page, select, "Enter");
  await checkView(page, KEYBOARD_SELECT);
  await page.keyboard.press("ArrowDown");
  await expectKeyboardOn(list.getByRole("option", { name: "Ingrédients" }));
  await expect(list.getByRole("option", { name: "Ingrédients" })).toShowAFocusRing();
  await page.keyboard.press("Enter");

  await expect(list).toBeHidden();
  await expect(select).toHaveText("Ingrédients");
  await expect(select).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(nextControlOf(shown)).toBeFocused();
});

test("CPT-05.3 AC2: an open select finds an option by its first letters, and Escape closes it without choosing", async ({
  page,
}) => {
  const shown = await openView(page, KEYBOARD_SELECT);
  const select = shown.getByRole("combobox", { name: "Type d'article" });

  await page.keyboard.press("Tab");
  const list = await openWithKey(page, select, "Space");
  await page.keyboard.type("rev");
  await expectKeyboardOn(list.getByRole("option", { name: "Revendus tels quels" }));
  await page.keyboard.press("Escape");

  await expect(list).toBeHidden();
  await expect(select).toHaveText("Tous les types");
  await expect(select).toBeFocused();
});

test("CPT-23.11 AC1: tabs walked with the arrows, Home and End move the focus and the selection together, are one stop of the keyboard, and each controls its panel, the others hidden", async ({
  page,
}) => {
  const shown = await openView(page, { component: "keyboard", state: "tabs" });
  const list = shown.getByRole("tablist", { name: "Période" });
  const tab = (name: string) => list.getByRole("tab", { name });
  const day = tab("Jour");
  const week = tab("Semaine");
  const month = tab("Mois");
  const panels = shown.locator('[role="tabpanel"]');

  /** The tab given is focused and the only one selected; its panel alone shows, named by it. */
  async function expectChosen(chosen: Locator, text: string): Promise<void> {
    await expect(chosen).toBeFocused();
    await expect(chosen).toHaveAttribute("aria-selected", "true");
    await expect(list.getByRole("tab", { selected: true })).toHaveCount(1);
    await expect(list.locator('[tabindex="0"]')).toHaveCount(1);
    await expect(chosen).toHaveAttribute("tabindex", "0");
    await expect(shown.getByRole("tabpanel")).toHaveCount(1);
    await expect(
      shown.getByRole("tabpanel", { name: (await chosen.textContent()) ?? "" }),
    ).toHaveText(text);
    for (const each of await list.getByRole("tab").all()) {
      const panel = page.locator(`[id="${await each.getAttribute("aria-controls")}"]`);
      await expect(panel).toHaveAttribute("role", "tabpanel");
      const isSelected = (await each.getAttribute("aria-selected")) === "true";
      if (isSelected) {
        await expect(panel).not.toHaveAttribute("hidden", "");
      } else {
        await expect(panel).toHaveAttribute("hidden", "");
        await expect(each).toHaveAttribute("aria-selected", "false");
      }
    }
  }

  await expect(panels).toHaveCount(3);
  // Tab reaches the chosen tab, not the first.
  await page.keyboard.press("Tab");
  await expectChosen(week, "Les ventes de la semaine.");

  await page.keyboard.press("Home");
  await expectChosen(day, "Les ventes du jour.");
  await page.keyboard.press("End");
  await expectChosen(month, "Les ventes du mois.");
  // From the last tab, round to the first, and back.
  await page.keyboard.press("ArrowRight");
  await expectChosen(day, "Les ventes du jour.");
  await page.keyboard.press("ArrowLeft");
  await expectChosen(month, "Les ventes du mois.");
  await page.keyboard.press("ArrowLeft");
  await expectChosen(week, "Les ventes de la semaine.");

  // The list is one stop: Tab leaves it for the panel shown, then for what follows.
  await page.keyboard.press("Tab");
  await expect(shown.getByRole("tabpanel", { name: "Semaine" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(nextControlOf(shown)).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Shift+Tab");
  await expect(week).toBeFocused();
});

test("CPT-23.13 AC1: a menu opened by Enter on its button holds the focus on its first item, its arrows go round, Home and End reach its ends, a letter reaches the next item that starts with it, and Enter chooses, closes it and gives the focus back to the button", async ({
  page,
}) => {
  const shown = await openView(page, { component: "keyboard", state: "menu" });
  const button = shown.getByRole("button", { name: "Actions de la recette" });
  const menu = page.getByRole("menu", { name: "Actions de la recette" });
  const item = (name: string) => menu.getByRole("menuitem", { name });
  const told = shown.locator("output");

  /** The item given holds the focus, the only one highlighted. */
  async function expectOn(name: string): Promise<void> {
    await expect(item(name)).toBeFocused();
    await expect(item(name)).toHaveAttribute("data-highlighted");
    await expect(menu.locator("[data-highlighted]")).toHaveCount(1);
  }

  await reachWithTab(page, button);
  await expect(button).toHaveAttribute("aria-haspopup", "menu");
  await expect(button).toHaveAttribute("aria-expanded", "false");
  await page.keyboard.press("Enter");
  await expect(menu).toBeVisible();
  await expect(button).toHaveAttribute("aria-expanded", "true");
  await expect(button).toHaveAttribute("aria-controls", (await menu.getAttribute("id")) ?? "");
  await expectOn("Dupliquer");
  await expect(item("Dupliquer")).toShowAFocusRing();
  // The ring is drawn by a key, where Safari 13.1 has no `:focus-visible`.
  await expect(item("Dupliquer")).toHaveAttribute("data-focus-visible");

  // Round from the first to the last, and back.
  await page.keyboard.press("ArrowUp");
  await expectOn("Supprimer la recette");
  await page.keyboard.press("ArrowDown");
  await expectOn("Dupliquer");
  await page.keyboard.press("ArrowDown");
  await expectOn("Déplacer");
  await page.keyboard.press("End");
  await expectOn("Supprimer la recette");
  await page.keyboard.press("Home");
  await expectOn("Dupliquer");

  // A letter goes to the next item that starts with it, round to the first.
  await page.keyboard.press("d");
  await expectOn("Déplacer");
  await page.keyboard.press("d");
  await expectOn("Dupliquer");
  await page.keyboard.press("i");
  await expectOn("Imprimer");

  await page.keyboard.press("Enter");
  await expect(menu).toBeHidden();
  await expect(told).toHaveText("imprimer");
  await expect(button).toBeFocused();
  await expect(button).toHaveAttribute("aria-expanded", "false");

  // ArrowUp on the button opens it on its last item; Space chooses as Enter does.
  await page.keyboard.press("ArrowUp");
  await expectOn("Supprimer la recette");
  await page.keyboard.press("Space");
  await expect(menu).toBeHidden();
  await expect(told).toHaveText("supprimer");
  await expect(button).toBeFocused();

  // Opened with the pointer, the entry focused draws no ring until a key moves it.
  await button.click();
  await expect(item("Dupliquer")).toBeFocused();
  await expect(item("Dupliquer")).not.toHaveAttribute("data-focus-visible");
  await page.keyboard.press("ArrowDown");
  await expect(item("Déplacer")).toHaveAttribute("data-focus-visible");
});

test("CPT-23.13 AC3: a select opened by a key or a click has the option chosen active, the arrows, Home, End and a letter move the active option, Enter chooses it and closes the list, Escape closes it without a change, and the select says the value chosen", async ({
  page,
}) => {
  const shown = await openView(page, KEYBOARD_SELECT);
  const select = shown.getByRole("combobox", { name: "Type d'article" });
  const list = listOf(page);
  const option = (name: string) => list.getByRole("option", { name });

  /** The option given is the active one, the only one highlighted, the focus on the select. */
  async function expectActive(name: string): Promise<void> {
    await expectKeyboardOn(option(name));
    await expect(list.locator("[data-highlighted]")).toHaveCount(1);
    await expect(option(name)).toShowAFocusRing();
  }

  await reachWithTab(page, select);
  await expect(select).toHaveAttribute("aria-haspopup", "listbox");
  await expect(select).toHaveAttribute("aria-expanded", "false");
  await expect(select).not.toHaveAttribute("aria-activedescendant");
  await page.keyboard.press("ArrowDown");
  await expect(select).toHaveAttribute("aria-expanded", "true");
  await expect(select).toHaveAttribute("aria-controls", (await list.getAttribute("id")) ?? "");
  await expectActive("Tous les types");
  await expect(option("Tous les types")).toHaveAttribute("aria-selected", "true");

  // The arrows stop at the ends of the list; Home and End reach them.
  await page.keyboard.press("ArrowUp");
  await expectActive("Tous les types");
  await page.keyboard.press("End");
  await expectActive("Revendus tels quels");
  await page.keyboard.press("ArrowDown");
  await expectActive("Revendus tels quels");
  await page.keyboard.press("ArrowUp");
  await expectActive("Emballages");
  await page.keyboard.press("Home");
  await expectActive("Tous les types");
  await page.keyboard.press("e");
  await expectActive("Emballages");

  // Escape closes the list and changes nothing.
  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();
  await expect(select).toHaveAttribute("aria-expanded", "false");
  await expect(select).not.toHaveAttribute("aria-activedescendant");
  await expect(select).toHaveText("Tous les types");
  await expect(select).toBeFocused();

  // Opened by a click, the option chosen is active; Enter chooses the one the keyboard moved to.
  await select.click();
  await expect(list).toBeVisible();
  await expect(option("Tous les types")).toHaveAttribute("data-highlighted");
  await expect(select).toHaveAttribute(
    "aria-activedescendant",
    (await option("Tous les types").getAttribute("id")) ?? "",
  );
  await page.keyboard.press("ArrowDown");
  await expectActive("Ingrédients");
  await page.keyboard.press("Enter");
  await expect(list).toBeHidden();
  await expect(select).toHaveText("Ingrédients");
  await expect(select).toHaveAccessibleName("Type d'article");
  await expect(select).toBeFocused();

  // Opened again, by Space, the option now chosen is the active one and the selected one.
  await page.keyboard.press("Space");
  await expectActive("Ingrédients");
  await expect(option("Ingrédients")).toHaveAttribute("aria-selected", "true");
  await expect(option("Tous les types")).toHaveAttribute("aria-selected", "false");
  await page.keyboard.press("Escape");
  await expect(select).toHaveText("Ingrédients");

  // An option pressed is chosen, the focus left on the select while the press lasts.
  await select.click();
  await option("Emballages").hover();
  await page.mouse.down();
  await expect(select).toBeFocused();
  await page.mouse.up();
  await expect(list).toBeHidden();
  await expect(select).toHaveText("Emballages");
  await expect(select).toBeFocused();
});

test("CPT-23.13 AC3: a select opened again on a long chosen option in a short window shows that option inside its list", async ({
  page,
}) => {
  // A window too short for the four options: the list scrolls.
  await page.setViewportSize({ width: 800, height: 260 });
  const shown = await openView(page, KEYBOARD_SELECT);
  const select = shown.getByRole("combobox", { name: "Type d'article" });
  const list = listOf(page);
  const last = list.getByRole("option", { name: "Revendus tels quels" });

  await reachWithTab(page, select);
  await page.keyboard.press("Enter");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await expect(select).toHaveText("Revendus tels quels");
  await page.keyboard.press("Enter");
  await expectKeyboardOn(last);

  const frame = page.locator(".ui-select-popup");
  expect(await frame.evaluate((element) => element.scrollHeight > element.clientHeight)).toBe(true);
  const [inside, option] = await Promise.all([
    frame.evaluate((element) => {
      const box = element.getBoundingClientRect();
      const top = box.top + element.clientTop;
      return { top, bottom: top + element.clientHeight };
    }),
    last.boundingBox(),
  ]);
  expect(option?.y ?? 0).toBeGreaterThanOrEqual(inside.top);
  expect((option?.y ?? 0) + (option?.height ?? 0)).toBeLessThanOrEqual(inside.bottom);
});

test("CPT-23.13 AC3: a letter typed on a select with nothing chosen reaches the first option that starts with it, accents left aside", async ({
  page,
}) => {
  const shown = await openView(page, { component: "keyboard", state: "select-letters" });
  const select = shown.getByRole("combobox", { name: "Ingrédient" });
  const list = listOf(page);

  await reachWithTab(page, select);
  await page.keyboard.press("a");
  await expectKeyboardOn(list.getByRole("option", { name: "Ail", exact: true }));
  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();

  await page.keyboard.press("e");
  await expectKeyboardOn(list.getByRole("option", { name: "Émincé de volaille" }));
  await page.keyboard.press("Enter");
  await expect(select).toHaveText("Émincé de volaille");
});
