import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonVariant,
  CardGrid,
  EmptyState,
  Menu,
  PlusIcon,
  Section,
  SectionHeader,
  TriangleAlertIcon,
} from "@comptoir/ui";
import {
  type MouseEvent,
  type ReactElement,
  useEffect,
  useEffectEvent,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { useLocation, useNavigate, useSearchParams } from "react-router";
import type { RecipesInTheSidebar, ShownRecipes } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { RecipePhotoSheet } from "../photo/recipe-photo-sheet.tsx";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";
import { asksTheCreation } from "./creates-a-recipe.ts";
import { useListedRecipes } from "./listed-recipes.ts";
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

/** How many recipes there are, and how many are to complete when some are, as the core writes them. */
function useSummaryOf({ count, countShown, toCompleteShown }: ShownRecipes): string {
  const { t } = useTranslation();
  if (count === 0) {
    return t("recipes.list.none");
  }
  return toCompleteShown === null
    ? countShown
    : t("recipes.list.summaryToComplete", { summary: countShown, toComplete: toCompleteShown });
}

/** The ways of the menu of Nouvelle recette. */
const NewRecipeWay = { Empty: "empty", FromAPhoto: "from-a-photo" } as const;

/**
 * Whether the reading of a photo is on, as the core says it: off until it answers, and off when it
 * does not, so that the button stays the one of today.
 */
function useReadingIsOn(): boolean {
  const [isOn, setIsOn] = useState(false);
  useEffect(() => {
    let isShown = true;
    desktopApi.readAssistantSettings().then(
      (settings) => {
        if (isShown) {
          setIsOn(settings.on);
        }
      },
      () => undefined,
    );
    return () => {
      isShown = false;
    };
  }, []);
  return isOn;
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
 * (⌥⌘N, the keys of its item in Fichier), whose sheet shows over the list at its own address. Each sheet gives the focus back to
 * the button once it closes.
 */
function NewRecipeButton({ creation }: { readonly creation: Creation }): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const isReadingOn = useReadingIsOn();
  const isFromAPhoto = useLocation().pathname === Path.RecipeFromAPhoto;
  const opener = useRef<HTMLElement>(null);
  if (!isReadingOn && !isFromAPhoto) {
    return <RecipeCreationSheet {...creation} />;
  }
  return (
    <>
      <Menu
        trigger={{
          label: t("recipes.list.newRecipe"),
          icon: PlusIcon,
          variant: ButtonVariant.Primary,
        }}
        items={[
          { value: NewRecipeWay.Empty, label: t("recipes.list.emptyRecipe"), shortcut: "⌘N" },
          {
            value: NewRecipeWay.FromAPhoto,
            label: t("recipes.list.fromAPhoto"),
            shortcut: "⌥⌘N",
            isSeparated: true,
          },
        ]}
        onChoose={(way) => {
          if (way === NewRecipeWay.FromAPhoto) {
            void navigate(Path.RecipeFromAPhoto);
          } else {
            creation.onOpenChange(true);
          }
        }}
        triggerRef={opener}
      />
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
  menuOf,
}: {
  readonly section: RecipesSection;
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
function useSections(listed: ShownRecipes, group: ChosenGroup): readonly RecipesSection[] {
  const { t } = useTranslation();
  const { isHidden } = usePendingRemovals();
  const sections = sectionsOf(listed, group, {
    toComplete: t("recipes.list.toComplete"),
    toCompleteCount: (count) => t("recipes.list.toCompleteCount", { count }),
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
  readonly listed: ShownRecipes;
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
 * "À compléter" while a recipe is to complete, then the categories.
 */
function useRecipesInTheSidebar(
  listed: ShownRecipes | undefined,
  sidebar: RecipesInTheSidebar | undefined,
  group: ChosenGroup,
): void {
  const { t } = useTranslation();
  const toCompleteLabel = t("recipes.list.toComplete");
  const current = subEntryOf(group);
  const isToCompleteShown =
    (listed !== undefined && listed.toCompleteShown !== null) ||
    group.kind === GroupKind.ToComplete;
  const given = useMemo(
    () =>
      sidebar === undefined
        ? undefined
        : {
            area: Area.Recipes,
            subEntries: subEntriesOf(sidebar, { toCompleteLabel, isToCompleteShown }),
            current,
          },
    [sidebar, toCompleteLabel, isToCompleteShown, current],
  );
  useSubEntriesInTheSidebar(given);
}

/**
 * The recipes the core kept, under the toolbar with how many there are, the search and "Nouvelle
 * recette": "À compléter" first, then a section per category; with no recipe at all, the empty
 * state in their place.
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
  readonly listed: ShownRecipes;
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
      <ScreenToolbar title={t("recipes.title")} subtitle={summary}>
        {isEmpty ? null : (
          <ScreenSearchField
            label={t("recipes.list.search")}
            value={search}
            onValueChange={onSearch}
            shortcut="⌘F"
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
          {sections.map((section) => (
            <RecipesGroup key={section.key} section={section} menuOf={menuOf} />
          ))}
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
 * Reads the list again once a removal is sent, the sidebar's counts with it; the removals sent
 * before the list opened are in its first answer.
 */
function useReadAfterARemoval(readAgain: () => void): void {
  const { sentCount } = usePendingRemovals();
  const readAfterTheRemoval = useEffectEvent(readAgain);
  const sentBefore = useRef(sentCount);
  useEffect(() => {
    if (sentCount !== sentBefore.current) {
      sentBefore.current = sentCount;
      readAfterTheRemoval();
    }
  }, [sentCount]);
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
  const { listed, hasFailed, readAgain } = useListedRecipes(filterOf(search, group));
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), { skip: listed === undefined });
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
 * The home of the application, the list of recipes: "À compléter" first, the recipes whose
 * material cost is incomplete, then a section per category in their order, the recipes in no
 * category last, each recipe a card with its icon, its batch and its material cost per unit. The
 * sub-entries of Recettes in the sidebar keep "À compléter" or one category, a search keeps the
 * names that hold a text, and a recipe is created in a sheet by its name and its yield, which opens
 * its page, or from the photo of its sheet in a sheet of its own, at its own address.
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
