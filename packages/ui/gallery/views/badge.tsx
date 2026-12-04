import { Badge, BadgeColour, BadgeSize, type Icon, iconOf } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const BotIcon = iconOf("bot");
const CakeSliceIcon = iconOf("cake-slice");
const CitrusIcon = iconOf("citrus");
const CookieIcon = iconOf("cookie");
const DessertIcon = iconOf("dessert");
const LayersIcon = iconOf("layers");
const PackageIcon = iconOf("package");
const ShoppingBasketIcon = iconOf("shopping-basket");
const TriangleAlertIcon = iconOf("triangle-alert");
const UserIcon = iconOf("user");
const WheatIcon = iconOf("wheat");

const BADGE = {
  component: "badge",
  isFixture: false,
  interaction: Interaction.None,
  holdsNoControl: true,
} as const;

/** An icon for each colour of the palette, as a screen would give them: an example. */
const EXAMPLE_ICONS: Readonly<Record<BadgeColour, Icon>> = {
  [BadgeColour.CatAmber]: CookieIcon,
  [BadgeColour.CatGold]: CitrusIcon,
  [BadgeColour.CatCopper]: DessertIcon,
  [BadgeColour.CatRose]: CakeSliceIcon,
  [BadgeColour.CatLavender]: LayersIcon,
  [BadgeColour.TypeIngredient]: WheatIcon,
  [BadgeColour.TypeEmballage]: PackageIcon,
  [BadgeColour.TypeRevendu]: ShoppingBasketIcon,
  [BadgeColour.TypeFournisseur]: UserIcon,
  [BadgeColour.TypeAssistant]: BotIcon,
  [BadgeColour.Incomplete]: TriangleAlertIcon,
};

const tartes = (size: BadgeSize) => () => (
  <Badge colour={BadgeColour.CatGold} icon={CitrusIcon} size={size} />
);

export const BADGE_VIEWS: readonly View[] = [
  { ...BADGE, state: "small", render: tartes(BadgeSize.Small) },
  { ...BADGE, state: "medium", render: tartes(BadgeSize.Medium) },
  { ...BADGE, state: "large", render: tartes(BadgeSize.Large) },
  {
    // Every colour of the palette, each with an icon of the example.
    ...BADGE,
    state: "palette",
    render: () => (
      <div className="row">
        {Object.values(BadgeColour).map((colour) => (
          <Badge key={colour} colour={colour} icon={EXAMPLE_ICONS[colour]} />
        ))}
      </div>
    ),
  },
];
