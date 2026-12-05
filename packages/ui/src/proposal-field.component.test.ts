import type { Locator, Page } from "@playwright/test";
import { expect, reachWithTab } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";

// The field that adds a component to a recipe (CPT-07.11), on its gallery view: a field that
// proposes what holds the letters typed, its chips filtering them by kind.
const REST = { component: "proposal-field", state: "rest" } as const;

const fieldOf = (shown: Locator) =>
  shown.getByRole("combobox", { name: "Ajouter un article ou une recette" });
const proposalsOf = (shown: Locator) =>
  shown.getByRole("listbox", { name: "Propositions" }).getByRole("option");

/** Opens the view and types letters its proposals hold, the field reached with Tab. */
async function typed(page: Page): Promise<Locator> {
  const shown = await openView(page, REST);
  await reachWithTab(page, fieldOf(shown));
  await page.keyboard.type("cit");
  await expect(proposalsOf(shown)).toHaveCount(3);
  return shown;
}

test("CPT-07.11 AC3: the arrows walk the proposals while the focus stays in the field, and Enter chooses the one they are on", async ({
  page,
}) => {
  const shown = await typed(page);

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");

  await expect(fieldOf(shown)).toBeFocused();
  await expect(proposalsOf(shown).nth(2)).toHaveAttribute("data-highlighted");
  await expect(fieldOf(shown)).toHaveAttribute(
    "aria-activedescendant",
    (await proposalsOf(shown).nth(2).getAttribute("id")) ?? "",
  );
  await page.keyboard.press("Enter");
  // The view keeps the name chosen as the text of its field.
  await expect(fieldOf(shown)).toHaveValue("Crème citron");
});

test("CPT-07.11 AC3: Escape closes the list, the down arrow opens it again, and Escape on a closed list empties the field", async ({
  page,
}) => {
  const shown = await typed(page);
  const list = shown.getByRole("listbox", { name: "Propositions" });

  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();
  await expect(fieldOf(shown)).toHaveValue("cit");
  await expect(fieldOf(shown)).toHaveAttribute("aria-expanded", "false");
  await page.keyboard.press("ArrowDown");
  await expect(list).toBeVisible();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  await expect(fieldOf(shown)).toHaveValue("");
  await expect(fieldOf(shown)).toBeFocused();
});

test("CPT-07.11 AC5: Tab reaches the chips inside the list, the arrows choose one, and Escape there closes the list and gives the focus back to the field", async ({
  page,
}) => {
  const shown = await typed(page);
  const chips = shown.getByRole("radiogroup", { name: "Type" }).getByRole("radio");

  await page.keyboard.press("Tab");
  await expect(chips.first()).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(chips.nth(1)).toBeChecked();
  await expect(proposalsOf(shown)).toHaveText([
    "Citron jaune Ingrédient 3,20 € / kg",
    "Citron vert Ingrédient, déjà dans la recette sans prix",
  ]);
  await page.keyboard.press("Escape");

  await expect(shown.getByRole("listbox", { name: "Propositions" })).toBeHidden();
  await expect(fieldOf(shown)).toBeFocused();
});

test("CPT-07.11 AC3: the list says politely how many proposals it holds", async ({ page }) => {
  const shown = await typed(page);

  const said = shown.locator("[aria-live=polite]");
  await expect(said).toHaveText("3 propositions");
});

/** The id the field names as its active proposal, and that of the proposal at this place. */
async function expectActive(shown: Locator, at: number): Promise<void> {
  const proposal = proposalsOf(shown).nth(at);
  await expect(proposal).toHaveAttribute("data-highlighted");
  await expect(proposal).toHaveAttribute("aria-selected", "true");
  await expect(shown.locator("[role=option][data-highlighted]")).toHaveCount(1);
  await expect(fieldOf(shown)).toHaveAttribute(
    "aria-activedescendant",
    (await proposal.getAttribute("id")) ?? "",
  );
  await expect(fieldOf(shown)).toBeFocused();
}

test("CPT-23.14 AC1: the down arrow opens the list on its first proposal, the arrows go round it with the focus in the field, and Enter chooses and closes it", async ({
  page,
}) => {
  const shown = await typed(page);
  const list = shown.getByRole("listbox", { name: "Propositions" });
  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();
  await expect(fieldOf(shown)).not.toHaveAttribute("aria-controls");
  await expect(fieldOf(shown)).not.toHaveAttribute("aria-activedescendant");

  await page.keyboard.press("ArrowDown");

  await expect(fieldOf(shown)).toHaveAttribute("aria-expanded", "true");
  await expect(fieldOf(shown)).toHaveAttribute("aria-autocomplete", "list");
  await expect(fieldOf(shown)).toHaveAttribute(
    "aria-controls",
    (await list.getAttribute("id")) ?? "",
  );
  await expectActive(shown, 0);
  await page.keyboard.press("ArrowUp");
  await expectActive(shown, 2);
  await page.keyboard.press("ArrowDown");
  await expectActive(shown, 0);
  await page.keyboard.press("ArrowDown");
  await expectActive(shown, 1);
  await page.keyboard.press("Enter");

  // The name chosen still has proposals: the list is closed by the choice.
  await expect(fieldOf(shown)).toHaveValue("Citron vert");
  await expect(list).toBeHidden();
  await expect(fieldOf(shown)).toHaveAttribute("aria-expanded", "false");
  await expect(fieldOf(shown)).toBeFocused();
});

test("CPT-23.14 AC1: the up arrow opens a closed list on its last proposal, and a press on a proposal chooses it, the focus left in the field throughout", async ({
  page,
}) => {
  const shown = await typed(page);
  await page.keyboard.press("Escape");

  await page.keyboard.press("ArrowUp");
  await expectActive(shown, 2);
  // The field keeps the focus while the button is down on the proposal, then it is chosen.
  await proposalsOf(shown).first().hover();
  await page.mouse.down();
  await expect(fieldOf(shown)).toBeFocused();
  await page.mouse.up();

  await expect(fieldOf(shown)).toHaveValue("Citron jaune");
  await expect(shown.getByRole("listbox", { name: "Propositions" })).toBeHidden();
  await expect(fieldOf(shown)).toBeFocused();
});

test("CPT-23.14 AC1: a press beside the list closes it, the text kept", async ({ page }) => {
  const shown = await typed(page);
  const list = shown.getByRole("listbox", { name: "Propositions" });

  await page.mouse.click(2, 2);

  await expect(list).toBeHidden();
  await expect(fieldOf(shown)).toHaveAttribute("aria-expanded", "false");
  await expect(fieldOf(shown)).toHaveValue("cit");
});

test("CPT-23.14 AC2: Escape closes the list with the text kept, then empties the field, and is left to the page on an empty field", async ({
  page,
}) => {
  const shown = await typed(page);
  await page.evaluate(() => {
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        document.body.dataset["escapeTaken"] = String(event.defaultPrevented);
      }
    });
  });
  const taken = () => page.evaluate(() => document.body.dataset["escapeTaken"]);

  await page.keyboard.press("Escape");
  await expect(shown.getByRole("listbox", { name: "Propositions" })).toBeHidden();
  await expect(fieldOf(shown)).toHaveValue("cit");
  expect(await taken()).toBe("true");
  await page.keyboard.press("Escape");
  await expect(fieldOf(shown)).toHaveValue("");
  expect(await taken()).toBe("true");
  await page.keyboard.press("Escape");

  expect(await taken()).toBe("false");
  await expect(fieldOf(shown)).toBeFocused();
});

test("CPT-23.14 AC3: the live region says the status of the proposals once as they show, and nothing while there are none", async ({
  page,
}) => {
  const shown = await openView(page, REST);
  const said = shown.locator("[aria-live=polite]");
  await expect(said).toHaveCount(1);
  // Each text the region takes, kept on it as it changes.
  await said.evaluate((region) => {
    const heard: string[] = [];
    new MutationObserver(() => {
      heard.push(region.textContent ?? "");
      region.dataset["heard"] = JSON.stringify(heard);
    }).observe(region, { childList: true, characterData: true, subtree: true });
  });
  await reachWithTab(page, fieldOf(shown));

  await page.keyboard.type("zz");
  await expect(said).toHaveText("");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Backspace");
  await page.keyboard.type("cit");

  await expect(proposalsOf(shown)).toHaveCount(3);
  await expect(said).toHaveText("3 propositions");
  // "ci" and "cit" propose the same three: said once.
  await expect(said).toHaveAttribute("data-heard", JSON.stringify(["3 propositions"]));
});

test("CPT-23.14 AC1: while a text is composed, Enter is the composition's and chooses nothing", async ({
  page,
}) => {
  const shown = await typed(page);
  const compose = (kind: string) =>
    fieldOf(shown).evaluate((field, event) => {
      field.dispatchEvent(new CompositionEvent(event, { bubbles: true, data: "t" }));
    }, kind);

  await compose("compositionstart");
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");
  await compose("compositionend");

  await expect(fieldOf(shown)).toHaveValue("cit");
  await expect(proposalsOf(shown).first()).toHaveAttribute("data-highlighted");
  // The composition ended, from the next task, Enter chooses again.
  await page.evaluate(() => new Promise((done) => setTimeout(done, 0)));
  await page.keyboard.press("Enter");
  await expect(fieldOf(shown)).toHaveValue("Citron jaune");
});

test("CPT-23.14 AC1: Home and End move the caret of the field, not the active proposal", async ({
  page,
}) => {
  const shown = await typed(page);
  const caret = () => fieldOf(shown).evaluate((field: HTMLInputElement) => field.selectionStart);

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Home");
  await expectActive(shown, 1);
  expect(await caret()).toBe(0);
  await page.keyboard.press("End");

  await expectActive(shown, 1);
  expect(await caret()).toBe(3);
});

test("CPT-23.14 AC1: the pointer moving over a proposal makes it the active one, the focus in the field", async ({
  page,
}) => {
  const shown = await typed(page);

  await proposalsOf(shown).nth(2).hover();

  await expectActive(shown, 2);
  await page.keyboard.press("Enter");
  await expect(fieldOf(shown)).toHaveValue("Crème citron");
});

test("CPT-23.14 AC2: Escape with the focus left on the body, as WebKit leaves it after a press on a chip, closes the list", async ({
  page,
}) => {
  const shown = await typed(page);
  await fieldOf(shown).evaluate((field) => field.blur());
  await expect(shown.getByRole("listbox", { name: "Propositions" })).toBeVisible();

  await page.keyboard.press("Escape");

  await expect(shown.getByRole("listbox", { name: "Propositions" })).toBeHidden();
  await expect(fieldOf(shown)).toHaveValue("cit");
});

test("CPT-23.14 AC1: back from the chips, the field has its first proposal active again", async ({
  page,
}) => {
  const shown = await typed(page);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Tab");
  await expect(shown.locator("[role=option][data-highlighted]")).toHaveCount(0);

  await page.keyboard.press("Shift+Tab");

  await expectActive(shown, 0);
});

test("CPT-25.18: a proposal shows its value at its end, and the keys are said at the foot of the list", async ({
  page,
}) => {
  const shown = await typed(page);

  await expect(proposalsOf(shown).first().locator(".ui-proposal-value")).toHaveText("3,20 € / kg");
  await expect(shown.locator(".ui-proposal-hints")).toHaveText(
    "↑ ↓ pour choisir ⏎ pour doser ⇥ pour les types",
  );
});

test("CPT-25.18: a name that matches nothing says so above the list, its creation shown with its mark and its keys", async ({
  page,
}) => {
  const shown = await openView(page, REST);
  await reachWithTab(page, fieldOf(shown));
  await page.keyboard.type("Citron confit");

  await expect(shown.locator(".ui-proposal-heading")).toHaveText("Aucune proposition");
  await expect(proposalsOf(shown)).toHaveText([
    "Créer l'article « Citron confit » Un nouvel ingrédient, en grammes⏎",
  ]);
  await expect(proposalsOf(shown).locator(".ui-proposal-mark")).toBeVisible();
  await expect(proposalsOf(shown).locator(".ui-kbd")).toHaveText("⏎");
  await expect(shown.getByRole("radiogroup")).toHaveCount(0);
});
