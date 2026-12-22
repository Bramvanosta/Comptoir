import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

/** Each badge of a view: how its display is computed and how far its icon sits from its centre. */
function offsetsOfTheIcons(badges: Element[]): readonly {
  readonly display: string;
  readonly across: number;
  readonly down: number;
}[] {
  return badges.map((badge) => {
    const square = badge.getBoundingClientRect();
    const icon = badge.querySelector("svg")?.getBoundingClientRect() ?? square;
    return {
      display: getComputedStyle(badge).display,
      across: Math.abs(icon.left + icon.width / 2 - (square.left + square.width / 2)),
      down: Math.abs(icon.top + icon.height / 2 - (square.top + square.height / 2)),
    };
  });
}

test("CPT-46: a badge of every side holds its icon in its centre, by the centring of a flex container that the WebKit of High Sierra applies", async ({
  page,
}) => {
  const shown = await openView(page, { component: "badge", state: "sizes" });

  const offsets = await shown.locator(".ui-badge").evaluateAll(offsetsOfTheIcons);

  expect(offsets).toHaveLength(7);
  for (const offset of offsets) {
    // `place-items` in a grid leaves the icon at the start of its row on Safari 11.1. A badge in a
    // row of a flex container, as in this view, is blockified: `flex` rather than `inline-flex`.
    expect(offset.display).toMatch(/^(?:inline-)?flex$/u);
    expect(offset.across).toBeLessThanOrEqual(0.5);
    expect(offset.down).toBeLessThanOrEqual(0.5);
  }
});
