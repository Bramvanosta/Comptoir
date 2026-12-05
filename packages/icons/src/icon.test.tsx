import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import catalogueData from "./catalogue.json" with { type: "json" };
import { CATALOGUE, Icon, type IconName, isIconName } from "./icon.tsx";
import { ICONS } from "./icons.ts";

const NAMES = Object.keys(ICONS).filter((name): name is IconName => name in ICONS);

describe("CPT-25.2 AC1: an icon", () => {
  it.each(NAMES)("draws %s on its grid at a stroke of 1.75 in the colour of its text", (name) => {
    const markup = renderToStaticMarkup(<Icon name={name} />);

    expect(markup).toMatch(/^<svg [^>]*viewBox="0 0 24 24"/u);
    expect(markup).toContain('stroke="currentColor"');
    expect(markup).toContain('stroke-width="1.75"');
    expect(markup).toContain('fill="none"');
    expect(markup.match(/<(?:path|circle|rect|line|polyline|polygon|ellipse)\b/gu)).toHaveLength(
      ICONS[name].length,
    );
  });

  it("is hidden from assistive technology without a label, and an image of that name with one", () => {
    expect(renderToStaticMarkup(<Icon name="wheat" />)).toContain('aria-hidden="true"');
    const named = renderToStaticMarkup(<Icon name="wheat" label="Ingrédient" />);
    expect(named).toContain('role="img"');
    expect(named).toContain('aria-label="Ingrédient"');
    expect(named).not.toContain("aria-hidden");
  });

  it("carries the motion of the catalogue on its parts, and an interface icon none", () => {
    const beater = renderToStaticMarkup(<Icon name="batteur" />);
    expect(beater).toContain('data-motion="own"');
    expect(beater).toContain('class="icon-m-buzz"');
    expect(beater).toContain('class="icon-m-beat"');
    expect(renderToStaticMarkup(<Icon name="trash-2" />)).not.toContain("data-motion");
  });

  it("knows a key read as a text when the package draws it", () => {
    expect(isIconName("tartelette")).toBe(true);
    expect(isIconName("layers")).toBe(true);
    expect(isIconName("Tartelette")).toBe(false);
    expect(isIconName("toString")).toBe(false);
  });

  it("refuses an unknown key by its types", () => {
    // @ts-expect-error: no icon has this key.
    const unknown = <Icon name="tartelettes" />;
    expect(unknown).toBeDefined();
  });
});

describe("the catalogue", () => {
  it("holds 171 icons in nine groups, each drawn, as catalogue.json writes it", () => {
    expect(new Set(CATALOGUE.map((entry) => entry.key)).size).toBe(171);
    expect(new Set(CATALOGUE.map((entry) => entry.group)).size).toBe(9);
    expect(CATALOGUE.every((entry) => entry.key in ICONS)).toBe(true);
    expect(catalogueData).toEqual(CATALOGUE);
  });
});
