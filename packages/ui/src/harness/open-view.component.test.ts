import { expect } from "./testing/focus-ring.ts";
import { openView, test } from "./testing/gallery.ts";

test("CPT-05.3: a view the gallery does not have is refused at once, with the nearest names", async ({
  page,
}) => {
  const failure = await openView(page, { component: "buton", state: "primary" }).then(
    () => "The view was opened.",
    (error: unknown) => (error instanceof Error ? error.message : String(error)),
  );

  expect(failure).toBe(
    "The gallery has no view buton-primary. The nearest: button-primary, button-pressed, button-small.",
  );
  expect(page.url()).toBe("about:blank");
});
