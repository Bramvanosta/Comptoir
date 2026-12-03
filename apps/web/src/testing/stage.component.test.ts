import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { widthOfPng } from "@comptoir/browser-testing";
import { NOT_ANSWERED, NOT_ANSWERED_MESSAGE } from "../api/desktop-client.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  callsHandedBackTo,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "./command-answers.ts";
import { FIXTURE_SUPPLIER } from "./stage/fixture-paths.ts";
import {
  checkScreen,
  expect,
  keepScreen,
  openScreen,
  SCREENSHOTS_FOLDER,
  Screen,
  test,
} from "./stage.ts";

// Examples of what the core answers its command `about`, and of a refusal of the database.
const ABOUT = { version: "1.4.0", station: "01936f3e-8a4b-7c2d-9e1f-0a1b2c3d4e5f" };
const ABOUT_SHOWN = `Version ${ABOUT.version}, poste ${ABOUT.station}`;
const REFUSAL = { kind: "database", message: "An example of a message." } as const;

/** What a check answers a screen: the message of its refusal, or that it let the screen pass. */
function refusalOf(checked: Promise<void>): Promise<string> {
  // The message is compared as a text: a difference then prints the two texts, never the stack of
  // the failure that was caught.
  return checked.then(
    () => "The screen passed the check.",
    (error: unknown) => (error instanceof Error ? error.message : String(error)),
  );
}

test("a screen that breaks an accessibility rule fails the test that opens it, naming the rule and the element", async ({
  page,
}) => {
  const failure = await refusalOf(
    openScreen(page, { screen: Screen.PlantedViolation, state: "planted-violation" }),
  );

  expect(failure).toBe(
    [
      "The screen fixture-planted-violation breaks accessibility rules.",
      "button-name: Buttons must have discernible text",
      "  #planted-violation",
    ].join("\n"),
  );
});

test("a screen the policy of the page refuses something fails the test that opens it, naming the directive and the blocked source", async ({
  page,
}) => {
  const failure = await refusalOf(
    openScreen(page, { screen: Screen.PlantedInlineStyle, state: "planted-inline-style" }),
  );

  expect(failure).toBe(
    [
      "The screen fixture-planted-inline-style breaks the Content-Security-Policy of the page.",
      "style-src-attr: inline",
    ].join("\n"),
  );
});

test("a screen that is kept is written as a file at the width of a computer and at the width of a phone", async ({
  page,
}) => {
  answerCommand(page, { command: "about", arguments: [], answer: ABOUT });
  await openScreen(page, { screen: Screen.CommandCalled, state: "kept" });
  await expect(page.getByText(ABOUT_SHOWN)).toBeVisible();

  await keepScreen(page);

  for (const width of [1280, 390]) {
    const file = `fixture-kept-light-${width}.png`;
    const screenshot = await readFile(join(SCREENSHOTS_FOLDER, file));
    expect(widthOfPng(screenshot), file).toBe(width);
  }
});

test("CPT-05.6 AC1: a screen shows what the test answered to its command", async ({ page }) => {
  const received = answerCommand(page, { command: "about", arguments: [], answer: ABOUT });

  await openScreen(page, { screen: Screen.CommandCalled, state: "answered" });

  await expect(page.getByText(ABOUT_SHOWN)).toBeVisible();
  expect(received).toEqual([[]]);
});

test("CPT-05.6 AC1: of two answers given to a command, the last one given answers it", async ({
  page,
}) => {
  answerCommand(page, { command: "about", arguments: [], answer: { ...ABOUT, version: "1.3.0" } });
  answerCommand(page, { command: "about", arguments: [], answer: ABOUT });

  await openScreen(page, {
    screen: Screen.CommandCalled,
    state: "answered-last",
  });

  await expect(page.getByText(ABOUT_SHOWN)).toBeVisible();
});

test("CPT-06.18: a call whose arguments differ from those answered only by the order of their keys is answered", async ({
  page,
}) => {
  // The fixture sends the name of the supplier before its note; the answer is given the note first.
  const received = answerCommand(page, {
    command: "createSupplier",
    arguments: [{ note: FIXTURE_SUPPLIER.note, name: FIXTURE_SUPPLIER.name }],
    answer: { ...FIXTURE_SUPPLIER, id: "00000000-0000-4000-8000-0000000007f8" },
  });

  await openScreen(page, {
    screen: Screen.CommandWithArguments,
    state: "keys",
  });

  await expect(page.getByText(`Créé : ${FIXTURE_SUPPLIER.name}`)).toBeVisible();
  expect(received).toHaveLength(1);
});

test("CPT-06.18: a call the test makes meet no answer is refused as a call not answered, and passes the check", async ({
  page,
}) => {
  const received = failToReachCommand(page, {
    command: "createSupplier",
    arguments: [{ name: FIXTURE_SUPPLIER.name, note: FIXTURE_SUPPLIER.note }],
  });

  await openScreen(page, {
    screen: Screen.CommandWithArguments,
    state: "not-reached",
  });

  await expect(page.getByText(`${NOT_ANSWERED}: ${NOT_ANSWERED_MESSAGE}`)).toBeVisible();
  expect(received).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-06.19: the commands a screen called are kept in their order by their name in the core, each one counted as handed back on its own, a refusal included", async ({
  page,
}) => {
  const held = answerCommandOnceReleased(page, { command: "about", arguments: [], answer: ABOUT });
  failCommand(page, { command: "listSuppliers", arguments: [], refusal: REFUSAL });
  await openScreen(page, {
    screen: Screen.CommandsInTurn,
    state: "in-turn",
    showsNothingYet: true,
  });

  // The refusal is handed back while both calls of `about` are held.
  await expect.poll(() => callsHandedBackTo(page, "list_suppliers")).toBe(1);
  await expect(page.getByRole("listitem").nth(2)).toHaveText(`${REFUSAL.kind}: ${REFUSAL.message}`);
  await expect.poll(() => held.received.length).toBe(2);
  expect(commandsCalledBy(page)).toEqual(["about", "about", "list_suppliers"]);
  expect(await callsHandedBackTo(page, "about")).toBe(0);

  held.release();
  await held.handedBack();

  await expect.poll(() => callsHandedBackTo(page, "about")).toBe(2);
  expect(await callsHandedBackTo(page, "list_suppliers")).toBe(1);
  await expect(page.getByRole("listitem")).toHaveText([
    `Version ${ABOUT.version}`,
    `Version ${ABOUT.version}`,
    `${REFUSAL.kind}: ${REFUSAL.message}`,
  ]);
  await checkScreen(page);
});

test("CPT-05.6 AC1: a screen receives the refusal the test answered as the typed failure of its kind, with its message", async ({
  page,
}) => {
  failCommand(page, { command: "about", arguments: [], refusal: REFUSAL });

  await openScreen(page, { screen: Screen.CommandCalled, state: "refused" });

  await expect(page.getByText(`${REFUSAL.kind}: ${REFUSAL.message}`)).toBeVisible();
});

test("CPT-05.6 AC2: a screen that calls a command where the test gave no answer fails the test that opens it, naming the command", async ({
  page,
}) => {
  const failure = await refusalOf(
    openScreen(page, {
      screen: Screen.CommandCalled,
      state: "unanswered-command",
    }),
  );

  expect(failure).toBe(
    [
      "The screen fixture-unanswered-command calls a command of the core where the test gave no answer.",
      "about",
    ].join("\n"),
  );
  // The command is refused in the page as Tauri refuses one, a call the core did not answer.
  await expect(page.getByText(`${NOT_ANSWERED}: ${NOT_ANSWERED_MESSAGE}`)).toBeVisible();
});

test("CPT-05.6 AC2: a command called after the last check of a test, where the test gave no answer, fails the test at its end", async ({
  page,
}) => {
  // Expected to fail, and by its end alone: the screen is checked by nothing before it ends.
  test.fail();
  await openScreen(page, {
    screen: Screen.CommandCalled,
    state: "command-left-unanswered",
    showsNothingYet: true,
  });

  // Waits for the screen to show what its command met, and asserts nothing that could fail the
  // test before its end does.
  await page
    .getByRole("paragraph")
    .waitFor()
    .catch(() => undefined);
});

test("CPT-05.6 AC4: a screen whose command is held shows nothing of it until the test releases the answer, then passes its check", async ({
  page,
}) => {
  const held = answerCommandOnceReleased(page, { command: "about", arguments: [], answer: ABOUT });
  await openScreen(page, {
    screen: Screen.CommandCalled,
    state: "held",
    showsNothingYet: true,
  });
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect.poll(() => held.received.length).toBe(1);
  await expect(page.getByText(ABOUT_SHOWN)).toHaveCount(0);

  held.release();

  await expect(page.getByText(ABOUT_SHOWN)).toBeVisible();
  await checkScreen(page);
});
