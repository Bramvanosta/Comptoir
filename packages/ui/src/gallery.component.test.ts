import type { Locator, Page } from "@playwright/test";
import { Interaction, nameOfView, Theme } from "../gallery/view.ts";
import { VIEWS, type View } from "../gallery/views.tsx";
import { expect, reachWithTab } from "./harness/testing/focus-ring.ts";
import { checkView, openView, test } from "./harness/testing/gallery.ts";
import { expectToMatchItsReference } from "./harness/testing/reference.ts";
import {
  expectKeyboardOn,
  expectNotHighlighted,
  listOf,
  openWithKey,
} from "./harness/testing/select.ts";

/** Waits until the element matches the selector, a state the page alone can tell (`:hover`). */
async function expectToMatch(element: Locator, selector: string): Promise<void> {
  await expect
    .poll(() => element.evaluate((node, asked) => node.matches(asked), selector), {
      message: `the control matches ${selector}`,
    })
    .toBe(true);
}

async function openSelect(page: Page, select: Locator): Promise<Locator> {
  await reachWithTab(page, select);
  return openWithKey(page, select, "Enter");
}

/** Opens the select and moves from its first option, the chosen one, to the second. */
async function highlightSecondOption(page: Page, select: Locator): Promise<Locator> {
  const options = (await openSelect(page, select)).getByRole("option");
  await page.keyboard.press("ArrowDown");
  await expectKeyboardOn(options.nth(1));
  await expectNotHighlighted(options.first());
  return options.nth(1);
}

/** The menu, the popover or the dialog the page shows open: there is one at most. */
function overlayOf(page: Page): Locator {
  return page.locator("[role=menu], [role=dialog], [role=alertdialog]");
}

/** Opens the menu, the popover or the dialog of the trigger with the keyboard, and gives it once the focus is in it. */
async function unfold(page: Page, trigger: Locator): Promise<Locator> {
  await reachWithTab(page, trigger);
  await page.keyboard.press("Enter");
  const overlay = overlayOf(page);
  await expect(overlay).toBeVisible();
  await expect
    .poll(() => overlay.evaluate((node) => node.contains(document.activeElement)), {
      message: "the focus is in what opened",
    })
    .toBe(true);
  return overlay;
}

/** Reaches a field that proposes with Tab and types letters its proposals hold: they open. */
async function typeIn(page: Page, field: Locator): Promise<Locator> {
  await reachWithTab(page, field);
  await page.keyboard.type("cit");
  const proposals = page.getByRole("option");
  await expect(proposals.first()).toHaveAttribute("data-highlighted");
  return proposals;
}

/**
 * What a person does to the first control of a view for each interaction a view may ask. Each
 * waits for the state it produces, read from the page, before it returns: an input the page has
 * not taken yet when the next one or the screenshot comes is a race a faster machine loses.
 */
const INTERACTIONS: Readonly<Record<Interaction, (page: Page, control: Locator) => Promise<void>>> =
  {
    [Interaction.None]: async () => {},
    [Interaction.Hover]: async (_page, control) => {
      await control.hover();
      await expectToMatch(control, ":hover");
    },
    // The button of the pointer stays down, so the control stays pressed for the screenshot:
    // `releasePointer` lets it go once the test has looked at the view.
    [Interaction.Press]: async (page, control) => {
      await control.hover();
      await expectToMatch(control, ":hover");
      await page.mouse.down();
      await expectToMatch(control, ":active");
    },
    [Interaction.Focus]: reachWithTab,
    [Interaction.Open]: async (page, control) => {
      await openSelect(page, control);
    },
    [Interaction.Highlight]: async (page, control) => {
      await highlightSecondOption(page, control);
    },
    [Interaction.Choose]: async (page, control) => {
      const label = (await (await highlightSecondOption(page, control)).textContent()) ?? "";
      await page.keyboard.press("Enter");
      await expect(listOf(page)).toBeHidden();
      await expect(control).toHaveText(label);
      await expect(control).toBeFocused();
    },
    [Interaction.Unfold]: async (page, control) => {
      await unfold(page, control);
    },
    [Interaction.Type]: async (page, control) => {
      await typeIn(page, control);
    },
    [Interaction.TypeThenNext]: async (page, control) => {
      const proposals = await typeIn(page, control);
      await page.keyboard.press("ArrowDown");
      await expect(proposals.nth(1)).toHaveAttribute("data-highlighted");
      await expect(control).toBeFocused();
    },
    [Interaction.UnfoldThenNext]: async (page, control) => {
      const entries = (await unfold(page, control)).getByRole("menuitem");
      await expect(entries.first()).toBeFocused();
      await page.keyboard.press("ArrowDown");
      await expect(entries.nth(1)).toBeFocused();
    },
  };

/** Lets go of the button of the pointer a press holds down, and waits until nothing is pressed. */
async function releasePointer(page: Page): Promise<void> {
  await page.mouse.up();
  await expect(page.locator(":active")).toHaveCount(0);
}

/**
 * Opens the view, brings it to its state, checked again once an interaction has changed it, and
 * gives its element to what looks at it; then releases what the interaction holds.
 */
async function inItsState(
  page: Page,
  view: View,
  look: (shown: Locator) => Promise<void>,
): Promise<void> {
  const shown = await openView(page, view);
  if (view.interaction === Interaction.None) {
    await look(shown);
    return;
  }
  const control = shown.locator("button, input").first();
  try {
    await INTERACTIONS[view.interaction](page, control);
    await checkView(page, view);
    await look(shown);
  } finally {
    if (view.interaction === Interaction.Press) {
      await releasePointer(page);
    }
  }
}

// The components the shared pieces of the screens brought (CPT-05.4): the AC1 their views prove is
// that ticket's. Every other view proves the AC1 of CPT-05.3.
const COMPONENTS_OF_CPT_05_4: ReadonlySet<string> = new Set([
  "badge",
  "filter-chips",
  "tabs",
  "two-way-switch",
  "menu",
  "popover",
  "dialog",
  "banner",
]);

// The field the recipe page edits its values in, where they are shown (CPT-07.6): the name in
// its header (AC1), the quantity, the note and the loss of a line (AC2).
const COMPONENTS_OF_CPT_07_6: ReadonlySet<string> = new Set(["inline-field"]);

// The marks and inputs of Prune A (CPT-25.3), and the catalogue of the icons (CPT-25.2).
const COMPONENTS_OF_CPT_25_3: ReadonlySet<string> = new Set([
  "rate",
  "figure",
  "kbd",
  "segmented",
  "search-field",
  "field-grid",
  "stepper",
]);

const COMPONENTS_OF_CPT_25_4: ReadonlySet<string> = new Set([
  "section",
  "list",
  "event-row",
  "lines",
  "callout",
  "text",
  "table",
  "step-row",
  "price-chart",
  "empty-state",
  "recipe-card",
  "icon-grid",
]);

function criterionOf(view: View): string {
  if (view.component === "icon") {
    return "CPT-25.2";
  }
  if (view.component === "frame") {
    return "CPT-25.6 AC1";
  }
  if (view.component === "sheet") {
    return "CPT-25.5 AC1";
  }
  if (view.component === "tabs" && view.state.startsWith("toolbar")) {
    return "CPT-25.28 AC2";
  }
  if (view.component === "command-palette") {
    return "CPT-25.25 AC1";
  }
  // The stack of a full cost and the lines of its parts (CPT-14.3).
  if (
    view.component === "cost-stack" ||
    (view.component === "lines" && view.state === "full-cost")
  ) {
    return "CPT-14.3 AC1";
  }
  // The tiles of the list of recipes on a channel, their bar marking the target, and the pop-up
  // of the channel (CPT-14.4).
  if (
    (view.component === "recipe-card" && view.state === "margins") ||
    (view.component === "menu" && view.state === "pop-up-prefixed")
  ) {
    return "CPT-14.4 AC1";
  }
  // The cards of the channels of a recipe, the bar marking its target (CPT-14.7).
  if (view.component === "channel-card") {
    return "CPT-14.7 AC1";
  }
  // A request to validate, its two answers, and an answer refused said under its detail (CPT-16.4).
  if (view.component === "request-row") {
    return "CPT-16.4 AC1";
  }
  // A change beside its title, or under it once both no longer hold on one line (Recette 0.3.0-rc.2
  // CPT-34).
  if (view.component === "change" && view.state === "wrapping") {
    return "Recette 0.3.0-rc.2 CPT-34";
  }
  // The chips of the allergens and of their kinds in the sheet "Modifier" of an article (CPT-26.4).
  if (view.component === "toggle-chips") {
    return "CPT-26.4 AC6";
  }
  // The box of "Sans valeurs nutritionnelles" in the form of the yield of a recipe (CPT-26.23).
  if (view.component === "checkbox") {
    return "CPT-26.23 AC4";
  }
  // The change of a write, before and after, in the inspector of Activité (CPT-16.13).
  if (view.component === "change") {
    return "CPT-16.13 AC1";
  }
  // "Période", a way chosen from a menu (CPT-29.9 AC4), and the note of a supplier (AC3).
  if (view.component === "segmented" && view.state.startsWith("with-menu")) {
    return "CPT-29.9 AC4";
  }
  if (view.component === "field" && view.state === "multiline") {
    return "CPT-29.9 AC3";
  }
  // The mark after the label of a field, at the gap of every field (Recette 0.3.0-rc.2 CPT-19).
  if (view.component === "field" && view.state === "label-after") {
    return "Recette 0.3.0-rc.2 CPT-19";
  }
  // A text of one line that wraps and grows with it (Recette 0.3.0-rc.2 CPT-21).
  if (view.component === "field" && view.state === "wrapping") {
    return "Recette 0.3.0-rc.2 CPT-21";
  }
  // A row with an icon alone in the place of the badge: a need of the forecast (CPT-27.10).
  if (view.component === "list" && view.state === "icons") {
    return "CPT-27.10 AC1";
  }
  // The arrows of the channels of a recipe and of the pages of an invoice (Recette 0.3.0-rc.3
  // CPT-43).
  if (view.component === "pager") {
    return "Recette 0.3.0-rc.3 CPT-43";
  }
  // The bar of the utilisation of an appliance (CPT-11.6).
  if (view.component === "margin-bar") {
    return "CPT-11.6 AC1";
  }
  if (COMPONENTS_OF_CPT_25_4.has(view.component)) {
    return "CPT-25.4 AC1";
  }
  if (COMPONENTS_OF_CPT_25_3.has(view.component)) {
    return "CPT-25.3 AC1";
  }
  // The field that adds a component, its proposals and the keyboard path (CPT-07.11).
  if (view.component === "proposal-field") {
    return "CPT-07.11 AC3";
  }
  if (COMPONENTS_OF_CPT_07_6.has(view.component)) {
    return "CPT-07.6 AC1";
  }
  return COMPONENTS_OF_CPT_05_4.has(view.component) ? "CPT-05.4 AC1" : "CPT-05.3 AC1";
}

const CONTROLS = "button, input:not([aria-hidden]), textarea, [role=option]";

for (const declared of VIEWS.filter((view) => !view.isFixture)) {
  for (const theme of Object.values(Theme)) {
    const view = { ...declared, theme };
    const name = nameOfView(view);

    test(`${criterionOf(view)}: the view ${name} passes the checks in its state and matches its reference, ${theme}`, async ({
      page,
    }) => {
      await inItsState(page, view, async (shown) => {
        // What the view declares is held to what it shows.
        const controls = await shown.locator(CONTROLS).filter({ visible: true }).count();
        expect(controls === 0, `the view shows ${controls} controls`).toBe(
          view.holdsNoControl === true,
        );
        // On a developer's machine the view is opened and checked, never compared.
        await expectToMatchItsReference(shown, view);
      });
    });
  }
}
