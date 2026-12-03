import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  CameraIcon,
  ChevronDownIcon,
  Field,
  type FilterChip,
  FilterChips,
  Menu,
  PlusIcon,
  TriangleAlertIcon,
} from "@comptoir/ui";
import {
  type ReactElement,
  type Ref,
  useEffect,
  useEffectEvent,
  useId,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { useLocation, useNavigate } from "react-router";
import { desktopApi } from "../api/desktop-client.ts";
import { ListInvitation } from "../listing/list-invitation.tsx";
import { ListingFailure } from "../listing/listing-failure.tsx";
import type { LineOfRecipes, RecipeFilter, ShownRecipes } from "../api/bindings.ts";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { Path } from "../routes/paths.ts";
import { CATEGORY_COLOUR, CATEGORY_ICON } from "./category-shown.ts";
import { asksTheCreation } from "./creates-a-recipe.ts";
import { useListedRecipes } from "./listed-recipes.ts";
import { RecipeCreationForm } from "./recipe-creation-form.tsx";
import { RecipeTile } from "./recipe-tile.tsx";
import "./recipes.css";

/** The chips that keep no category: every recipe, and the recipes whose cost is incomplete. */
const RecipeChip = { All: "all", ToComplete: "to-complete" } as const;

/**
 * What the screen filters the list by: a text its names hold, and the chip chosen, one of
 * `RecipeChip` or the identifier of a category.
 */
type ChosenFilter = { readonly search: string; readonly chip: string };

const NO_FILTER: ChosenFilter = { search: "", chip: RecipeChip.All };

/** The filter as the command of the recipes takes it, the core keeping the recipes. */
function sentFilter({ search, chip }: ChosenFilter): RecipeFilter {
  const isACategory = chip !== RecipeChip.All && chip !== RecipeChip.ToComplete;
  return {
    search,
    toComplete: chip === RecipeChip.ToComplete,
    categoryId: isACategory ? chip : null,
  };
}

/** How many recipes there are, and how many are to complete when some are, as the core writes them. */
function useSummaryOf({ countShown, toCompleteShown }: ShownRecipes): string {
  const { t } = useTranslation();
  return toCompleteShown === null
    ? countShown
    : t("recipes.list.summaryToComplete", { summary: countShown, toComplete: toCompleteShown });
}

/** A line of the list: the heading of its category with its count, then its tiles. */
function RecipesLine({ line }: { readonly line: LineOfRecipes }): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const { category, recipes } = line;
  const colour = category === null ? undefined : CATEGORY_COLOUR[category.colour];
  return (
    <section className="recipes-line" aria-labelledby={headingId}>
      <h2 id={headingId} className="recipes-line-heading">
        {category === null || colour === undefined ? null : (
          <Badge colour={colour} icon={CATEGORY_ICON[category.icon]} size={BadgeSize.Small} />
        )}
        <span>{category === null ? t("recipes.list.withoutCategory") : category.name} </span>
        <small>{line.countShown}</small>
      </h2>
      <ul className="recipes-tiles">
        {recipes.map((recipe) => (
          <li key={recipe.id}>
            <RecipeTile recipe={recipe} colour={colour} />
          </li>
        ))}
      </ul>
    </section>
  );
}

/** The chips, one chosen: every recipe, those to complete, then each category, with its count. */
function CategoryChips({
  listed,
  chip,
  onChange,
}: {
  readonly listed: ShownRecipes;
  readonly chip: string;
  readonly onChange: (chip: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { everyShown, toCompleteShown, categories } = listed.chips;
  const chips: FilterChip[] = [
    { value: RecipeChip.All, label: t("recipes.list.all"), count: everyShown },
    {
      value: RecipeChip.ToComplete,
      label: t("recipes.list.toComplete"),
      count: toCompleteShown,
      badge: { colour: BadgeColour.Incomplete, icon: TriangleAlertIcon },
    },
    ...categories.map(({ category, countShown }) => ({
      value: category.id,
      label: category.name,
      count: countShown,
      badge: { colour: CATEGORY_COLOUR[category.colour], icon: CATEGORY_ICON[category.icon] },
    })),
  ];
  return (
    <FilterChips
      label={t("recipes.list.chips")}
      chips={chips}
      value={chip}
      onValueChange={onChange}
    />
  );
}

/**
 * What the search and the chip the recipes were asked for keep, said while one of them is used:
 * how many recipes, as the core writes them, or that none matches; nothing otherwise.
 */
function useResultsOf({ keptShown, lines }: ShownRecipes): string {
  const { t } = useTranslation();
  if (keptShown === null) {
    return "";
  }
  return lines.length === 0 ? t("recipes.list.noMatch") : keptShown;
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

/**
 * The button that creates a recipe, its gesture of today; while the reading of a photo is on, its
 * arrow opens a menu of the two ways: an empty recipe (⌘N), or from a photo (⇧⌘N).
 */
function NewRecipeButton({
  onCreate,
  newRecipe,
}: {
  readonly onCreate: () => void;
  readonly newRecipe: Ref<HTMLElement>;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const isReadingOn = useReadingIsOn();
  return (
    <div className="recipes-new" data-split={isReadingOn ? "" : undefined}>
      <Button variant={ButtonVariant.Primary} onClick={onCreate} ref={newRecipe}>
        <PlusIcon />
        {t("recipes.list.newRecipe")}
      </Button>
      {isReadingOn ? (
        <Menu
          trigger={{
            label: t("recipes.list.otherWays"),
            icon: ChevronDownIcon,
            isLabelHidden: true,
            variant: ButtonVariant.Primary,
          }}
          items={[
            {
              value: NewRecipeWay.Empty,
              label: t("recipes.list.emptyRecipe"),
              icon: PlusIcon,
              shortcut: "⌘N",
            },
            {
              value: NewRecipeWay.FromAPhoto,
              label: t("recipes.list.fromAPhoto"),
              icon: CameraIcon,
              shortcut: "⇧⌘N",
            },
          ]}
          onChoose={(way) => {
            if (way === NewRecipeWay.FromAPhoto) {
              void navigate(Path.RecipeFromAPhoto);
            } else {
              onCreate();
            }
          }}
        />
      ) : null}
    </div>
  );
}

/**
 * The title, with how many recipes there are, the search and the button that creates a recipe;
 * the title alone with no recipe at all, which `summary` then is not given.
 */
function RecipesHead({
  summary,
  search,
  onSearch,
  onCreate,
  newRecipe,
}: {
  readonly summary: string | undefined;
  readonly search: string;
  readonly onSearch: (search: string) => void;
  readonly onCreate: () => void;
  readonly newRecipe: Ref<HTMLElement>;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="recipes-head">
      <div>
        <h1>{t("recipes.title")}</h1>
        {summary === undefined ? null : <p className="recipes-summary">{summary}</p>}
      </div>
      {summary === undefined ? null : (
        <div className="recipes-tools">
          <div className="recipes-search">
            <Field
              label={t("recipes.list.search")}
              isLabelHidden
              placeholder={t("recipes.list.search")}
              value={search}
              onValueChange={onSearch}
            />
          </div>
          <NewRecipeButton onCreate={onCreate} newRecipe={newRecipe} />
        </div>
      )}
    </div>
  );
}

/**
 * The recipes the core kept, one line per category, under the title and how many there are, with
 * the search, the creation of a recipe and the chips above them; with no recipe at all, the
 * invitation to create the first one in their place.
 */
function ListedRecipes({
  listed,
  hasFailed,
  filter,
  onFilter,
  onReadAgain,
}: {
  readonly listed: ShownRecipes;
  /** That the core did not answer the last filter: what was listed stays, and it is said. */
  readonly hasFailed: boolean;
  readonly filter: ChosenFilter;
  readonly onFilter: (filter: ChosenFilter) => void;
  /** Asks the core again for the filter of now. */
  readonly onReadAgain: () => void;
}): ReactElement {
  const { t } = useTranslation();
  // Opened by "Nouvelle recette" (⌘N) in the menu Fichier, the list shows the creation at once.
  const { state } = useLocation();
  const [isCreating, setIsCreating] = useState(() => asksTheCreation(state));
  const newRecipe = useRef<HTMLElement>(null);
  const summary = useSummaryOf(listed);
  const results = useResultsOf(listed);
  const isEmpty = listed.count === 0;

  function stopCreating(): void {
    setIsCreating(false);
    // The button that opened the form, or the invitation's, which the form replaced.
    requestAnimationFrame(() => newRecipe.current?.focus());
  }

  return (
    <>
      <RecipesHead
        summary={isEmpty ? undefined : summary}
        search={filter.search}
        onSearch={(search) => onFilter({ ...filter, search })}
        onCreate={() => setIsCreating(true)}
        newRecipe={newRecipe}
      />
      {isEmpty ? null : (
        <div className="recipes-filters">
          <CategoryChips
            listed={listed}
            chip={filter.chip}
            onChange={(chip) => onFilter({ ...filter, chip })}
          />
          {/* There before the search, so that what it then says is announced. */}
          <p className="recipes-results" role="status" aria-live="polite">
            {hasFailed ? t("recipes.list.loadFailed") : results}
          </p>
          {hasFailed ? (
            <Button size={ButtonSize.Small} onClick={onReadAgain}>
              {t("listing.retry")}
            </Button>
          ) : null}
        </div>
      )}
      {isCreating ? <RecipeCreationForm onCancel={stopCreating} /> : null}
      {isEmpty && !isCreating ? (
        <ListInvitation
          none={t("recipes.list.none")}
          invitation={t("recipes.list.noneInvitation")}
          action={t("recipes.list.createFirst")}
          onAct={() => setIsCreating(true)}
          ref={newRecipe}
        />
      ) : null}
      {listed.lines.length === 0 ? null : (
        <div className="recipes-lines">
          {listed.lines.map((line) => (
            <RecipesLine key={line.category?.id ?? ""} line={line} />
          ))}
        </div>
      )}
    </>
  );
}

/**
 * The lines of the list without the recipes whose deletion waits for its banner (CPT-07.12), and
 * without a line left with none; the counts stay the core's until the deletion is sent and the
 * list read again.
 */
function withoutTheHidden(listed: ShownRecipes, isHidden: (id: string) => boolean): ShownRecipes {
  const lines = listed.lines
    .map((line) => ({ ...line, recipes: line.recipes.filter(({ id }) => !isHidden(id)) }))
    .filter(({ recipes }) => recipes.length > 0);
  return { ...listed, lines };
}

/**
 * The list once asked: nothing while it loads, the recipes, or the failure and a new try. A
 * failure after the first answer keeps the recipes listed and says it beside them. A recipe whose
 * deletion waits for its banner is hidden, and the list is read again once a removal is sent.
 */
function RecipesList({ onRetry }: { readonly onRetry: () => void }): ReactElement {
  const { t } = useTranslation();
  const [filter, setFilter] = useState(NO_FILTER);
  const { listed, hasFailed, readAgain } = useListedRecipes(sentFilter(filter));
  const { isHidden, sentCount } = usePendingRemovals();
  const readAfterTheRemoval = useEffectEvent(readAgain);
  // The removals sent before the list opened are in its first answer.
  const sentBefore = useRef(sentCount);
  useEffect(() => {
    if (sentCount !== sentBefore.current) {
      sentBefore.current = sentCount;
      readAfterTheRemoval();
    }
  }, [sentCount]);
  if (listed !== undefined) {
    return (
      <ListedRecipes
        listed={withoutTheHidden(listed, isHidden)}
        hasFailed={hasFailed}
        filter={filter}
        onFilter={setFilter}
        onReadAgain={readAgain}
      />
    );
  }
  return (
    <>
      <h1>{t("recipes.title")}</h1>
      {hasFailed ? (
        <ListingFailure message={t("recipes.list.loadFailed")} onRetry={onRetry} />
      ) : null}
    </>
  );
}

/**
 * The home of the application, the list of recipes: one line per category in the order of the
 * categories, the recipes in no category last, each recipe a tile with its batch and its material
 * cost per unit, and the badge of what an incomplete cost misses. Chips keep one category or the
 * recipes to complete, a search keeps the names that hold a text, and a recipe is created by its
 * name and its yield, which opens its page.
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
