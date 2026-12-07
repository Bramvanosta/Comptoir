import { BadgeColour, type Icon, type SidebarSubEntry, TriangleAlertIcon } from "@comptoir/ui";
import type {
  LineOfTiles,
  RecipesInTheSidebar,
  RecipeTiles,
  RecipeTilesFilter,
  TileOfARecipe,
} from "../api/bindings.ts";
import { HomeParameter, Path } from "../routes/paths.ts";
import { CATEGORY_COLOUR, categoryIcon } from "./category-shown.ts";

/** What the list keeps, chosen in the sidebar: every recipe, those to look at, or one category. */
export const GroupKind = {
  Every: "every",
  ToLookAt: "to-look-at",
  Category: "category",
} as const;
export type GroupKind = (typeof GroupKind)[keyof typeof GroupKind];

export type ChosenGroup =
  | { readonly kind: typeof GroupKind.Every }
  | { readonly kind: typeof GroupKind.ToLookAt }
  | { readonly kind: typeof GroupKind.Category; readonly id: string };

/** The group the parameters of the home page keep: every recipe without one. */
export function groupOf(parameters: URLSearchParams): ChosenGroup {
  const category = parameters.get(HomeParameter.Category);
  if (category !== null && category !== "") {
    return { kind: GroupKind.Category, id: category };
  }
  return parameters.has(HomeParameter.ToLookAt)
    ? { kind: GroupKind.ToLookAt }
    : { kind: GroupKind.Every };
}

/** The filter the core keeps the recipes by: the search typed, in the group chosen. */
export function filterOf(search: string, group: ChosenGroup): RecipeTilesFilter {
  return {
    search,
    toLookAt: group.kind === GroupKind.ToLookAt,
    categoryId: group.kind === GroupKind.Category ? group.id : null,
  };
}

/** The sub-entry of the sidebar a group is, by its id: none for every recipe. */
export function subEntryOf(group: ChosenGroup): string | undefined {
  if (group.kind === GroupKind.Every) {
    return undefined;
  }
  return group.kind === GroupKind.ToLookAt ? HomeParameter.ToLookAt : group.id;
}

const pathWith = (parameters: Record<string, string>): string =>
  `${Path.Home}?${new URLSearchParams(parameters).toString()}`;

/** The badge of "À regarder", in the sidebar and above its group: the signal and its triangle. */
export const TO_LOOK_AT_BADGE = {
  colour: BadgeColour.Signal,
  icon: TriangleAlertIcon,
} as const satisfies { readonly colour: BadgeColour; readonly icon: Icon };

/**
 * The sub-entries of Recettes as the core counts them: "À regarder" while a recipe is to look at
 * or while it is the one shown, then each category in its order, with its hue and its count, one
 * without a recipe included.
 */
export function subEntriesOf(
  sidebar: RecipesInTheSidebar,
  { toLookAtLabel, isToLookAtShown }: { toLookAtLabel: string; isToLookAtShown: boolean },
): readonly SidebarSubEntry[] {
  const categories = sidebar.categories.map(({ category, countShown }) => ({
    id: category.id,
    label: category.name,
    href: pathWith({ [HomeParameter.Category]: category.id }),
    count: countShown,
    hue: CATEGORY_COLOUR[category.colour],
  }));
  if (!isToLookAtShown) {
    return categories;
  }
  const toLookAt = {
    id: HomeParameter.ToLookAt,
    label: toLookAtLabel,
    href: pathWith({ [HomeParameter.ToLookAt]: "" }),
    count: sidebar.toLookAtShown,
    hue: TO_LOOK_AT_BADGE.colour,
  };
  return [toLookAt, ...categories];
}

/** A recipe on its card, in the hue of its category, grey in none, and that category's identifier. */
export type ShownCard = {
  readonly recipe: TileOfARecipe;
  readonly colour: BadgeColour;
  readonly categoryId: string | null;
};

/** A section of the list: its title, its count written, its badge, and its cards. */
export type RecipesSection = {
  readonly key: string;
  readonly title: string;
  readonly count: string;
  readonly badge: { readonly colour: BadgeColour; readonly icon: Icon } | undefined;
  readonly cards: readonly ShownCard[];
};

/** The words of the sections the screen writes: the titles of the group to look at and of none. */
export type SectionWords = {
  readonly toLookAt: string;
  readonly withoutCategory: string;
};

const cardsOf = ({ category, recipes }: LineOfTiles): readonly ShownCard[] => {
  const colour = category === null ? BadgeColour.Grey : CATEGORY_COLOUR[category.colour];
  return recipes.map((recipe) => ({ recipe, colour, categoryId: category?.id ?? null }));
};

const isToLookAt = ({ recipe }: ShownCard): boolean => recipe.tile?.isToLookAt === true;

/**
 * The sections of the list for the group chosen: every recipe shows "À regarder" first, the
 * recipes the core says to look at in the order of their categories, when there is one, its count
 * as the core writes it, then a section per line the core answered; "À regarder" shows that
 * section alone, and a category its own line.
 */
export function sectionsOf(
  listed: RecipeTiles,
  group: ChosenGroup,
  words: SectionWords,
): readonly RecipesSection[] {
  const lines = listed.lines.map((line) => ({
    key: line.category?.id ?? "",
    title: line.category?.name ?? words.withoutCategory,
    count: line.countShown,
    badge:
      line.category === null
        ? undefined
        : { colour: CATEGORY_COLOUR[line.category.colour], icon: categoryIcon(line.category.icon) },
    cards: cardsOf(line),
  }));
  if (group.kind === GroupKind.Category) {
    return lines;
  }
  const toLookAt = listed.lines.flatMap(cardsOf).filter(isToLookAt);
  const first =
    toLookAt.length === 0 || listed.toLookAtKeptShown === null
      ? []
      : [
          {
            key: HomeParameter.ToLookAt,
            title: words.toLookAt,
            count: listed.toLookAtKeptShown,
            badge: TO_LOOK_AT_BADGE,
            cards: toLookAt,
          },
        ];
  return group.kind === GroupKind.ToLookAt ? first : [...first, ...lines];
}

/**
 * The sections without the recipes whose deletion waits for its banner (CPT-07.12), and without a
 * section left with none; the counts stay those of the recipes listed until the deletion is sent
 * and the list read again.
 */
export function withoutTheHidden(
  sections: readonly RecipesSection[],
  isHidden: (id: string) => boolean,
): readonly RecipesSection[] {
  return sections
    .map((section) => ({
      ...section,
      cards: section.cards.filter(({ recipe }) => !isHidden(recipe.id)),
    }))
    .filter(({ cards }) => cards.length > 0);
}
