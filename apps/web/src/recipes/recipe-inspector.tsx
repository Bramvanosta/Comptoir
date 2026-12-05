import {
  Button,
  ButtonSize,
  Callout,
  Figure,
  Inspector,
  Line,
  Text,
  TextSize,
  TextTone,
} from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type { DatedPriceOnItsPage } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import type { RecipeShown } from "./recipe-page.ts";

type Cost = RecipeShown["cost"];
type Missing = Cost["missing"][number];
type Part = Cost["parts"][number];

/** How many colours the parts of the bar take in turn: the tokens `--seg-1` to `--seg-4`. */
const COLOURS_OF_THE_BAR = 4;

/**
 * The bar of what each component weighs in the cost, one part per priced line, where the core
 * draws it; named for assistive technology by the shares as the core says them. Drawn as SVG,
 * whose widths are attributes: the policy of the page refuses a style.
 */
function CostBar({
  parts,
  sharesShown,
}: {
  readonly parts: readonly Part[];
  readonly sharesShown: string;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <svg
      className="recipe-cost-bar"
      role="img"
      aria-label={t("recipes.page.cost.bar", { shares: sharesShown })}
      viewBox="0 0 100 10"
      preserveAspectRatio="none"
    >
      {parts.map(({ componentId, share }, place) => (
        <rect
          key={componentId ?? "others"}
          x={share.drawnStart}
          y={0}
          width={share.drawnWidth}
          height={10}
          data-part={(place % COLOURS_OF_THE_BAR) + 1}
        />
      ))}
    </svg>
  );
}

/**
 * Each article the cost misses, a line of its own: its name, what the core says of it, the
 * reason and the nested recipes it is in, and "Donner un prix", which opens it in Articles.
 */
function MissingArticles({ missing }: { readonly missing: readonly Missing[] }): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  return (
    <ul className="recipe-cost-missing" aria-label={t("recipes.page.cost.missing")}>
      {missing.map((item) => (
        <li key={`${item.article.id}-${item.saidShown}`}>
          <Line label={item.article.name} detail={item.saidShown}>
            <Button
              size={ButtonSize.Small}
              aria-label={t("recipes.page.cost.givePriceTo", { name: item.article.name })}
              onClick={() => void navigate(generatePath(Path.Article, { id: item.article.id }))}
            >
              {t("recipes.page.cost.givePrice")}
            </Button>
          </Line>
        </li>
      ))}
    </ul>
  );
}

/**
 * The cost per unit at the head of the inspector: the figure, large; or, when it is incomplete,
 * the callout of what it is at least, the reason under it, then each article it misses.
 */
function PerUnit({ cost }: { readonly cost: Cost }): ReactElement {
  const { t } = useTranslation();
  if (cost.atLeastShown === null) {
    return <Figure value={cost.perUnitShown} unit={cost.perShown} />;
  }
  return (
    <>
      <Callout
        title={
          <span className="recipe-cost-at-least">
            {cost.atLeastShown} {cost.perUnitShown} {cost.perShown}
          </span>
        }
      >
        <p>{t("recipes.page.cost.incompleteExplanation")}</p>
      </Callout>
      <MissingArticles missing={cost.missing} />
    </>
  );
}

/**
 * "Prix anciens" (mockup Prix-ancien-recette): each price the cost is costed at that grew old, a
 * line of its own, the square of a warning before its name and the recipe it is in, its day and
 * its age; "Relever", which opens its article to take the price of the day. The cost counts them
 * as they are, which the part says under them, with the days a price takes to grow old.
 */
function OldPrices({
  prices,
  days,
}: {
  readonly prices: readonly DatedPriceOnItsPage[];
  readonly days: number;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  return (
    <section className="recipe-inspector-part" aria-labelledby="old-prices-heading">
      <h2 id="old-prices-heading" className="recipe-inspector-heading">
        {t("recipes.page.cost.oldPrices")} <small>{prices.length}</small>
      </h2>
      <ul className="recipe-cost-missing" aria-label={t("recipes.page.cost.oldPrices")}>
        {prices.map((price) => (
          <li key={`${price.componentId}-${price.article.id}-${price.throughShown ?? ""}`}>
            <Line
              label={
                price.throughShown === null
                  ? price.article.name
                  : t("recipes.page.cost.oldPriceThrough", {
                      name: price.article.name,
                      through: price.throughShown,
                    })
              }
              detail={t("recipes.page.cost.oldPriceAge", {
                day: price.dayShown,
                count: price.daysOld,
              })}
            >
              <Button
                size={ButtonSize.Small}
                aria-label={t("recipes.page.cost.takePriceOf", { name: price.article.name })}
                onClick={() => void navigate(generatePath(Path.Article, { id: price.article.id }))}
              >
                {t("recipes.page.cost.takePrice")}
              </Button>
            </Line>
          </li>
        ))}
      </ul>
      <Text size={TextSize.Small} tone={TextTone.Muted}>
        {t("recipes.page.cost.oldPricesCounted", { count: days })}
      </Text>
    </section>
  );
}

/** The totals of the times of the steps, as the core writes them, or that no step has a time. */
function Times({ totals }: { readonly totals: string | null }): ReactElement {
  const { t } = useTranslation();
  return (
    <section className="recipe-inspector-part" aria-labelledby="times-heading">
      <h2 id="times-heading" className="recipe-inspector-heading">
        {t("recipes.page.cost.times")}
      </h2>
      <Text tone={TextTone.Muted}>{totals ?? t("recipes.page.cost.noTime")}</Text>
    </section>
  );
}

/**
 * The inspector of the page (CPT-25.17), its version of M1: "Coût matière", per unit of the yield
 * as a figure and for the batch, an at least in a callout when it is incomplete, with each article
 * it misses; the bar of what each component weighs, and its legend with the amount of each; then
 * "Les temps", the totals of the times of the steps as the core writes them.
 */
export function RecipeInspector({
  shown,
  isCostStale,
  stepTotals,
  oldPrices = [],
  oldAfter,
}: {
  readonly shown: RecipeShown;
  readonly isCostStale: boolean;
  /** The totals of the times of the steps, read again with the steps. */
  readonly stepTotals: string | null;
  /** The prices the cost is costed at that grew old, none when none did. */
  readonly oldPrices?: readonly DatedPriceOnItsPage[];
  /** The days after which a price grows old, as the station sets them. */
  readonly oldAfter: number;
}): ReactElement {
  const { t } = useTranslation();
  const { cost } = shown;
  const { parts } = cost;
  return (
    <Inspector label={t("recipes.page.inspector")}>
      <section className="recipe-cost" aria-labelledby="cost-heading">
        <h2 id="cost-heading" className="recipe-inspector-heading">
          {t("recipes.page.cost.title")}
          {cost.isIncomplete ? <small> {t("recipes.page.cost.incomplete")}</small> : null}
        </h2>
        <PerUnit cost={cost} />
        <Text size={TextSize.Small} tone={TextTone.Muted}>
          {t("recipes.page.cost.batch", { amount: cost.totalShown })}
        </Text>
        {parts.length === 0 ? null : (
          <>
            <CostBar parts={parts} sharesShown={cost.sharesShown} />
            <ul className="recipe-cost-legend" aria-label={t("recipes.page.cost.legend")}>
              {parts.map(({ componentId, name, costShown }, place) => (
                <li key={componentId ?? "others"}>
                  <b data-part={(place % COLOURS_OF_THE_BAR) + 1} />
                  <span>{name}</span>
                  <span className="recipe-cost-amount">{costShown}</span>
                </li>
              ))}
            </ul>
          </>
        )}
        {/* There before a failure, so that what it then says is announced. */}
        <p className="recipe-page-refusal" role="status">
          {isCostStale ? t("recipes.page.costStale") : ""}
        </p>
      </section>
      {oldPrices.length === 0 ? null : <OldPrices prices={oldPrices} days={oldAfter} />}
      <Times totals={stepTotals} />
    </Inspector>
  );
}
