import {
  BadgeSize,
  Button,
  ButtonVariant,
  Callout,
  CalloutTone,
  Field,
  List,
  ListRow,
  Pager,
  PagerKind,
  PrinterField,
  printerChosen,
  RowTone,
  SheetActions,
  SheetPart,
  StepDirection,
  Stepper,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  PrinterShown,
  ProductLabelsOfARecipe,
  ProductLabelsOfARecipeShown,
  ProductLabelsWritten,
} from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import {
  FormatField,
  PaperPreview,
  type PrintFormat,
  printerErrorOf,
  usePrinting,
} from "./print-sheet-parts.tsx";
import { AddRecipe, type RecipeOnTheSheet } from "./window-labels.tsx";
import "./product-labels.css";
import "./window-labels.css";

/** The labels of a recipe, as the core accepts them. */
const MOST_LABELS = 99;

/**
 * A recipe on the sheet with its number of labels: none until the core said what it starts at,
 * the pieces of its batch at most what is left of the sheet (AL, choice 28), and that number once
 * said, `startedAt`, which asks nothing again while it is kept.
 */
type Pick = RecipeOnTheSheet & {
  readonly labels: number | null;
  readonly startedAt?: number;
};

/** What the core answered: the sheets written, or the day typed refused. */
type Outcome =
  | { readonly written: ProductLabelsWritten; readonly madeRefused?: never }
  | { readonly madeRefused: string; readonly written?: never };

/** The labels each recipe asks for, none for a recipe whose start the core has not said. */
function askedOf(picks: readonly Pick[]): ProductLabelsOfARecipe[] {
  return picks.map(({ id, labels }) => ({ recipeId: id, labels }));
}

/** The key of what is asked: a recipe at the labels the core started it at asks nothing again. */
function keyOf(picks: readonly Pick[], made: string | null, sheet: number): string {
  const labels = picks.map(({ id, labels, startedAt }) => [
    id,
    labels === startedAt ? null : labels,
  ]);
  return JSON.stringify([labels, made, sheet]);
}

/**
 * "Fait le": the day the batch was made, typed in French as every day, today by default as the
 * core says it; sent with Return or on leaving the field, the core reading it, its refusal said
 * under the field.
 */
function MadeField({
  shown,
  error,
  onMade,
}: {
  readonly shown: string | undefined;
  readonly error: string | undefined;
  readonly onMade: (typed: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState<string | undefined>(undefined);
  // A day the core took is shown as it writes it, the text typed let go.
  useEffect(() => {
    if (shown !== undefined) {
      setTyped(undefined);
    }
  }, [shown]);
  const text = typed ?? shown ?? "";
  const send = () => {
    if (typed !== undefined && typed !== shown) {
      onMade(typed);
    }
  };
  return (
    <form
      noValidate
      className="product-labels-made"
      onSubmit={(event: SubmitEvent<HTMLFormElement>) => {
        event.preventDefault();
        send();
      }}
    >
      <Field
        label={t("recipes.print.made")}
        value={text}
        onValueChange={setTyped}
        onBlur={send}
        {...(error === undefined ? {} : { error })}
      />
    </form>
  );
}

/** The row of a recipe as the core shows it, when it answered for the recipes of now. */
function rowOf(
  written: ProductLabelsWritten | undefined,
  id: string,
): ProductLabelsOfARecipeShown | undefined {
  return written?.recipes.find((row) => row.recipeId === id);
}

/**
 * The format "Étiquettes produit" of the sheet "Imprimer" (CPT-26.12, `AL-imprimer-produit`,
 * `AL-R-declaration-courte`, `AL-M8-deux-feuilles`): the sheet of the labels as the core drew it,
 * its cuts marked, what a sheet is under it, and a pager once there are more sheets; on the right
 * "Format", "Sur la feuille" with the count the core writes, each recipe with its number of labels
 * and what the core says under its name, the tab's recipe first at the pieces of its batch,
 * "Ajouter une recette", which adds one at what the core starts it at (AL, choice 28), "Fait le",
 * "Imprimante", then what the sheet says before printing, as the core writes it. A recipe brought
 * to no label leaves the sheet; one whose label does not fit stays at 0, flagged, its labels not
 * raised. The labels are written again on every change.
 */
export function ProductLabelsForm({
  recipe,
  onFormat,
  onClose,
}: {
  readonly recipe: RecipeOnTheSheet;
  readonly onFormat: (format: PrintFormat) => void;
  readonly onClose: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [picks, setPicks] = useState<readonly Pick[]>([{ ...recipe, labels: null }]);
  const [sheet, setSheet] = useState(1);
  const [made, setMade] = useState<string | null>(null);
  const [printer, setPrinter] = useState<string | undefined>(undefined);
  const printers = useAskedListing<PrinterShown[]>(() => desktopApi.listPrinters());
  const outcome = useAskedListing<Outcome>(
    async () => {
      const done = await answerOrError(desktopApi.writeProductLabels(askedOf(picks), made, sheet));
      if (done.error === undefined) {
        return { written: done.data };
      }
      if (done.error.kind === "invalid_input" && refusedArgument(done.error.data) === "made") {
        return {
          madeRefused: t(
            done.error.data.reason === "empty"
              ? "recipes.print.madeMissing"
              : "recipes.print.madeUnread",
          ),
        };
      }
      return undefined;
    },
    { atOnce: keyOf(picks, made, sheet) },
  );
  // The sheets last written, kept while the day typed is refused.
  const lastWritten = useRef<ProductLabelsWritten | undefined>(undefined);
  if (outcome.listed?.written !== undefined) {
    lastWritten.current = outcome.listed.written;
  }
  const shown = lastWritten.current;
  const madeRefused = outcome.listed?.madeRefused;
  const { doing, refusal, print, save } = usePrinting(onClose, printers.readAgain, {
    print: t("recipes.print.labelsPrintFailed"),
    save: t("recipes.print.labelsSaveFailed"),
  });
  const listed = printers.listed ?? [];
  const chosen = printerChosen(listed, printer);
  const document =
    outcome.isAsking || madeRefused !== undefined ? undefined : (shown?.document ?? undefined);

  // The labels the core started each recipe just added at, taken as its own.
  const answered = outcome.isAsking ? undefined : outcome.listed?.written;
  useEffect(() => {
    if (answered === undefined) {
      return;
    }
    setPicks((now) =>
      now.some((pick) => pick.labels === null)
        ? now.map((pick) => {
            const row = answered.recipes.find((one) => one.recipeId === pick.id);
            return pick.labels === null && row !== undefined
              ? { ...pick, labels: row.labels, startedAt: row.labels }
              : pick;
          })
        : now,
    );
  }, [answered]);

  function step(id: string, direction: StepDirection): void {
    setPicks((now) =>
      now.flatMap((pick) => {
        if (pick.id !== id) {
          return [pick];
        }
        const row = rowOf(shown, id);
        const labels =
          (pick.labels ?? row?.labels ?? 0) + (direction === StepDirection.Up ? 1 : -1);
        const keeps = labels > 0 || (labels === 0 && row?.doesNotFit === true);
        return keeps ? [{ ...pick, labels: Math.min(MOST_LABELS, labels) }] : [];
      }),
    );
  }

  if (shown === undefined && outcome.hasFailed) {
    return (
      <SheetPart>
        <ListingFailure message={t("recipes.print.labelsLoadFailed")} onRetry={outcome.readAgain} />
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
            name={t("recipes.print.productLabelsPreview", { sheet: shown?.sheet ?? sheet })}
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
            <FormatField format="product_labels" onFormat={onFormat} />
            <div className="window-labels-picks">
              <div className="window-labels-head">
                <span className="ui-label">{t("recipes.print.onTheSheet")}</span>
                <span className="window-labels-count">{shown?.countShown}</span>
              </div>
              {picks.length === 0 ? null : (
                <List label={t("recipes.print.onTheSheet")}>
                  {picks.map((pick) => {
                    const row = rowOf(shown, pick.id);
                    const labels = pick.labels ?? row?.labels;
                    const doesNotFit = row?.doesNotFit === true;
                    return (
                      <ListRow
                        key={pick.id}
                        title={pick.name}
                        badge={{ ...pick.badge, size: BadgeSize.Line }}
                        isFlagged={doesNotFit}
                        {...(row?.shown === null || row?.shown === undefined
                          ? {}
                          : {
                              subtitle: row.shown,
                              subtitleTone: doesNotFit ? RowTone.Warn : RowTone.Plain,
                            })}
                      >
                        <Stepper
                          label={t("recipes.print.labelsOf", { name: pick.name })}
                          value={
                            labels === undefined
                              ? ""
                              : t("recipes.print.labelsShown", { count: labels })
                          }
                          downLabel={t("recipes.print.fewerLabels")}
                          upLabel={t("recipes.print.moreLabels")}
                          isUpDisabled={labels === undefined || labels >= MOST_LABELS || doesNotFit}
                          isDownDisabled={labels === undefined}
                          onStep={(direction) => step(pick.id, direction)}
                        />
                      </ListRow>
                    );
                  })}
                </List>
              )}
              <AddRecipe
                without={picks.map(({ id }) => id)}
                onAdded={(added) => setPicks((now) => [...now, { ...added, labels: null }])}
              />
            </div>
            <MadeField
              shown={shown?.madeShown}
              error={madeRefused}
              onMade={(typed) => setMade(typed)}
            />
            <PrinterField
              label={t("recipes.print.printer")}
              printers={listed}
              onValueChange={setPrinter}
              disabled={listed.length === 0}
              {...(chosen === undefined ? {} : { value: chosen })}
              {...(printerError === undefined ? {} : { error: printerError })}
            />
            {shown === undefined || shown.said.length === 0 ? null : (
              <Callout tone={CalloutTone.Info} isCompact>
                {shown.said.map((sentence) => (
                  <p key={sentence}>{sentence}</p>
                ))}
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
              void print(document, chosen, 1);
            }
          }}
        >
          {t("recipes.print.print")}
        </Button>
      </SheetActions>
    </>
  );
}
