import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { widthOfPng } from "@comptoir/browser-testing";
import { expect, test } from "@playwright/test";
import { applicationAddress } from "./testing/application.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";
import { darkTokenColour, tokenColour } from "./testing/tokens.ts";

// A button without a name, which a person who does not see the page cannot tell from another.
const PLANTED_VIOLATION = '<button type="button" id="planted-violation"></button>';

test("CPT-03.1 AC3: a screen that breaks an accessibility rule fails naming the rule and the element", async ({
  page,
}) => {
  // The fixture is never served by the product: the browser gets the real page, with the headers
  // the server gives it, and one planted element. The real page
  // without it passes the same check in home.e2e.test.ts.
  await page.route(applicationAddress(), async (route) => {
    const served = await route.fetch();
    const html = await served.text();
    await route.fulfill({
      response: served,
      body: html.replace("</body>", `${PLANTED_VIOLATION}</body>`),
    });
  });
  await page.goto(applicationAddress());
  await expect(page.locator("#planted-violation")).toBeAttached();

  // The message is compared as a text: a difference then prints the two texts, never the stack of
  // the failure that was caught.
  const failure = await checkAndKeepScreen(page, {
    screen: "fixture",
    state: "planted-violation",
  }).then(
    () => "The screen passed the check.",
    (error: unknown) => (error instanceof Error ? error.message : String(error)),
  );

  expect(failure).toBe(
    [
      "The screen fixture-planted-violation breaks accessibility rules.",
      "In light, at the width 1280:",
      "button-name: Buttons must have discernible text",
      "  #planted-violation",
      "In dark, at the width 1280:",
      "button-name: Buttons must have discernible text",
      "  #planted-violation",
    ].join("\n"),
  );
});

test("CPT-25.26 AC1: a screen is checked and kept in the system's light and in its dark, each on its own ground", async ({
  page,
}) => {
  await page.goto(applicationAddress());
  await expect(page.getByRole("main")).toBeVisible();

  await checkAndKeepScreen(page, { screen: "fixture", state: "appearances" });

  const groundIn = async (colorScheme: "light" | "dark") => {
    await page.emulateMedia({ colorScheme });
    return page.evaluate(() => getComputedStyle(document.body).backgroundColor);
  };
  expect(await groundIn("light")).toBe(await tokenColour("--bg"));
  expect(await groundIn("dark")).toBe(await darkTokenColour("--bg"));
  for (const theme of ["light", "dark"]) {
    const file = `fixture-appearances-${theme}-1280.png`;
    const screenshot = await readFile(join(SCREENSHOTS_FOLDER, file));
    expect(widthOfPng(screenshot), file).toBe(1280);
  }
});
