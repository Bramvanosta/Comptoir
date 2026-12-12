import {
  BadgeColour,
  hueOfIcon,
  iconOfKey,
  RateTone,
  TextCell,
  TruckIcon,
  WheatIcon,
} from "@comptoir/ui";
import type { ReactNode } from "react";
import type { Tone, Toned } from "../api/bindings.ts";

// What the screens of the supplier report draw alike (CPT-15.3, CPT-15.12): the badges of a
// supplier and of an article, and the figures and texts of the core in their tone.

/** The badge of a supplier, the truck of its type. */
export const SUPPLIER_BADGE = { colour: BadgeColour.TypeFournisseur, icon: TruckIcon } as const;

/** The badge of an article of the report: its own icon in the hue the catalogue gives it. */
export const badgeOf = (icon: string) => ({
  colour: hueOfIcon(icon, BadgeColour.TypeIngredient),
  icon: iconOfKey(icon, WheatIcon),
});

/** The tone of a figure, as the core gives it: a fall in the good tone. */
export const RATE_TONE_OF: Readonly<Record<Tone, RateTone>> = {
  plain: RateTone.Plain,
  good: RateTone.Good,
  bad: RateTone.Bad,
  muted: RateTone.Plain,
};

/** A text of the core in its cell, muted when the core says nothing is there. */
export const textOf = ({ shown, tone }: Toned): ReactNode => (
  <TextCell text={shown} isMuted={tone === "muted"} />
);
