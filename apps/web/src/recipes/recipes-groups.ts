import { BadgeColour, type Icon, type SidebarSubEntry, TriangleAlertIcon } from "@comptoir/ui";
import type {
  LineOfRecipes,
  RecipeFilter,
  RecipesInTheSidebar,
  ShownRecipe,
  ShownRecipes,
} from "../api/bindings.ts";
import { HomeParameter, Path } from "../routes/paths.ts";
import { CATEGORY_COLOUR, categoryIcon } from "./category-shown.ts";

/** What the list keeps, chosen in the sidebar: every recipe, those to complete, or one category. */
export const GroupKind = {
  Every: "every",
  ToComplete: "to-complete",
  Category: "category",
} as const;
export type GroupKind = (typeof GroupKind)[keyof typeof GroupKind];

export type ChosenGroup =
  | { readonly kind: typeof GroupKind.Every }
  | { readonly kind: typeof GroupKind.ToComplete }
  | { readonly kind: typeof GroupKind.Category; readonly id: string };

/** The group the parameters of the home page keep: every recipe without one. */
export function groupOf(parameters: URLSearchParams): ChosenGroup {
  const category = parameters.get(HomeParameter.Category);
  if (category !== null && category !== "") {
    return { kind: GroupKind.Category, id: category };
  }
  return parameters.has(HomeParameter.ToComplete)
    ? { kind: GroupKind.ToComplete }
    : { kind: GroupKind.Every };
}

/** The filter the core keeps the recipes by: the search typed, in the group chosen. */
export function filterOf(search: string, group: ChosenGroup): RecipeFilter {
  return {
    search,
    toComplete: group.kind === GroupKind.ToComplete,
    categoryId: group.kind === GroupKind.Category ? group.id : null,
  };
}

/** The sub-entry of the sidebar a group is, by its id: none for every recipe. */
export function subEntryOf(group: ChosenGroup): string | undefined {
  if (group.kind === GroupKind.Every) {
    return undefined;
  }
  return group.kind === GroupKind.ToComplete ? HomeParameter.ToComplete : group.id;
}

const pathWith = (parameters: Record<string, string>): string =>
  `${Path.Home}?${new URLSearchParams(parameters).toString()}`;

/** The badge of "À compléter", in the sidebar and above its group. */
export const TO_COMPLETE_BADGE = {
  colour: BadgeColour.Incomplete,
  icon: TriangleAlertIcon,
} as const satisfies { readonly colour: BadgeColour; readonly icon: Icon };

/**
 * The sub-entries of Recettes as the core counts them: "À compléter" while a recipe is to
 * complete or while it is the one shown, then each category in its order, with its hue and its
 * count, one without a recipe included.
 */
export function subEntriesOf(
  sidebar: RecipesInTheSidebar,
  { toCompleteLabel, isToCompleteShown }: { toCompleteLabel: string; isToCompleteShown: boolean },
): readonly SidebarSubEntry[] {
  const categories = sidebar.categories.map(({ category, countShown }) => ({
    id: category.id,
    label: category.name,
    href: pathWith({ [HomeParameter.Category]: category.id }),
    count: countShown,
    hue: CATEGORY_COLOUR[category.colour],
  }));
  if (!isToCompleteShown) {
    return categories;
  }
  const toComplete = {
    id: HomeParameter.ToComplete,
    label: toCompleteLabel,
    href: pathWith({ [HomeParameter.ToComplete]: "" }),
    count: sidebar.toCompleteShown,
    hue: TO_COMPLETE_BADGE.colour,
  };
  return [toComplete, ...categories];
}

/** A recipe on its card, in the hue of its category, grey in none, and that category's identifier. */
export type ShownCard = {
  readonly recipe: ShownRecipe;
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

/** The words of the sections the screen writes: those of the group to complete and of no category. */
export type SectionWords = {
  readonly toComplete: string;
  readonly toCompleteCount: (count: number) => string;
  readonly withoutCategory: string;
};

const cardsOf = ({ category, recipes }: LineOfRecipes): readonly ShownCard[] => {
  const colour = category === null ? BadgeColour.Grey : CATEGORY_COLOUR[category.colour];
  return recipes.map((recipe) => ({ recipe, colour, categoryId: category?.id ?? null }));
};

const isIncomplete = ({ recipe }: ShownCard): boolean =>
  recipe.cost !== null && recipe.cost.missingShown !== null;

/**
 * The sections of the list for the group chosen: every recipe shows "À compléter" first, the
 * recipes whose cost is incomplete in the order of their categories, when there is one, then a
 * section per line the core answered; "À compléter" shows that section alone, and a category its
 * own line.
 */
export function sectionsOf(
  listed: ShownRecipes,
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
  const incomplete = listed.lines.flatMap(cardsOf).filter(isIncomplete);
  const toComplete: RecipesSection = {
    key: HomeParameter.ToComplete,
    title: words.toComplete,
    count: words.toCompleteCount(incomplete.length),
    badge: TO_COMPLETE_BADGE,
    cards: incomplete,
  };
  const first = incomplete.length === 0 ? [] : [toComplete];
  return group.kind === GroupKind.ToComplete ? first : [...first, ...lines];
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
