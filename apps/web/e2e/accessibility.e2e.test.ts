import { expect, test } from "@playwright/test";
import { applicationAddress } from "./testing/application.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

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
      "At the width 1280:",
      "button-name: Buttons must have discernible text",
      "  #planted-violation",
      "At the width 390:",
      "button-name: Buttons must have discernible text",
      "  #planted-violation",
    ].join("\n"),
  );
});
