import { BadgeColour, BotIcon, HistoryIcon, type Icon, UserIcon } from "@comptoir/ui";
import type { JournalActor } from "../api/bindings.ts";

/** The icon of an actor: the person at a station, an assistant, or the system. */
export const ICON_OF: Readonly<Record<JournalActor["kind"], Icon>> = {
  person: UserIcon,
  assistant: BotIcon,
  system: HistoryIcon,
};

/**
 * The hue of the badge of an actor on the line of a change or of a request, the one the core gives
 * each actor (CPT-25.11, P-20): the person of every station slate, an assistant blue, the system
 * grey.
 */
export const COLOUR_OF: Readonly<Record<JournalActor["kind"], BadgeColour>> = {
  person: BadgeColour.Slate,
  assistant: BadgeColour.Blue,
  system: BadgeColour.Grey,
};
