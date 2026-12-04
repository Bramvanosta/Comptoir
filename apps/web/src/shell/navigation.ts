import {
  BookOpenIcon,
  HistoryIcon,
  type Icon,
  ShoppingBasketIcon,
  SlidersHorizontalIcon,
} from "@comptoir/ui";
import { matchRoutes } from "react-router";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import type { ApplicationScreen } from "../routes/screens.tsx";

/** An entry of the navigation: the area it leads to, its text in the catalog, its icon and its path. */
export type Entry = {
  readonly area: Area;
  readonly label: (typeof ENTRIES)[number]["label"];
  readonly icon: Icon;
  readonly path: Path;
};

/** The entries of the navigation, in their order, each declared here alone. */
const ENTRIES = [
  { area: Area.Recipes, label: "navigation.recipes", icon: BookOpenIcon, path: Path.Home },
  {
    area: Area.Purchasing,
    label: "navigation.purchasing",
    icon: ShoppingBasketIcon,
    path: Path.Purchasing,
  },
  { area: Area.Activity, label: "navigation.activity", icon: HistoryIcon, path: Path.Activity },
  // Shown at the foot of the navigation (shell.css).
  {
    area: Area.Settings,
    label: "navigation.settings",
    icon: SlidersHorizontalIcon,
    path: Path.Settings,
  },
] as const;

/** The entries of the areas that have at least one screen, in the order of the navigation (Q-705). */
export function entriesWithAScreen(screens: readonly ApplicationScreen[]): readonly Entry[] {
  const areas = new Set(screens.map((screen) => screen.area));
  return ENTRIES.filter((entry) => areas.has(entry.area));
}

/** The area of the screen shown at a path, or none for a screen of no area or no screen. */
export function areaAt(screens: readonly ApplicationScreen[], path: string): Area | undefined {
  const routes = screens.map((screen) => ({ path: screen.path, area: screen.area }));
  const matched = matchRoutes(routes, path);
  return matched === null ? undefined : matched[matched.length - 1]?.route.area;
}
