import { expect } from "./testing/focus-ring.ts";
import { openView, test } from "./testing/gallery.ts";

test("CPT-05.3 AC3: a view that breaks an accessibility rule fails the test that opens it, naming the rule and the element", async ({
  page,
}) => {
  // The message is compared as a text: a difference then prints the two texts, never the stack of
  // the failure that was caught. Compared whole, it also shows that the page around a view breaks
  // no rule of its own.
  const failure = await openView(page, { component: "fixture", state: "planted-violation" }).then(
    () => "The view passed the check.",
    (error: unknown) => (error instanceof Error ? error.message : String(error)),
  );

  expect(failure).toBe(
    [
      "The view fixture-planted-violation breaks accessibility rules.",
      "button-name: Buttons must have discernible text",
      "  #planted-violation",
    ].join("\n"),
  );
});
