import type { Page } from "@playwright/test";
import type {
  ChannelOfTheList,
  CountedParts,
  LineOfTiles,
  RecipesInTheSidebar,
  RecipeTiles,
  RecipeTilesFilter,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";

/** The channel and the parts counted the list is asked on: none chosen, the core shows the first channel. */
export type ShownOn = { readonly channelId: string | null; readonly countedParts: CountedParts };
export const NEVER_CHOSEN: ShownOn = {
  channelId: null,
  countedParts: { labour: true, energy: true, workshop: true },
};

/** The filter the list sends with no search and no group chosen. */
export const NO_FILTER: RecipeTilesFilter = { search: "", toLookAt: false, categoryId: null };

/** Salon de thé of the example data, as the list of recipes names it. */
export const TEA_ROOM_OF_THE_LIST: ChannelOfTheList = {
  id: "97000000-0000-4000-8000-000000000001",
  name: "Salon de thé",
};

/**
 * The list of recipes as a test writes it: its lines and its counts; what it leaves out is written
 * as the core writes it on Salon de thé, its only channel (`asTheCoreWritesIt`). Its `sidebar`, when
 * given, is what the sidebar counts under Recettes, a category without a recipe included.
 */
export type ListedRecipes = Omit<
  RecipeTiles,
  "summaryShown" | "toLookAtKeptShown" | "channel" | "channels" | "cups"
> &
  Partial<
    Pick<RecipeTiles, "summaryShown" | "toLookAtKeptShown" | "channel" | "channels" | "cups">
  > & {
    readonly sidebar?: RecipesInTheSidebar;
  };

const recipesSaid = (count: number): string => `${count} recette${count > 1 ? "s" : ""}`;

/**
 * The list of a test as the core writes it: on Salon de thé unless it names its channel, what the
 * toolbar says from its count and the number to look at, the count of "À regarder" from the
 * recipes its lines keep to look at, and no table of cups unless it gives one.
 */
export function asTheCoreWritesIt({ sidebar: _counted, ...listed }: ListedRecipes): RecipeTiles {
  const channel = listed.channel === undefined ? TEA_ROOM_OF_THE_LIST : listed.channel;
  const kept = listed.lines
    .flatMap(({ recipes }) => recipes)
    .filter(({ tile }) => tile?.isToLookAt === true).length;
  const toLookAt =
    listed.toLookAtShown === null
      ? ""
      : `, ${listed.toLookAtShown} à regarder${channel === null ? "" : ` sur ${channel.name}`}`;
  return {
    ...listed,
    summaryShown: listed.summaryShown ?? `${listed.countShown}${toLookAt}`,
    toLookAtKeptShown:
      listed.toLookAtKeptShown === undefined
        ? kept === 0
          ? null
          : recipesSaid(kept)
        : listed.toLookAtKeptShown,
    channel,
    channels: listed.channels ?? (channel === null ? [] : [channel]),
    cups: listed.cups ?? null,
  };
}

/** What the core answers for a filter other than none: the lines it keeps and their number, written. */
export type KeptBy = {
  readonly filter: RecipeTilesFilter;
  readonly lines: readonly LineOfTiles[];
  readonly keptShown: string | null;
};

/**
 * The list the core answers for a filter: the lines and the number it keeps, written in full by the
 * test, with the counts of every recipe as `every`, the list with no filter, writes them.
 */
export function keptOf(every: ListedRecipes, { lines, keptShown }: KeptBy): RecipeTiles {
  const { toLookAtKeptShown: _ofEvery, ...counts } = every;
  return asTheCoreWritesIt({ ...counts, lines: [...lines], keptShown });
}

/**
 * Answers `readSidebar` from now on with the counts of `every`, the list with no filter, as the
 * core counts them under Recettes (its `sidebar`, or each category of its lines), and none under
 * Achats.
 */
export function answerTheSidebarOf(page: Page, every: ListedRecipes): void {
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes: every.sidebar ?? {
        toLookAtShown: every.toLookAtShown ?? "0",
        categories: every.lines.flatMap(({ category, recipes }) =>
          category === null ? [] : [{ category, countShown: String(recipes.length) }],
        ),
      },
      purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
}

/**
 * Answers `listRecipes` from now on, on the channel and the parts counted of the station, those of a
 * station that never chose them unless `shownOn` says others: `every`, the list with no filter
 * written in full, or for the filter of `kept` what it keeps; returns the arguments of each call
 * answered. The sidebar, which the list reads once it answered, is answered with the counts of
 * `every`.
 */
export function answerTheRecipes(
  page: Page,
  every: ListedRecipes,
  kept?: KeptBy,
  { channelId, countedParts }: ShownOn = NEVER_CHOSEN,
): readonly unknown[] {
  answerTheReadingOff(page);
  answerTheSidebarOf(page, every);
  return answerCommand(page, {
    command: "listRecipes",
    arguments: [kept?.filter ?? NO_FILTER, channelId, countedParts],
    answer: kept === undefined ? asTheCoreWritesIt(every) : keptOf(every, kept),
  });
}

/**
 * Answers the settings of the assistant with the reading of a photo off, which the button
 * Nouvelle recette asks (CPT-24.8): its menu then does not show. A test that wants it on answers
 * the settings after.
 */
export function answerTheReadingOff(page: Page): void {
  answerCommand(page, {
    command: "readAssistantSettings",
    arguments: [],
    answer: { on: false, keyEnding: null },
  });
}

/** The list with no recipe at all, as the core writes it. */
export const NO_RECIPE: ListedRecipes = {
  lines: [],
  count: 0,
  countShown: "0 recette",
  toLookAtShown: null,
  keptShown: null,
};

/** Answers the list of recipes, the home page, with no recipe at all, from now on. */
export function answerNoRecipe(page: Page): void {
  answerTheRecipes(page, NO_RECIPE);
}
