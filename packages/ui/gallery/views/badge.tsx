import { BADGE_HUES, Badge, BadgeColour, BadgeSize, type Icon, iconOf } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const BADGE = {
  component: "badge",
  isFixture: false,
  interaction: Interaction.None,
  holdsNoControl: true,
} as const;

/** An icon of the catalogue for each hue, as a screen would give them: an example. */
const EXAMPLE_ICONS: Readonly<Record<BadgeColour, Icon>> = {
  amber: iconOf("cookie"),
  gold: iconOf("tartelette"),
  copper: iconOf("chou"),
  rose: iconOf("macaron"),
  lavender: iconOf("layers"),
  green: iconOf("wheat"),
  blue: iconOf("package"),
  slate: iconOf("truck"),
  grey: iconOf("user"),
  signal: iconOf("triangle-alert"),
  red: iconOf("trash-2"),
};

const Tartelette = iconOf("tartelette");

export const BADGE_VIEWS: readonly View[] = [
  {
    // Every side a badge takes, from a chip to a tile.
    ...BADGE,
    state: "sizes",
    render: () => (
      <div className="row">
        {Object.values(BadgeSize).map((size) => (
          <Badge key={size} colour={BadgeColour.Gold} icon={Tartelette} size={size} />
        ))}
      </div>
    ),
  },
  {
    // Every hue of the palette, each with an icon of the example.
    ...BADGE,
    state: "palette",
    render: () => (
      <div className="row">
        {BADGE_HUES.map((hue) => (
          <Badge key={hue} colour={hue} icon={EXAMPLE_ICONS[hue]} />
        ))}
      </div>
    ),
  },
];
