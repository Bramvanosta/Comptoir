import { expect } from "./testing/focus-ring.ts";
import { openView, test } from "./testing/gallery.ts";

test("CPT-05.3: a view the policy of the page refuses something fails the test that opens it, naming the directive and the blocked source", async ({
  page,
}) => {
  const failure = await openView(page, {
    component: "fixture",
    state: "planted-inline-style",
  }).then(
    () => "The view passed the check.",
    (error: unknown) => (error instanceof Error ? error.message : String(error)),
  );

  expect(failure).toBe(
    [
      "The view fixture-planted-inline-style breaks the Content-Security-Policy of the page.",
      "style-src-attr: inline",
    ].join("\n"),
  );
});
