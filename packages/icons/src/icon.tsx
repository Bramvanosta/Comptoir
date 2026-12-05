import { createElement, type ReactElement } from "react";
import { CATALOGUE_ENTRIES, ICONS } from "./icons.ts";

/** The key of an icon the package draws, of the catalogue or of the interface. */
export type IconName = keyof typeof ICONS;

const NAMES: ReadonlySet<string> = new Set(Object.keys(ICONS));

/**
 * Whether a key read from elsewhere, the API or a file, is that of an icon the package draws: a
 * category or a recipe keeps its icon as a text.
 */
export function isIconName(key: string): key is IconName {
  return NAMES.has(key);
}

/** An entry of the catalogue: an icon in one of its nine groups. */
export type CatalogueEntry = (typeof CATALOGUE_ENTRIES)[number];

/** The catalogue a recipe or an article takes its icon from, group by group, in its order. */
export const CATALOGUE: readonly CatalogueEntry[] = CATALOGUE_ENTRIES;

const MOTIONS: ReadonlyMap<string, string> = new Map(
  CATALOGUE_ENTRIES.map((entry) => [entry.key, entry.motion]),
);

/** The stroke of every icon, on its grid of 24 points. */
export const ICON_STROKE = 1.75;

export type IconProps = {
  readonly name: IconName;
  /** The class of the element that holds the icon gives it its size. */
  readonly className?: string;
  /**
   * What the icon says when nothing beside it says it: without one, it is hidden from assistive
   * technology, and what holds it says what it means.
   */
  readonly label?: string;
};

/**
 * An icon, drawn on its grid of 24 points at a stroke of 1.75 in the colour of its text. An icon of
 * the catalogue carries its motion (`data-motion`), which motions.css plays when what holds it is
 * hovered.
 */
export function Icon({ name, className, label }: IconProps): ReactElement {
  const drawing = {
    xmlns: "http://www.w3.org/2000/svg",
    viewBox: "0 0 24 24",
    width: "24",
    height: "24",
    fill: "none",
    stroke: "currentColor",
    strokeWidth: ICON_STROKE,
    strokeLinecap: "round",
    strokeLinejoin: "round",
    className: className === undefined ? "icon" : `icon ${className}`,
    "data-icon": name,
    "data-motion": MOTIONS.get(name),
  } as const;
  // The parts of an icon never move among themselves: their place is their key.
  const parts = ICONS[name].map(([tag, attributes], index) =>
    createElement(tag, { ...attributes, key: index }),
  );
  return label === undefined ? (
    <svg {...drawing} aria-hidden>
      {parts}
    </svg>
  ) : (
    <svg {...drawing} role="img" aria-label={label}>
      <title>{label}</title>
      {parts}
    </svg>
  );
}
