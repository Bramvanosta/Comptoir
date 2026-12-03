import BotIcon from "lucide-react/icons/bot";
import CakeSliceIcon from "lucide-react/icons/cake-slice";
import CitrusIcon from "lucide-react/icons/citrus";
import CookieIcon from "lucide-react/icons/cookie";
import DessertIcon from "lucide-react/icons/dessert";
import LayersIcon from "lucide-react/icons/layers";
import PackageIcon from "lucide-react/icons/package";
import ShoppingBasketIcon from "lucide-react/icons/shopping-basket";
import TriangleAlertIcon from "lucide-react/icons/triangle-alert";
import UserIcon from "lucide-react/icons/user";
import WheatIcon from "lucide-react/icons/wheat";
import { Badge, BadgeColour, BadgeSize, type Icon } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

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
