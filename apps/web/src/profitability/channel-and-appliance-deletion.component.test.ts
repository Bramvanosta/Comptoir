import type { Page } from "@playwright/test";
import type {
  AppliancesOnTheirPage,
  ProductsSold,
  RecipesUsingTheAppliance,
  ShownChannels,
} from "../api/bindings.ts";
import {
  APPLIANCES,
  answerTheAppliancesScreen,
  applianceOf,
  CHILLER,
  OVEN,
  sidebarCounting,
  THE_APPLIANCES,
} from "../testing/appliances-of-the-example.ts";
import {
  answerTheChannelsScreen,
  COMMANDE,
  EVENEMENT,
  MARCHE,
  NOTHING_SOLD,
  ON_MARCHE,
  SALON_DE_THE,
  sidebarCountingChannels,
  THE_CHANNELS,
} from "../testing/channels-of-the-mockup.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
  failToReachCommandOnceReleased,
} from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART } from "../testing/counted-parts.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data set: Événement sells nothing and is deleted, Commande
// sells five products and is kept, as the core answers them on the set's today (CPT-16.20); among
// the appliances, the cooling cell no step uses is deleted and Four ventilé, which steps of five
// recipes use, is kept. Every sentence of a refusal is the core's; the core is the test's, in the
// stage.

const MESSAGE = "A sentence of the core, which the screen does not show.";

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const channelChoices = (page: Page) =>
  mainOf(page).getByRole("radiogroup", { name: "Canal" }).getByRole("radio");
const channelChoice = (page: Page, name: string) =>
  mainOf(page).getByRole("radiogroup", { name: "Canal" }).getByRole("radio", { name });
const channelMenu = (page: Page, name: string) =>
  toolbarOf(page).getByRole("button", { name: `Autres actions, le canal ${name}` });
const applianceRow = (page: Page, name: string) =>
  mainOf(page)
    .getByRole("table", { name: "Appareils" })
    .locator("tbody tr")
    .filter({ has: page.locator(".ui-row-text > b", { hasText: new RegExp(`^${name}$`, "u") }) });
const deleteTheAppliance = (page: Page) =>
  page
    .getByRole("region", { name: "Appareil" })
    .getByRole("button", { name: "Supprimer l'appareil" });
const menuOf = (page: Page) => page.getByRole("menu");
const entry = (page: Page, name: string) => page.getByRole("menuitem", { name });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });
const sheetOf = (page: Page) => page.getByRole("alertdialog");
const rowNames = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Appareils" }).locator("tbody .ui-row-text > b");
const sidebarEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

/** Lets the page run what a key or an event started: a few frames. */
async function nextFrames(page: Page): Promise<void> {
  await page.evaluate(
    () =>
      new Promise<void>((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))),
  );
}

/** Canaux without Événement, as the core lists it once the channel is deleted. */
const WITHOUT_EVENEMENT: ShownChannels = {
  channels: [SALON_DE_THE, COMMANDE, MARCHE],
  countShown: "3 canaux de vente",
};

/** The products Commande sells, as the refusal of its deletion names them in the example data. */
const COMMANDE_SELLS: ProductsSold = {
  products: [
    {
      kind: "recipe",
      id: "00000000-0000-4000-8000-0000000016a1",
      name: "Entremets framboise pistache",
    },
    { kind: "recipe", id: "00000000-0000-4000-8000-0000000016a2", name: "Flan vanille" },
    { kind: "article", id: "00000000-0000-4000-8000-0000000016a3", name: "Limonade 33 cl" },
    { kind: "recipe", id: "00000000-0000-4000-8000-0000000016a4", name: "Paris-brest individuel" },
    {
      kind: "recipe",
      id: "00000000-0000-4000-8000-0000000016a5",
      name: "Tartelette citron meringuée",
    },
  ],
  productsShown:
    "« Entremets framboise pistache », « Flan vanille », « Limonade 33 cl », « Paris-brest individuel » et « Tartelette citron meringuée »",
  said: "Ces 5 produits y sont vendus. Retire-les du canal d'abord.",
};

/** The recipes whose steps use the oven, as the refusal of its deletion names them. */
const OVEN_IN_USE: RecipesUsingTheAppliance = {
  recipes: [
    { id: "00000000-0000-4000-8000-0000000016b1", name: "Cookie chocolat noisette" },
    { id: "00000000-0000-4000-8000-0000000016b2", name: "Financier noisette" },
    { id: "00000000-0000-4000-8000-0000000016b3", name: "Flan vanille" },
    { id: "00000000-0000-4000-8000-0000000016b4", name: "Paris-brest individuel" },
    { id: "00000000-0000-4000-8000-0000000016b5", name: "Tartelette citron meringuée" },
  ],
  recipesShown:
    "« Cookie chocolat noisette », « Financier noisette », « Flan vanille », « Paris-brest individuel » et « Tartelette citron meringuée »",
  said: "Ces 5 recettes l'utilisent dans leurs étapes. Retire-le de leurs étapes d'abord.",
};

/** Appareils without the cooling cell, as the core reads it once the cell is deleted. */
const WITHOUT_THE_CHILLER: AppliancesOnTheirPage = {
  ...THE_APPLIANCES,
  subtitle: "3 appareils dont l'énergie se compte à l'étape",
  appliances: APPLIANCES.filter(({ appliance }) => appliance.id !== CHILLER.id),
};

/** Canaux opened on a channel the station keeps, the products of Marché answered too. */
async function openTheChannels(
  page: Page,
  state: string,
  channelId: string,
  sold = NOTHING_SOLD,
): Promise<void> {
  answerTheChannelsScreen(page, {
    preferences: { countedParts: COUNTING_EVERY_PART, channelId },
    sold,
  });
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [MARCHE.id, COUNTING_EVERY_PART],
    answer: ON_MARCHE,
  });
  await openScreen(page, { screen: Screen.Channel, state });
}

/** What the station keeps once a channel is chosen. */
function answerTheChoice(page: Page, channelId: string): readonly unknown[] {
  return answerCommand(page, {
    command: "chooseChannel",
    arguments: [channelId],
    answer: { countedParts: COUNTING_EVERY_PART, channelId },
  });
}

test("CPT-16.22 AC1: on Événement, which sells nothing, the menu … of the toolbar holds Renommer le canal and Supprimer le canal with ⌘⌫, as in Canal-menu-supprimer", async ({
  page,
}) => {
  await openTheChannels(page, "menu-delete", EVENEMENT.id);
  await expect(channelChoice(page, "Événement")).toHaveAttribute("aria-checked", "true");

  await channelMenu(page, "Événement").click();

  await expect(menuOf(page).getByRole("menuitem")).toHaveText([
    "Renommer le canal",
    "Supprimer le canal⌘⌫",
  ]);
  await expect(entry(page, "Renommer le canal")).toBeFocused();
  await entry(page, "Supprimer le canal").hover();
  await keepScreen(page);
});

test("CPT-16.22 AC2: Supprimer le canal on Événement takes it off the segmented control at once, Marché shows behind the banner Canal Événement supprimé, and Annuler brings Événement back with its settings", async ({
  page,
}) => {
  await openTheChannels(page, "deleted", EVENEMENT.id);
  const deleted = answerCommand(page, {
    command: "deleteChannel",
    arguments: [EVENEMENT.id],
    answer: null,
  });
  answerCommand(page, { command: "listChannels", arguments: [], answer: WITHOUT_EVENEMENT });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCountingChannels("3"),
  });
  answerTheChoice(page, MARCHE.id);

  await channelMenu(page, "Événement").click();
  await entry(page, "Supprimer le canal").click();

  await expect(banner(page)).toContainText("Canal Événement supprimé");
  await expect(channelChoices(page)).toHaveText(["Salon de thé", "Commande", "Marché"]);
  await expect(channelChoice(page, "Marché")).toHaveAttribute("aria-checked", "true");
  await expect(mainOf(page).getByRole("textbox", { name: "Nom" })).toHaveValue("Marché");
  await expect(toolbarOf(page)).toContainText("3 canaux de vente");
  await expect(sidebarEntry(page, "Canaux")).toHaveText("Canaux3");
  await expect(channelMenu(page, "Marché")).toBeFocused();
  expect(deleted).toHaveLength(1);
  await keepScreen(page);

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "channel", id: EVENEMENT.id }],
    answer: null,
  });
  answerCommand(page, { command: "listChannels", arguments: [], answer: THE_CHANNELS });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCountingChannels("4"),
  });
  answerTheChoice(page, EVENEMENT.id);
  await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(channelChoices(page)).toHaveText([
    "Salon de thé",
    "Commande",
    "Marché",
    "Événement",
  ]);
  await expect(channelChoice(page, "Événement")).toHaveAttribute("aria-checked", "true");
  await expect(mainOf(page).getByRole("textbox", { name: "Nom" })).toHaveValue("Événement");
  await expect(mainOf(page).getByRole("textbox", { name: "TVA par défaut" })).toHaveValue(
    "10\u00a0%",
  );
  await expect(
    mainOf(page).getByRole("textbox", { name: "Objectif de taux de marque" }),
  ).toHaveValue("40\u00a0%");
  await expect(toolbarOf(page)).toContainText("4 canaux de vente");
  await expect(channelMenu(page, "Événement")).toBeFocused();
  expect(undone).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-16.22 AC3: Supprimer le canal on Commande, which sells, opens the sheet Commande ne peut pas être supprimé with the core's sentence and its products, each a link to its page, and OK; Commande stays", async ({
  page,
}) => {
  await openTheChannels(page, "deletion-refused", COMMANDE.id, ON_MARCHE);
  const refused = failCommand(page, {
    command: "deleteChannel",
    arguments: [COMMANDE.id],
    refusal: { kind: "channel_sells", message: MESSAGE, data: COMMANDE_SELLS },
  });

  await channelMenu(page, "Commande").click();
  await entry(page, "Supprimer le canal").click();

  const sheet = sheetOf(page);
  await expect(sheet.getByRole("heading", { level: 2 })).toHaveText(
    "Commande ne peut pas être supprimé",
  );
  await expect(sheet).toContainText("Ces 5 produits y sont vendus. Retire-les du canal d'abord.");
  const links = sheet.getByRole("link");
  await expect(links).toHaveText(COMMANDE_SELLS.products.map(({ name }) => name));
  await expect(links.nth(0)).toHaveAttribute(
    "href",
    "/recettes/00000000-0000-4000-8000-0000000016a1",
  );
  await expect(links.nth(2)).toHaveAttribute(
    "href",
    "/achats/articles/00000000-0000-4000-8000-0000000016a3",
  );
  await expect(sheet.getByRole("button", { name: "OK" })).toBeFocused();
  await expect(banner(page)).toHaveCount(0);
  await keepScreen(page);

  await sheet.getByRole("button", { name: "OK" }).click();

  await expect(sheetOf(page)).toHaveCount(0);
  await expect(channelChoices(page)).toHaveText([
    "Salon de thé",
    "Commande",
    "Marché",
    "Événement",
  ]);
  await expect(channelChoice(page, "Commande")).toHaveAttribute("aria-checked", "true");
  await expect(channelMenu(page, "Commande")).toBeFocused();
  expect(refused).toHaveLength(1);
});

test("CPT-16.22: a deletion of a channel is sent once while the core has not answered, by the menu or ⌘⌫, and ⌘⌫ deletes nothing while the sheet of a refusal is open", async ({
  page,
}) => {
  await openTheChannels(page, "deleted-once", EVENEMENT.id);
  const held = answerCommandOnceReleased(page, {
    command: "deleteChannel",
    arguments: [EVENEMENT.id],
    answer: null,
  });
  answerCommand(page, { command: "listChannels", arguments: [], answer: WITHOUT_EVENEMENT });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCountingChannels("3"),
  });
  answerTheChoice(page, MARCHE.id);

  await channelMenu(page, "Événement").click();
  await entry(page, "Supprimer le canal").click();
  await expect.poll(() => held.received.length).toBe(1);
  await chooseInTheMenu(page, "delete");
  await channelMenu(page, "Événement").click();
  await entry(page, "Supprimer le canal").click();
  held.release();
  await held.handedBack();

  await expect(banner(page)).toContainText("Canal Événement supprimé");
  await expect(channelChoice(page, "Marché")).toHaveAttribute("aria-checked", "true");
  expect(held.received).toHaveLength(1);

  const refused = failCommand(page, {
    command: "deleteChannel",
    arguments: [MARCHE.id],
    refusal: {
      kind: "channel_sells",
      message: MESSAGE,
      data: { ...COMMANDE_SELLS, said: "Ces 5 produits y sont vendus." },
    },
  });
  await chooseInTheMenu(page, "delete");
  await expect(sheetOf(page)).toContainText("Marché ne peut pas être supprimé");
  await chooseInTheMenu(page, "delete");
  await sheetOf(page).getByRole("button", { name: "OK" }).click();
  await expect(sheetOf(page)).toHaveCount(0);
  expect(refused).toHaveLength(1);
});

test("CPT-16.22: a deletion of a channel the core does not answer is said under the toolbar, and the channel stays", async ({
  page,
}) => {
  await openTheChannels(page, "not-deleted", EVENEMENT.id);
  failToReachCommand(page, { command: "deleteChannel", arguments: [EVENEMENT.id] });

  await channelMenu(page, "Événement").click();
  await entry(page, "Supprimer le canal").click();

  await expect(mainOf(page).getByRole("alert")).toHaveText(
    "Le canal Événement n'a pas été supprimé. Comptoir ne répond pas. Réessaie dans un instant.",
  );
  await expect(channelChoice(page, "Événement")).toHaveAttribute("aria-checked", "true");
  await expect(banner(page)).toHaveCount(0);
  await checkScreen(page);

  // Another channel chosen takes what was said away.
  answerTheChoice(page, MARCHE.id);
  await channelChoice(page, "Marché").click();
  await expect(channelChoice(page, "Marché")).toHaveAttribute("aria-checked", "true");
  await expect(mainOf(page).getByRole("alert")).toHaveCount(0);
});

test("CPT-16.22: a deletion asked before the products of the channel were read, and not done once they are, stays said under the toolbar", async ({
  page,
}) => {
  answerTheChannelsScreen(page, {
    preferences: { countedParts: COUNTING_EVERY_PART, channelId: EVENEMENT.id },
  });
  const products = answerCommandOnceReleased(page, {
    command: "readProductsSoldOnChannel",
    arguments: [EVENEMENT.id, COUNTING_EVERY_PART],
    answer: NOTHING_SOLD,
  });
  const deletion = failToReachCommandOnceReleased(page, {
    command: "deleteChannel",
    arguments: [EVENEMENT.id],
  });
  await openScreen(page, { screen: Screen.Channel, state: "not-deleted-products-read-meanwhile" });
  await expect(channelChoice(page, "Événement")).toHaveAttribute("aria-checked", "true");

  await chooseInTheMenu(page, "delete");
  await expect.poll(() => deletion.received.length).toBe(1);
  products.release();
  await products.handedBack();
  deletion.release();
  await deletion.handedBack();

  const said = mainOf(page).getByRole("alert");
  await expect(said).toHaveText(
    "Le canal Événement n'a pas été supprimé. Comptoir ne répond pas. Réessaie dans un instant.",
  );
  await nextFrames(page);
  await expect(said).toBeVisible();
});

test("CPT-16.22: deleting the only channel keeps the menu … with its entries greyed and the focus on it; Annuler brings the channel back with the focus there, and the banner closed leaves it there too", async ({
  page,
}) => {
  const only: ShownChannels = { channels: [EVENEMENT], countShown: "1 canal de vente" };
  const none: ShownChannels = { channels: [], countShown: "Aucun canal de vente" };
  answerTheChannelsScreen(page, {
    channels: only,
    preferences: { countedParts: COUNTING_EVERY_PART, channelId: EVENEMENT.id },
    sold: NOTHING_SOLD,
  });
  await openScreen(page, { screen: Screen.Channel, state: "only-one" });
  answerCommand(page, { command: "deleteChannel", arguments: [EVENEMENT.id], answer: null });
  answerCommand(page, { command: "listChannels", arguments: [], answer: none });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCountingChannels("0"),
  });

  await channelMenu(page, "Événement").click();
  await entry(page, "Supprimer le canal").click();

  await expect(banner(page)).toContainText("Canal Événement supprimé");
  await expect(channelChoices(page)).toHaveCount(0);
  const menu = toolbarOf(page).getByRole("button", { name: "Autres actions", exact: true });
  await expect(menu).toBeFocused();
  await menu.click();
  await expect(entry(page, "Renommer le canal")).toHaveAttribute("aria-disabled", "true");
  await expect(entry(page, "Supprimer le canal")).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");
  await expect(menu).toBeFocused();
  await checkScreen(page);

  answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "channel", id: EVENEMENT.id }],
    answer: null,
  });
  answerCommand(page, { command: "listChannels", arguments: [], answer: only });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCountingChannels("1"),
  });
  answerTheChoice(page, EVENEMENT.id);
  await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(channelChoices(page)).toHaveText(["Événement"]);
  await expect(channelMenu(page, "Événement")).toBeFocused();

  answerCommand(page, { command: "listChannels", arguments: [], answer: none });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCountingChannels("0"),
  });
  await channelMenu(page, "Événement").click();
  await entry(page, "Supprimer le canal").click();
  await expect(banner(page)).toContainText("Canal Événement supprimé");
  await banner(page).getByRole("button", { name: "Fermer" }).focus();
  await page.keyboard.press("Enter");

  await expect(banner(page)).toHaveCount(0);
  await expect(menu).toBeFocused();
});

test("CPT-16.22: a channel chosen while its deletion is under way stays chosen once the core deleted the other", async ({
  page,
}) => {
  await openTheChannels(page, "chosen-meanwhile", EVENEMENT.id);
  const held = answerCommandOnceReleased(page, {
    command: "deleteChannel",
    arguments: [EVENEMENT.id],
    answer: null,
  });
  answerCommand(page, { command: "listChannels", arguments: [], answer: WITHOUT_EVENEMENT });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCountingChannels("3"),
  });
  const toMarche = answerTheChoice(page, MARCHE.id);
  answerTheChoice(page, SALON_DE_THE.id);
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [SALON_DE_THE.id, COUNTING_EVERY_PART],
    answer: NOTHING_SOLD,
  });

  await channelMenu(page, "Événement").click();
  await entry(page, "Supprimer le canal").click();
  await expect.poll(() => held.received.length).toBe(1);
  await channelChoice(page, "Salon de thé").click();
  await expect(channelChoice(page, "Salon de thé")).toHaveAttribute("aria-checked", "true");
  held.release();
  await held.handedBack();

  await expect(banner(page)).toContainText("Canal Événement supprimé");
  await expect(channelChoices(page)).toHaveText(["Salon de thé", "Commande", "Marché"]);
  await expect(channelChoice(page, "Salon de thé")).toHaveAttribute("aria-checked", "true");
  expect(toMarche).toHaveLength(0);
});

test("CPT-16.22: ⌘⌫ on Canaux deletes nothing while the focus is in a field, whose line it deletes", async ({
  page,
}) => {
  await openTheChannels(page, "in-a-field", EVENEMENT.id);
  answerCommand(page, { command: "deleteChannel", arguments: [EVENEMENT.id], answer: null });

  await mainOf(page).getByRole("textbox", { name: "Nom" }).focus();
  await chooseInTheMenu(page, "delete");
  await nextFrames(page);

  expect(commandsCalledBy(page)).not.toContain("delete_channel");
  await expect(channelChoice(page, "Événement")).toHaveAttribute("aria-checked", "true");
  await expect(banner(page)).toHaveCount(0);
});

test("CPT-16.22 AC5: Renommer le canal gives the focus to the field Nom of the channel shown", async ({
  page,
}) => {
  await openTheChannels(page, "rename", EVENEMENT.id);

  await channelMenu(page, "Événement").click();
  await entry(page, "Renommer le canal").click();

  const name = mainOf(page).getByRole("textbox", { name: "Nom" });
  await expect(name).toBeFocused();
  await expect(name).toHaveValue("Événement");
  await checkScreen(page);
});

/** Appareils as the core reads it, the sidebar counting its four appliances. */
async function openTheAppliances(page: Page, state: string): Promise<void> {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.Appliance, state });
}

test("CPT-16.22 AC4, CPT-39: the cooling cell, which no step uses, deleted from its inspector, leaves the table behind its banner and Annuler brings it back, selected; Four ventilé, which steps use, opens the sheet that names its recipes, nothing written", async ({
  page,
}) => {
  await openTheAppliances(page, "deleted");
  const deleted = answerCommand(page, {
    command: "deleteAppliance",
    arguments: [CHILLER.id],
    answer: null,
  });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: WITHOUT_THE_CHILLER,
  });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("3") });

  await applianceRow(page, CHILLER.name).click();
  await deleteTheAppliance(page).click();

  await expect(banner(page)).toContainText("Appareil Cellule de refroidissement supprimé");
  await expect(rowNames(page)).toHaveText([
    "Batteur mélangeur",
    "Four ventilé",
    "Plaque à induction",
  ]);
  await expect(mainOf(page).locator(".ui-toolbar")).toContainText(
    "3 appareils dont l'énergie se compte à l'étape",
  );
  await expect(sidebarEntry(page, "Appareils")).toHaveText("Appareils3");
  await expect(applianceRow(page, "Batteur mélangeur")).toHaveAttribute("aria-current", "true");
  expect(deleted).toHaveLength(1);
  await checkScreen(page);

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "appliance", id: CHILLER.id }],
    answer: null,
  });
  answerCommand(page, { command: "readAppliancesPage", arguments: [], answer: THE_APPLIANCES });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("4") });
  await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(rowNames(page)).toHaveText(APPLIANCES.map(({ appliance }) => appliance.name));
  await expect(applianceRow(page, CHILLER.name)).toHaveAttribute("aria-current", "true");
  await expect(applianceRow(page, CHILLER.name)).toBeFocused();
  expect(undone).toHaveLength(1);

  const refused = failCommand(page, {
    command: "deleteAppliance",
    arguments: [OVEN.id],
    refusal: { kind: "appliance_in_use", message: MESSAGE, data: OVEN_IN_USE },
  });
  await applianceRow(page, OVEN.name).click();
  await deleteTheAppliance(page).click();

  const sheet = sheetOf(page);
  await expect(sheet.getByRole("heading", { level: 2 })).toHaveText(
    "Four ventilé ne peut pas être supprimé",
  );
  await expect(sheet).toContainText(
    "Ces 5 recettes l'utilisent dans leurs étapes. Retire-le de leurs étapes d'abord.",
  );
  await expect(sheet.getByRole("link")).toHaveText(OVEN_IN_USE.recipes.map(({ name }) => name));
  await expect(sheet.getByRole("link").first()).toHaveAttribute(
    "href",
    "/recettes/00000000-0000-4000-8000-0000000016b1",
  );
  await checkScreen(page);
  await sheet.getByRole("button", { name: "OK" }).click();

  await expect(sheetOf(page)).toHaveCount(0);
  await expect(rowNames(page)).toHaveText(APPLIANCES.map(({ appliance }) => appliance.name));
  await expect(deleteTheAppliance(page)).toBeFocused();
  await expect(banner(page)).toHaveCount(0);
  expect(refused).toHaveLength(1);
});

test("CPT-16.22, CPT-39: ⌘⌫ deletes the appliance selected, once while the core has not answered, and nothing while a field has the focus", async ({
  page,
}) => {
  await openTheAppliances(page, "deleted-by-the-keys");
  const held = answerCommandOnceReleased(page, {
    command: "deleteAppliance",
    arguments: [CHILLER.id],
    answer: null,
  });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: WITHOUT_THE_CHILLER,
  });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("3") });

  await applianceRow(page, CHILLER.name).click();
  await page
    .getByRole("region", { name: "Appareil" })
    .getByRole("textbox", { name: "Nom" })
    .focus();
  await chooseInTheMenu(page, "delete");
  await nextFrames(page);
  expect(held.received).toHaveLength(0);
  expect(commandsCalledBy(page)).not.toContain("delete_appliance");
  await applianceRow(page, CHILLER.name).focus();
  await chooseInTheMenu(page, "delete");
  await expect.poll(() => held.received.length).toBe(1);
  await chooseInTheMenu(page, "delete");
  await deleteTheAppliance(page).click();
  held.release();
  await held.handedBack();

  await expect(banner(page)).toContainText("Appareil Cellule de refroidissement supprimé");
  await expect(rowNames(page)).toHaveCount(3);
  expect(held.received).toHaveLength(1);
});

test("CPT-16.22: a deletion of an appliance the core does not answer is said under the table, and the appliance stays", async ({
  page,
}) => {
  await openTheAppliances(page, "not-deleted");
  failToReachCommand(page, { command: "deleteAppliance", arguments: [CHILLER.id] });

  await applianceRow(page, CHILLER.name).click();
  await deleteTheAppliance(page).click();

  await expect(mainOf(page).locator(".ui-content").getByRole("alert")).toHaveText(
    "L'appareil Cellule de refroidissement n'a pas été supprimé. Comptoir ne répond pas. Réessaie dans un instant.",
  );
  await expect(rowNames(page)).toHaveText(APPLIANCES.map(({ appliance }) => appliance.name));
  await checkScreen(page);

  // Another write done reads the screen again, which takes what was said away.
  const laminoir = applianceOf("00000000-0000-4000-8000-0000000016c1", "Laminoir", "0,75", "40");
  answerCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "Laminoir", power: "0,75", utilisation: "40 %" }],
    answer: laminoir,
  });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: { ...THE_APPLIANCES, appliances: [...APPLIANCES] },
  });
  await mainOf(page).getByRole("button", { name: "Nouvel appareil" }).click();
  const form = page.getByRole("region", { name: "Appareil" }).getByRole("form", {
    name: "Nouvel appareil",
  });
  await form.getByRole("textbox", { name: "Nom" }).fill("Laminoir");
  await form.getByRole("textbox", { name: "Puissance" }).fill("0,75");
  await form.getByRole("textbox", { name: "Utilisation" }).fill("40 %");
  await form.getByRole("button", { name: "Ajouter l'appareil" }).click();
  await expect(mainOf(page).locator(".ui-content").getByRole("alert")).toHaveCount(0);
});
