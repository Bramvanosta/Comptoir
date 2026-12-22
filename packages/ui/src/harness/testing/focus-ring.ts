import { expect as base, type Locator, type Page } from "@playwright/test";

// What a ring needs to be seen: the two pixels the mockup draws, and the contrast WCAG asks of
// the parts of a control against what is beside them (1.4.11).
const THINNEST_RING_IN_PIXELS = 2;
const LOWEST_CONTRAST = 3;

type Colour = { readonly red: number; readonly green: number; readonly blue: number };

type Outline = {
  readonly style: string;
  readonly width: string;
  readonly colour: string;
  /** The colour drawn where the ring is: behind the control, or the control's own for a ring inside it. */
  readonly behind: string;
};

const OPAQUE_COLOUR = /^rgb\((\d+), (\d+), (\d+)\)$/u;

function colourOf(computed: string): Colour {
  const [, red, green, blue] = OPAQUE_COLOUR.exec(computed) ?? [];
  if (red === undefined || green === undefined || blue === undefined) {
    throw new Error(
      `A contrast is judged on opaque colours, such as rgb(58, 31, 61), not on ${computed}.`,
    );
  }
  return { red: Number(red), green: Number(green), blue: Number(blue) };
}

// The relative luminance and the contrast ratio of WCAG 2.
function luminanceOf({ red, green, blue }: Colour): number {
  const [r = 0, g = 0, b = 0] = [red, green, blue].map((channel) => {
    const share = channel / 255;
    return share <= 0.04045 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrastBetween(one: Colour, other: Colour): number {
  const [darker = 0, lighter = 0] = [luminanceOf(one), luminanceOf(other)].sort((a, b) => a - b);
  return (lighter + 0.05) / (darker + 0.05);
}

// What a page is drawn on when nothing of it has a background.
const PAGE_WITHOUT_BACKGROUND: Colour = { red: 255, green: 255, blue: 255 };
const ANY_COLOUR = /^rgba?\((\d+), (\d+), (\d+)(?:, ([\d.]+))?\)$/u;

type Layer = Colour & { readonly alpha: number };

function layerOf(computed: string): Layer {
  const [, red, green, blue, alpha] = ANY_COLOUR.exec(computed) ?? [];
  if (red === undefined || green === undefined || blue === undefined) {
    throw new Error(`${computed} is not a colour the focus ring can be judged on.`);
  }
  return {
    red: Number(red),
    green: Number(green),
    blue: Number(blue),
    alpha: alpha === undefined ? 1 : Number(alpha),
  };
}

/**
 * What is drawn behind the element and in it: its background, or the first one under it, a
 * translucent background laid over what is under it as the page draws it.
 */
async function backgroundOf(element: Locator): Promise<string> {
  const backgrounds = await element.evaluate((node) => {
    const found: string[] = [];
    for (let around: Element | null = node; around !== null; around = around.parentElement) {
      found.push(getComputedStyle(around).backgroundColor);
    }
    return found;
  });
  const layers: Layer[] = [];
  for (const background of backgrounds.map(layerOf)) {
    layers.push(background);
    if (background.alpha === 1) {
      break;
    }
  }
  const drawn = layers.reduceRight<Colour>(
    (under, { alpha, ...over }) => ({
      red: Math.round(over.red * alpha + under.red * (1 - alpha)),
      green: Math.round(over.green * alpha + under.green * (1 - alpha)),
      blue: Math.round(over.blue * alpha + under.blue * (1 - alpha)),
    }),
    PAGE_WITHOUT_BACKGROUND,
  );
  return `rgb(${drawn.red}, ${drawn.green}, ${drawn.blue})`;
}

async function outlineOf(control: Locator): Promise<Outline> {
  const { style, width, colour, isInside } = await control.evaluate((element) => {
    const { outlineStyle, outlineWidth, outlineColor, outlineOffset } = getComputedStyle(element);
    return {
      style: outlineStyle,
      width: outlineWidth,
      colour: outlineColor,
      isInside: Number.parseFloat(outlineOffset) < 0,
    };
  });
  // A ring drawn inside the control is seen against the control itself.
  const behind = await backgroundOf(isInside ? control : control.locator(".."));
  return { style, width, colour, behind };
}

/** `expect` with what the component tests assert of a control. */
export const expect = base.extend({
  /**
   * Passes when the control draws a ring that a person sees, around itself or inside its edge: an
   * outline of two pixels at least, whose colour stands out from what it is drawn on.
   */
  async toShowAFocusRing(control: Locator) {
    const outline = await outlineOf(control);
    const isDrawn =
      outline.style !== "none" && Number.parseFloat(outline.width) >= THINNEST_RING_IN_PIXELS;
    const contrast = isDrawn
      ? contrastBetween(colourOf(outline.colour), colourOf(outline.behind))
      : 0;
    const drawn = isDrawn
      ? `an outline of ${outline.width} in ${outline.colour} on ${outline.behind}, a contrast of ${contrast.toFixed(2)}`
      : `no outline of ${THINNEST_RING_IN_PIXELS}px or more (${outline.style}, ${outline.width})`;
    return {
      pass: contrast >= LOWEST_CONTRAST,
      message: () =>
        `The control draws ${drawn}; a focus ring is an outline of ${THINNEST_RING_IN_PIXELS}px at least with a contrast of ${LOWEST_CONTRAST} at least.`,
    };
  },
  /**
   * Passes when a row of a table draws its ring inside its cells, which no box around the table
   * clips: each cell an inset shadow of two pixels at least on its top and its bottom, the first
   * on its start and the last on its end, in a colour that stands out from the cells.
   */
  async toShowARingInsideTheRow(row: Locator) {
    const cells = await row.locator(":scope > td").evaluateAll((tds) =>
      tds.map((td) => {
        const sides = { top: 0, bottom: 0, start: 0, end: 0 };
        const colours: string[] = [];
        const shadows = getComputedStyle(td).boxShadow;
        for (const [, colour = "", x = "0", y = "0"] of shadows.matchAll(
          /(rgba?\([^)]*\)) (-?[\d.]+)px (-?[\d.]+)px 0px(?: 0px)? inset/gu,
        )) {
          const [across, down] = [Number.parseFloat(x), Number.parseFloat(y)];
          colours.push(colour);
          sides.start = Math.max(sides.start, across);
          sides.end = Math.max(sides.end, -across);
          sides.top = Math.max(sides.top, down);
          sides.bottom = Math.max(sides.bottom, -down);
        }
        return { sides, colour: colours[0] ?? "" };
      }),
    );
    const behind = await backgroundOf(row.locator(":scope > td").first());
    const first = cells[0];
    const last = cells.at(-1);
    const isWhole =
      first !== undefined &&
      last !== undefined &&
      first.sides.start >= THINNEST_RING_IN_PIXELS &&
      last.sides.end >= THINNEST_RING_IN_PIXELS &&
      cells.every(
        ({ sides }) =>
          sides.top >= THINNEST_RING_IN_PIXELS && sides.bottom >= THINNEST_RING_IN_PIXELS,
      );
    const contrast =
      isWhole && first !== undefined
        ? contrastBetween(colourOf(first.colour), colourOf(behind))
        : 0;
    return {
      pass: contrast >= LOWEST_CONTRAST,
      message: () =>
        `The cells of the row draw ${JSON.stringify(cells)} on ${behind}, a contrast of ${contrast.toFixed(2)}; a ring inside a row is an inset shadow of ${THINNEST_RING_IN_PIXELS}px at least on each of its sides with a contrast of ${LOWEST_CONTRAST} at least.`,
    };
  },
  /**
   * Passes when the border of the control, where a person looks for it, stands out from the
   * surface it closes and from what is drawn around it.
   */
  async toShowItsEdge(control: Locator) {
    const border = await control.evaluate((element) => getComputedStyle(element).borderTopColor);
    const sides = [await backgroundOf(control), await backgroundOf(control.locator(".."))];
    const contrasts = sides.map((side) => contrastBetween(colourOf(border), colourOf(side)));
    const lowest = Math.min(...contrasts);
    return {
      pass: lowest >= LOWEST_CONTRAST,
      message: () =>
        `The border ${border} of the control has a contrast of ${contrasts.map((contrast) => contrast.toFixed(2)).join(" and ")} with ${sides.join(" and ")}, inside and around it; an edge needs ${LOWEST_CONTRAST} at least.`,
    };
  },
});

/** Reaches the control with Tab, from a page nothing is focused in, and sees its ring appear. */
export async function reachWithTab(page: Page, control: Locator): Promise<void> {
  await expect(control).not.toShowAFocusRing();
  await page.keyboard.press("Tab");
  await expect(control).toBeFocused();
  await expect(control).toShowAFocusRing();
}
