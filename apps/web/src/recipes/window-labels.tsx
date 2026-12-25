import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  Callout,
  CalloutTone,
  ChefHatIcon,
  iconOfKey,
  List,
  ListRow,
  Pager,
  PagerKind,
  PlusIcon,
  Popover,
  PrinterField,
  printerChosen,
  SearchIcon,
  SheetActions,
  SheetPart,
  StepDirection,
  Stepper,
  whenPointerMoves,
} from "@comptoir/ui";
import {
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
  useId,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { PrinterShown, RecipeTiles, WindowLabelsWritten } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { CATEGORY_COLOUR, type CategoryColour } from "./category-shown.ts";
import type { BadgeShown } from "./component-line.tsx";
import {
  FormatField,
  PaperPreview,
  type PrintFormat,
  printerErrorOf,
  usePrinting,
} from "./print-sheet-parts.tsx";
import "./window-labels.css";

/** The labels of a recipe, and the sheets of a print, as the core accepts them. */
const LABELS = { most: 99 } as const;
const SHEETS = { fewest: 1, most: 99 } as const;

/** Every recipe, whatever its category, and every part counted, as the list of recipes reads them. */
const EVERY_PART = { labour: true, energy: true, workshop: true };

/** A recipe the sheet names: its identifier, its name and its badge. */
export type RecipeOnTheSheet = {
  readonly id: string;
  readonly name: string;
  readonly badge: BadgeShown;
};

/** A recipe on the sheet with its number of labels. */
type Pick = RecipeOnTheSheet & { readonly labels: number };

/** The badge of a recipe: its own icon in the colour of its category, grey out of one. */
export function badgeOfTheRecipe(icon: string, colour: CategoryColour | undefined): BadgeShown {
  return {
    colour: colour === undefined ? BadgeColour.Grey : CATEGORY_COLOUR[colour],
    icon: iconOfKey(icon, ChefHatIcon),
  };
}

/** A recipe found, with what it is under its name: its category. */
type Found = RecipeOnTheSheet & { readonly category: string | undefined };

/** The recipes of the tiles, in their order, under their categories. */
function foundIn(tiles: RecipeTiles | undefined): Found[] {
  return (tiles?.lines ?? []).flatMap((line) =>
    line.recipes.map((recipe) => ({
      id: recipe.id,
      name: recipe.name,
      badge: badgeOfTheRecipe(recipe.icon, line.category?.colour),
      category: line.category?.name,
    })),
  );
}

/**
 * The search of the recipes in the popover of "Ajouter une recette" (AL, choice 32): the field,
 * then every recipe of the station whose name holds what was typed, as the core keeps and orders
 * them, those on the sheet left out, each with its badge, its name and its category. The focus
 * stays in the field while the arrows walk the list (`aria-activedescendant`), the first
 * highlighted; Enter or a press adds it.
 */
function RecipeSearch({
  without,
  field,
  onChosen,
}: {
  readonly without: readonly string[];
  readonly field: RefObject<HTMLInputElement | null>;
  readonly onChosen: (recipe: RecipeOnTheSheet) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState("");
  const [active, setActive] = useState<string | undefined>(undefined);
  const asked = useAskedListing<RecipeTiles>(
    () =>
      desktopApi.listRecipes(
        { search: typed, toLookAt: false, categoryId: null },
        null,
        EVERY_PART,
      ),
    { resting: typed.trim() },
  );
  const found = foundIn(asked.listed).filter((recipe) => !without.includes(recipe.id));
  const id = useId();
  // Read from the composition's own events, never `isComposing`, which WebKit gets wrong.
  const isComposing = useRef(false);
  const keys = found.map((recipe) => recipe.id);
  const highlighted = active !== undefined && keys.includes(active) ? active : keys[0];
  const optionId = (key: string) => `${id}-${key}`;

  function choose(key: string): void {
    const recipe = found.find(({ id: one }) => one === key);
    if (recipe !== undefined) {
      onChosen(recipe);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (isComposing.current) {
      return;
    }
    const at = highlighted === undefined ? -1 : keys.indexOf(highlighted);
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      if (keys.length > 0) {
        const step = event.key === "ArrowDown" ? 1 : -1;
        setActive(keys[(at + step + keys.length) % keys.length]);
      }
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (highlighted !== undefined) {
        choose(highlighted);
      }
    }
  }

  return (
    <div className="window-labels-search">
      {/* Prune A's `SearchField`, its glass before it, on a field of its own: the length typed
          bounded and the keys of a composition left to it. */}
      <span className="ui-search">
        <SearchIcon />
        <input
          ref={field}
          className="ui-search-input"
          type="search"
          role="combobox"
          aria-label={t("recipes.print.searchRecipe")}
          aria-expanded="true"
          aria-controls={`${id}-list`}
          aria-autocomplete="list"
          aria-activedescendant={highlighted === undefined ? undefined : optionId(highlighted)}
          placeholder={t("recipes.print.searchRecipe")}
          maxLength={LONGEST_NAME}
          autoComplete="off"
          value={typed}
          onChange={(event) => {
            setTyped(event.target.value);
            setActive(undefined);
          }}
          onKeyDown={onKeyDown}
          onCompositionStart={() => {
            isComposing.current = true;
          }}
          onCompositionEnd={() => {
            setTimeout(() => {
              isComposing.current = false;
            }, 0);
          }}
        />
      </span>
      {/* A press in the list leaves the focus in the field, which holds the keys of the list. */}
      <div
        id={`${id}-list`}
        role="listbox"
        tabIndex={-1}
        className="ui-proposal-list"
        aria-label={t("recipes.print.recipesFound")}
        onMouseDown={(event) => event.preventDefault()}
      >
        {found.map((recipe) => (
          // The option is active by `aria-activedescendant`, never focused, and its keys are those
          // of the field, as the Authoring Practices' combobox has them.
          // biome-ignore lint/a11y/useFocusableInteractive: active, never focused.
          // biome-ignore lint/a11y/useKeyWithClickEvents: its keys are the field's.
          <div
            key={recipe.id}
            id={optionId(recipe.id)}
            role="option"
            className="ui-proposal"
            aria-selected={highlighted === recipe.id}
            data-highlighted={highlighted === recipe.id ? "" : undefined}
            {...whenPointerMoves(() => setActive(recipe.id))}
            onClick={() => choose(recipe.id)}
          >
            <Badge colour={recipe.badge.colour} icon={recipe.badge.icon} size={BadgeSize.Small} />
            <span className="ui-proposal-text">
              <strong>{recipe.name}</strong>
              {recipe.category === undefined ? null : (
                <span className="ui-proposal-detail">{recipe.category}</span>
              )}
            </span>
          </div>
        ))}
      </div>
      {/* There before the answer, so that what it then says is announced. */}
      <p
        role="status"
        aria-live="polite"
        className={asked.hasFailed ? undefined : "visually-hidden"}
      >
        {asked.hasFailed ? t("recipes.print.recipesFailed") : asked.listed?.keptShown}
      </p>
      {asked.hasFailed ? (
        <Button size={ButtonSize.Small} onClick={asked.readAgain}>
          {t("listing.retry")}
        </Button>
      ) : null}
    </div>
  );
}

/** "Ajouter une recette", under the recipes, and the popover of the search it opens. */
export function AddRecipe({
  without,
  onAdded,
}: {
  readonly without: readonly string[];
  readonly onAdded: (recipe: RecipeOnTheSheet) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const search = useRef<HTMLInputElement>(null);
  return (
    <div className="window-labels-add">
      <Popover
        trigger={{ label: t("recipes.print.addRecipe"), icon: PlusIcon, size: ButtonSize.Small }}
        label={t("recipes.print.addRecipe")}
        open={isOpen}
        onOpenChange={setIsOpen}
        initialFocus={search}
      >
        {isOpen ? (
          <RecipeSearch
            without={without}
            field={search}
            onChosen={(recipe) => {
              setIsOpen(false);
              onAdded(recipe);
            }}
          />
        ) : null}
      </Popover>
    </div>
  );
}

/**
 * The format "Étiquettes vitrine" of the sheet "Imprimer" (CPT-26.11, `AL-imprimer-vitrine`,
 * `AL-R-ajouter`): the first sheet of the labels as the core drew it, its cuts marked, what a sheet
 * is under it, and a pager once there are more sheets; on the right "Format", "Sur la feuille"
 * with the count the core writes, each recipe with its number of labels, the tab's recipe first at
 * one, "Ajouter une recette", which adds one at one label (AL, choice 28), "Imprimante",
 * "Feuilles", the copies of the print, then what the labels print of a recipe incomplete, as the
 * core says it. A recipe brought to no label leaves the sheet. The labels are written again on
 * every change.
 */
export function WindowLabelsForm({
  recipe,
  onFormat,
  onClose,
}: {
  readonly recipe: RecipeOnTheSheet;
  readonly onFormat: (format: PrintFormat) => void;
  readonly onClose: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [picks, setPicks] = useState<readonly Pick[]>([{ ...recipe, labels: 1 }]);
  const [sheet, setSheet] = useState(1);
  const [printer, setPrinter] = useState<string | undefined>(undefined);
  const [sheets, setSheets] = useState<number>(SHEETS.fewest);
  const printers = useAskedListing<PrinterShown[]>(() => desktopApi.listPrinters());
  const asked = picks.map(({ id, labels }) => ({ recipeId: id, labels }));
  const written = useAskedListing<WindowLabelsWritten>(
    () => desktopApi.writeWindowLabels(asked, sheet),
    { atOnce: `${JSON.stringify(asked)} ${sheet}` },
  );
  const { doing, refusal, print, save } = usePrinting(onClose, printers.readAgain, {
    print: t("recipes.print.labelsPrintFailed"),
    save: t("recipes.print.labelsSaveFailed"),
  });
  const listed = printers.listed ?? [];
  const chosen = printerChosen(listed, printer);
  const shown = written.listed;
  const document = written.isAsking ? undefined : (shown?.document ?? undefined);

  function step(id: string, direction: StepDirection): void {
    setPicks((now) =>
      now
        .map((pick) =>
          pick.id === id
            ? {
                ...pick,
                labels: Math.min(
                  LABELS.most,
                  pick.labels + (direction === StepDirection.Up ? 1 : -1),
                ),
              }
            : pick,
        )
        .filter((pick) => pick.labels > 0),
    );
  }

  if (shown === undefined && written.hasFailed) {
    return (
      <SheetPart>
        <ListingFailure message={t("recipes.print.labelsLoadFailed")} onRetry={written.readAgain} />
      </SheetPart>
    );
  }
  const printerError = printerErrorOf(refusal, printers.listed, t("recipes.print.noPrinter"));
  return (
    <>
      <SheetPart>
        <div className="print-sheet">
          <PaperPreview
            picture={shown?.preview}
            isAnswered={shown !== undefined}
            name={t("recipes.print.labelsPreview", { sheet: shown?.sheet ?? sheet })}
            caption={shown?.pageShown}
          >
            {shown === undefined || shown.sheets <= 1 ? null : (
              <div className="window-labels-pager">
                <Pager
                  kind={PagerKind.Pages}
                  at={t("recipes.print.sheetAt", { sheet: shown.sheet, sheets: shown.sheets })}
                  previousLabel={t("recipes.print.previousSheet")}
                  nextLabel={t("recipes.print.nextSheet")}
                  hasPrevious={shown.sheet > 1}
                  hasNext={shown.sheet < shown.sheets}
                  onPrevious={() => setSheet(shown.sheet - 1)}
                  onNext={() => setSheet(shown.sheet + 1)}
                />
              </div>
            )}
          </PaperPreview>
          <div className="print-sheet-fields">
            <FormatField format="window_labels" onFormat={onFormat} />
            <div className="window-labels-picks">
              <div className="window-labels-head">
                <span className="ui-label">{t("recipes.print.onTheSheet")}</span>
                <span className="window-labels-count">{shown?.countShown}</span>
              </div>
              {picks.length === 0 ? null : (
                <List label={t("recipes.print.onTheSheet")}>
                  {picks.map((pick) => (
                    <ListRow
                      key={pick.id}
                      title={pick.name}
                      badge={{ ...pick.badge, size: BadgeSize.Line }}
                    >
                      <Stepper
                        label={t("recipes.print.labelsOf", { name: pick.name })}
                        value={t("recipes.print.labelsShown", { count: pick.labels })}
                        downLabel={t("recipes.print.fewerLabels")}
                        upLabel={t("recipes.print.moreLabels")}
                        isUpDisabled={pick.labels >= LABELS.most}
                        onStep={(direction) => step(pick.id, direction)}
                      />
                    </ListRow>
                  ))}
                </List>
              )}
              <AddRecipe
                without={picks.map(({ id }) => id)}
                onAdded={(added) => setPicks((now) => [...now, { ...added, labels: 1 }])}
              />
            </div>
            <PrinterField
              label={t("recipes.print.printer")}
              printers={listed}
              onValueChange={setPrinter}
              disabled={listed.length === 0}
              {...(chosen === undefined ? {} : { value: chosen })}
              {...(printerError === undefined ? {} : { error: printerError })}
            />
            <div className="ui-field">
              <span className="ui-label" aria-hidden="true">
                {t("recipes.print.sheets")}
              </span>
              <div className="print-sheet-copies">
                <Stepper
                  label={t("recipes.print.sheets")}
                  value={t("recipes.print.copiesShown", { count: sheets })}
                  downLabel={t("recipes.print.fewerSheets")}
                  upLabel={t("recipes.print.moreSheets")}
                  isDownDisabled={sheets <= SHEETS.fewest}
                  isUpDisabled={sheets >= SHEETS.most}
                  onStep={(direction) =>
                    setSheets((now) =>
                      Math.min(
                        SHEETS.most,
                        Math.max(SHEETS.fewest, now + (direction === StepDirection.Up ? 1 : -1)),
                      ),
                    )
                  }
                />
              </div>
            </div>
            {shown?.said === null || shown?.said === undefined ? null : (
              <Callout tone={CalloutTone.Info} isCompact>
                <p>{shown.said}</p>
              </Callout>
            )}
            {refusal?.on === "sheet" ? (
              <p className="creation-form-refusal" role="alert">
                {refusal.message}
              </p>
            ) : null}
          </div>
        </div>
      </SheetPart>
      <SheetActions>
        <Button onClick={onClose}>{t("recipes.print.cancel")}</Button>
        <Button
          busy={doing === "saving" ? t("recipes.print.saving") : undefined}
          disabled={document === undefined || doing !== undefined}
          onClick={() => {
            if (document !== undefined) {
              void save(document);
            }
          }}
        >
          {t("recipes.print.save")}
        </Button>
        <Button
          variant={ButtonVariant.Primary}
          busy={doing === "printing" ? t("recipes.print.printing") : undefined}
          disabled={document === undefined || chosen === undefined || doing !== undefined}
          onClick={() => {
            if (document !== undefined && chosen !== undefined) {
              void print(document, chosen, sheets);
            }
          }}
        >
          {t("recipes.print.print")}
        </Button>
      </SheetActions>
    </>
  );
}
