import type { Locator } from "@playwright/test";
import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";
import { decodePng, differenceBetween, type Image } from "../harness/testing/png.ts";

const RGBA_CHANNELS = 4;
// Points left between the placeholder and the room kept for the shortcut, beyond its own width.
const SLACK = 2;
// A width the placeholder never fills, to draw it whole.
const WIDE = 600;

/** The columns of an image from `from` to `to`, every row kept. */
function columnsOf(image: Image, from: number, to: number): Image {
  const width = to - from;
  const rgba = new Uint8Array(width * image.height * RGBA_CHANNELS);
  for (let row = 0; row < image.height; row += 1) {
    const start = (row * image.width + from) * RGBA_CHANNELS;
    rgba.set(
      image.rgba.subarray(start, start + width * RGBA_CHANNELS),
      row * width * RGBA_CHANNELS,
    );
  }
  return { width, height: image.height, rgba };
}

/** Sets the width of the field around `input`, in points. */
async function widenTo(input: Locator, width: number): Promise<void> {
  await input.evaluate((element, points) => {
    const field = element.parentElement;
    if (field === null) {
      throw new Error("The search field has no element around its input.");
    }
    field.style.width = `${points}px`;
  }, width);
}

test("Recette 0.3.0-rc.1 CPT-4: an empty search field gives its placeholder the whole width between its glass and its shortcut, the button that clears it showing with a value only", async ({
  page,
}) => {
  const shown = await openView(page, { component: "search-field", state: "rest" });
  const input = shown.getByRole("searchbox", { name: "Chercher une recette" });
  // The narrowest field the placeholder fits in, as the browser draws its text, the paddings and
  // borders of the field added: a room kept for anything else would cut its end.
  const { text, start, end } = await input.evaluate((element: HTMLInputElement) => {
    const style = getComputedStyle(element);
    const context = document.createElement("canvas").getContext("2d");
    if (context === null) {
      throw new Error("The browser draws no text on a canvas.");
    }
    context.font = style.font;
    const around = (side: "Left" | "Right") =>
      Number.parseFloat(style[`padding${side}`]) + Number.parseFloat(style[`border${side}Width`]);
    return {
      text: context.measureText(element.placeholder).width,
      start: around("Left"),
      end: around("Right"),
    };
  });
  const fitting = Math.ceil(start + text + end) + SLACK;
  await widenTo(input, fitting);
  const fitted = decodePng(await input.screenshot());
  await widenTo(input, WIDE);
  const whole = decodePng(await input.screenshot());

  // From where the placeholder starts to where the room of the shortcut does, both draw the same.
  const pixelsPerPoint = fitted.width / fitting;
  const from = Math.floor(start * pixelsPerPoint);
  const to = fitted.width - Math.ceil(end * pixelsPerPoint);
  expect(differenceBetween(columnsOf(fitted, from, to), columnsOf(whole, from, to)).pixels).toBe(0);
});
