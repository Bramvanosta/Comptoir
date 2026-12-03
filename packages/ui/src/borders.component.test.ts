import { expect } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";

// The controls drawn by their border on the surface: an input, a select and a secondary button.
for (const [view, role] of [
  [{ component: "field", state: "rest" }, "textbox"],
  [{ component: "select", state: "rest" }, "combobox"],
  [{ component: "button", state: "secondary" }, "button"],
] as const) {
  test(`Q-905: the border of the ${view.component} stands out at 3 to 1 from its surface and from the page`, async ({
    page,
  }) => {
    const shown = await openView(page, view);

    await expect(shown.getByRole(role)).toShowItsEdge();
  });
}
