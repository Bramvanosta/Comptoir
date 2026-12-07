import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonVariant,
  Callout,
  CalloutTone,
  CardGrid,
  EmptyState,
  Menu,
  PlusIcon,
  Section,
  SectionHeader,
  ToolbarSeparator,
  TriangleAlertIcon,
  TriggerLook,
} from "@comptoir/ui";
import { type MouseEvent, type ReactElement, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation, useNavigate, useSearchParams } from "react-router";
import type { ChannelOfTheList, RecipesInTheSidebar, RecipeTiles } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { RecipePhotoSheet } from "../photo/recipe-photo-sheet.tsx";
import { usePendingRemovals, useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import { LabourButton } from "../profitability/labour-button.tsx";
import { useStationPreferences } from "../profitability/station-preferences.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";
import { asksTheCreation } from "./creates-a-recipe.ts";
import { keyOfShownOn, useListedRecipes, useShownOn } from "./listed-recipes.ts";
import { NewRecipeMenu, useReadingIsOn } from "./new-recipe-menu.tsx";
import { CATEGORY_COLOUR } from "./category-shown.ts";
import { CupsTable } from "./cups-table.tsx";
import { RecipeCardLink } from "./recipe-card.tsx";
import { RecipeCreationSheet } from "./recipe-creation-sheet.tsx";
import { RecipesEmpty } from "./recipes-empty.tsx";
import {
  type ChosenGroup,
  filterOf,
  GroupKind,
  groupOf,
  type RecipesSection,
  sectionsOf,
  subEntriesOf,
  subEntryOf,
  withoutTheHidden,
} from "./recipes-groups.ts";
import "./recipes.css";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";
import { type CardClicked, useRecipeCardMenu } from "./recipe-card-menu.ts";

/**
 * How many recipes there are, and how many are to look at on the channel shown when some are, as
 * the core writes them.
 */
function useSummaryOf({ count, summaryShown }: RecipeTiles): string {
  const { t } = useTranslation();
  return count === 0 ? t("recipes.list.none") : summaryShown;
}

/**
 * The title of the toolbar: the name of the category chosen, as the core lists it, else
 * "Recettes".
 */
function useTitleOf(
  listed: RecipeTiles,
  sidebar: RecipesInTheSidebar | undefined,
  group: ChosenGroup,
): string {
  const { t } = useTranslation();
  if (group.kind !== GroupKind.Category) {
    return t("recipes.title");
  }
  const category =
    listed.lines.find((line) => line.category?.id === group.id)?.category ??
    sidebar?.categories.find(({ category: chosen }) => chosen.id === group.id)?.category;
  return category?.name ?? t("recipes.title");
}

/**
 * The table of the cups of the category chosen, under its cards, when the core gives one, without
 * the drinks whose deletion waits for its banner.
 */
function CupsOfTheCategory({ listed }: { readonly listed: RecipeTiles }): ReactElement | null {
  const { isHidden } = usePendingRemovals();
  const category = listed.lines.find((line) => line.category !== null)?.category;
  const cups = listed.cups?.filter((cup) => !isHidden(cup.recipeId)) ?? [];
  if (category === null || category === undefined || cups.length === 0) {
    return null;
  }
  return <CupsTable cups={cups} colour={CATEGORY_COLOUR[category.colour]} />;
}

/** Whether the sheet of a new recipe is open, and what opens and closes it. */
type Creation = {
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  /** The category the list shows, which a new recipe is created in. */
  readonly categoryId: string | undefined;
};

/**
 * "Nouvelle recette", which opens its sheet; while the reading of a photo is on, it opens Prune A's
 * context menu of its ways instead: an empty recipe (⌘N), then, after a separator, from a photo
 * (⌥⌘N, the keys of its item in Fichier), whose sheet shows over the list at its own address. Each
 * sheet gives the focus back to the button once it closes.
 */
function NewRecipeButton({ creation }: { readonly creation: Creation }): ReactElement {
  const isReadingOn = useReadingIsOn();
  const isFromAPhoto = useLocation().pathname === Path.RecipeFromAPhoto;
  const opener = useRef<HTMLElement>(null);
  if (!isReadingOn && !isFromAPhoto) {
    return <RecipeCreationSheet {...creation} />;
  }
  return (
    <>
      <NewRecipeMenu onEmpty={() => creation.onOpenChange(true)} triggerRef={opener} />
      <RecipeCreationSheet {...creation} opener={opener} />
      {isFromAPhoto ? <RecipePhotoSheet opener={opener} /> : null}
    </>
  );
}

/**
 * A section of the list: its badge, its title and its count, then its cards four to a row, each
 * opening its menu on a right click.
 */
function RecipesGroup({
  section,
  targetSaid,
  menuOf,
}: {
  readonly section: RecipesSection;
  /** The target of the channel shown, as the bar of a tile says it. */
  readonly targetSaid: string | null;
  readonly menuOf: (card: CardClicked) => (event: MouseEvent) => void;
}): ReactElement {
  return (
    <Section>
      <SectionHeader
        title={section.title}
        meta={section.count}
        {...(section.badge === undefined ? {} : { badge: section.badge })}
      />
      <CardGrid label={section.title}>
        {section.cards.map((card) => (
          <RecipeCardLink
            key={card.recipe.id}
            {...card}
            targetSaid={targetSaid}
            onContextMenu={menuOf({
              id: card.recipe.id,
              name: card.recipe.name,
              categoryId: card.categoryId,
            })}
          />
        ))}
      </CardGrid>
    </Section>
  );
}

/** The sections of the list for the group chosen, without the recipes whose deletion waits. */
function useSections(listed: RecipeTiles, group: ChosenGroup): readonly RecipesSection[] {
  const { t } = useTranslation();
  const { isHidden } = usePendingRemovals();
  const sections = sectionsOf(listed, group, {
    toLookAt: t("recipes.list.toLookAt"),
    withoutCategory: t("recipes.list.withoutCategory"),
  });
  return withoutTheHidden(sections, isHidden);
}

/**
 * What the search keeps, said while it is used: how many recipes, as the core writes them, or that
 * none matches. Read to assistive technology, and shown to the eye when none matches.
 */
function RecipesResults({
  listed,
  search,
  hasFailed,
  onReadAgain,
}: {
  readonly listed: RecipeTiles;
  readonly search: string;
  readonly hasFailed: boolean;
  readonly onReadAgain: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const isNoneKept = listed.keptShown !== null && listed.lines.length === 0;
  const kept = search.trim() === "" ? "" : (listed.keptShown ?? "");
  const said = isNoneKept ? t("recipes.list.noMatch") : kept;
  const isShown = hasFailed || isNoneKept;
  return (
    <div className="recipes-results" data-shown={isShown ? "" : undefined}>
      {/* There before the search, so that what it then says is announced. */}
      <p role="status" aria-live="polite" className={isShown ? undefined : "visually-hidden"}>
        {hasFailed ? t("recipes.list.loadFailed") : said}
      </p>
      {hasFailed ? (
        <Button size={ButtonSize.Small} onClick={onReadAgain}>
          {t("listing.retry")}
        </Button>
      ) : null}
    </div>
  );
}

/**
 * Gives the sidebar the sub-entries of Recettes as the core counts them, the group shown current:
 * "À regarder" while a recipe is to look at on the channel shown, then the categories.
 */
function useRecipesInTheSidebar(
  listed: RecipeTiles | undefined,
  sidebar: RecipesInTheSidebar | undefined,
  group: ChosenGroup,
): void {
  const { t } = useTranslation();
  const toLookAtLabel = t("recipes.list.toLookAt");
  const current = subEntryOf(group);
  const isToLookAtShown =
    (listed !== undefined && listed.toLookAtShown !== null) || group.kind === GroupKind.ToLookAt;
  const given = useMemo(
    () =>
      sidebar === undefined
        ? undefined
        : {
            area: Area.Recipes,
            subEntries: subEntriesOf(sidebar, { toLookAtLabel, isToLookAtShown }),
            current,
          },
    [sidebar, toLookAtLabel, isToLookAtShown, current],
  );
  useSubEntriesInTheSidebar(given);
}

/**
 * The pop-up "Marge sur" of the toolbar (Q-406): the channel the tiles are on, the one the station
 * keeps or else the first created, and every channel in the order they were created, the one
 * shown checked. A channel chosen is kept by the station, as "Marge sur le canal ›" of
 * Présentation keeps it, and the list is asked again on it.
 */
function ChannelPopUp({
  channel,
  channels,
}: {
  readonly channel: ChannelOfTheList;
  readonly channels: readonly ChannelOfTheList[];
}): ReactElement {
  const { t } = useTranslation();
  const station = useStationPreferences();
  return (
    <Menu
      trigger={{
        look: TriggerLook.PopUp,
        prefix: t("recipes.list.marginOn"),
        label: channel.name,
        name: t("recipes.list.marginOnChannel", { name: channel.name }),
      }}
      isAlignedOnTheStart
      items={channels.map(({ id, name }) => ({
        value: id,
        label: name,
        isChecked: id === channel.id,
      }))}
      onChoose={(id) => {
        if (id !== channel.id) {
          station?.chooseChannel(id);
        }
      }}
    />
  );
}

/**
 * The note of a station without a channel (Q-1104): the margins show once a recipe has a price on
 * a channel, and "Créer un canal", which opens Canaux.
 */
function NoChannelYet(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  return (
    <div className="recipes-no-channel">
      <Callout tone={CalloutTone.Info} isCompact>
        <div className="recipes-no-channel-body">
          <p>{t("recipes.list.noChannel")}</p>
          <Button size={ButtonSize.Small} onClick={() => navigate(Path.Channels)}>
            <PlusIcon />
            {t("recipes.list.createAChannel")}
          </Button>
        </div>
      </Callout>
    </div>
  );
}

/**
 * The recipes the core kept, under the toolbar with the category chosen, how many there are and
 * how many to look at, the pop-up "Marge sur" and the labour switch "Main d'oeuvre" while there is
 * a channel, the search and "Nouvelle recette": "À regarder" first, then a section per category,
 * and the table of the cups of a category of drinks (CPT-14.14); without a channel, the note that
 * invites to create one above them; with no recipe at all, the empty state in their place.
 */
function ListedRecipes({
  listed,
  sidebar,
  group,
  hasFailed,
  search,
  onSearch,
  onReadAgain,
  onChanged,
  creation,
}: {
  readonly listed: RecipeTiles;
  readonly sidebar: RecipesInTheSidebar | undefined;
  readonly group: ChosenGroup;
  /** That the core did not answer the last filter: what was listed stays, and it is said. */
  readonly hasFailed: boolean;
  readonly search: string;
  readonly onSearch: (search: string) => void;
  /** Asks the core again for the filter of now. */
  readonly onReadAgain: () => void;
  /** Reads the list and the counts of the sidebar again, once a recipe changed. */
  readonly onChanged: () => void;
  readonly creation: Creation;
}): ReactElement {
  const { t } = useTranslation();
  const title = useTitleOf(listed, sidebar, group);
  const summary = useSummaryOf(listed);
  const sections = useSections(listed, group);
  const isEmpty = listed.count === 0;
  const [said, setSaid] = useState<string | undefined>(undefined);
  const menuOf = useRecipeCardMenu({
    categories:
      sidebar?.categories.map(({ category }) => category) ??
      listed.lines.flatMap(({ category }) => (category === null ? [] : [category])),
    onSaid: setSaid,
    onChanged,
  });
  return (
    <>
      <ScreenToolbar title={title} subtitle={summary}>
        {isEmpty || listed.channel === null ? null : (
          <>
            <ChannelPopUp channel={listed.channel} channels={listed.channels} />
            <LabourButton />
            <ToolbarSeparator />
          </>
        )}
        {isEmpty ? null : (
          <ScreenSearchField
            label={t("recipes.list.search")}
            value={search}
            onValueChange={onSearch}
            shortcut="⌘F"
            isWide
          />
        )}
        <NewRecipeButton creation={creation} />
      </ScreenToolbar>
      {isEmpty ? (
        <RecipesEmpty sidebar={sidebar} onCreate={() => creation.onOpenChange(true)} />
      ) : (
        <>
          <RecipesResults
            listed={listed}
            search={search}
            hasFailed={hasFailed}
            onReadAgain={onReadAgain}
          />
          {said === undefined ? null : (
            // An alert, which assistive technology says as it arrives.
            <p className="recipes-said" role="alert">
              {said}
            </p>
          )}
          {listed.channel === null ? <NoChannelYet /> : null}
          {sections.map((section) => (
            <RecipesGroup
              key={section.key}
              section={section}
              targetSaid={listed.channel?.targetSaid ?? null}
              menuOf={menuOf}
            />
          ))}
          <CupsOfTheCategory listed={listed} />
        </>
      )}
    </>
  );
}

/** That the list could not be loaded, as the first launch of an area is drawn, and a new try. */
function RecipesNotLoaded({ onRetry }: { readonly onRetry: () => void }): ReactElement {
  const { t } = useTranslation();
  return (
    <div role="alert">
      <EmptyState
        marks={[{ colour: BadgeColour.Red, icon: TriangleAlertIcon }]}
        title={t("recipes.list.notLoaded")}
      >
        <div className="recipes-empty-actions">
          <Button variant={ButtonVariant.Primary} onClick={onRetry}>
            {t("listing.retry")}
          </Button>
        </div>
      </EmptyState>
    </div>
  );
}

/**
 * The list once asked: the toolbar alone while it loads, the recipes, or the failure and a new
 * try. A failure after the first answer keeps the recipes listed and says it beside them. The
 * counts of the sidebar are read once the list answered, and again with it.
 */
function RecipesList({ onRetry }: { readonly onRetry: () => void }): ReactElement {
  const { t } = useTranslation();
  const [parameters] = useSearchParams();
  const group = groupOf(parameters);
  const [search, setSearch] = useState("");
  // Opened by "Nouvelle recette" (⌘N) in the menu Fichier, the list shows the creation at once.
  const { state } = useLocation();
  const [isCreating, setIsCreating] = useState(() => asksTheCreation(state));
  const shownOn = useShownOn();
  const { listed, hasFailed, readAgain } = useListedRecipes(filterOf(search, group), shownOn);
  // The sidebar counts "À regarder" on the channel and the labour the station keeps: read again
  // when they change.
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), {
    atOnce: keyOfShownOn(shownOn),
    skip: listed === undefined,
  });
  useReadAfterARemoval(() => {
    readAgain();
    sidebar.readAgain();
  });
  useRecipesInTheSidebar(listed, sidebar.listed?.recipes, group);
  const creation: Creation = {
    isOpen: isCreating,
    onOpenChange: setIsCreating,
    categoryId: group.kind === GroupKind.Category ? group.id : undefined,
  };
  if (listed !== undefined) {
    return (
      <ListedRecipes
        listed={listed}
        sidebar={sidebar.listed?.recipes}
        group={group}
        hasFailed={hasFailed}
        search={search}
        onSearch={setSearch}
        onReadAgain={readAgain}
        onChanged={() => {
          readAgain();
          sidebar.readAgain();
        }}
        creation={creation}
      />
    );
  }
  return (
    <>
      <ScreenToolbar title={t("recipes.title")}>
        <NewRecipeButton creation={creation} />
      </ScreenToolbar>
      {hasFailed ? <RecipesNotLoaded onRetry={onRetry} /> : null}
    </>
  );
}

/**
 * The home of the application, the list of recipes on a channel (CPT-14.4): "À regarder" first,
 * the recipes under the target of the channel or whose cost is incomplete, then a section per
 * category in their order, the recipes in no category last, each recipe a card with its icon, its
 * batch and its tile as the core writes it. The sub-entries of Recettes in the sidebar keep "À
 * regarder" or one category, a search keeps the names that hold a text, and a recipe is created in
 * a sheet by its name and its yield, which opens its page, or from the photo of its sheet in a
 * sheet of its own, at its own address.
 */
export function RecipesListScreen(): ReactElement {
  // Each try mounts the list again, which asks the core again.
  const [tries, setTries] = useState(0);
  // "Nouvelle recette" (⌘N) in the menu Fichier mounts it again too, on the creation.
  const location = useLocation();
  const opening = asksTheCreation(location.state) ? location.key : "";
  return (
    <div className="recipes">
      <RecipesList key={`${tries}${opening}`} onRetry={() => setTries((count) => count + 1)} />
    </div>
  );
}
