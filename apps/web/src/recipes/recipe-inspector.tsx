import {
  Button,
  ButtonSize,
  Callout,
  CostStack,
  Figure,
  Inspector,
  Line,
  Lines,
  SectionHeader,
  Swatch,
  Text,
  TextSize,
  TextTone,
} from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  CauseAction,
  DatedPriceOnItsPage,
  FullCostPartKind,
  ShownCause,
  ShownFullCost,
  ShownFullCostPart,
  ShownTimeOfTheSteps,
} from "../api/bindings.ts";
import { NAME_TO_LINK } from "../profitability/name-to-link.ts";
import { Path } from "../routes/paths.ts";
import type { FullCostShown } from "./full-cost.ts";

/** The colour of each part of a full cost, on its stack and on its line. */
const SWATCH_OF: Readonly<Record<FullCostPartKind, Swatch>> = {
  material: Swatch.Material,
  labour: Swatch.Labour,
  energy: Swatch.Energy,
  workshop: Swatch.Workshop,
};

/**
 * Where the button of a cause leads: the article in Articles, Appareils on the name a step holds,
 * Appareils for the price of the kWh, Établissement for a setting of the work.
 */
function useOpenTheCause(): (action: CauseAction) => void {
  const navigate = useNavigate();
  return (action) => {
    switch (action.kind) {
      case "give_price":
        void navigate(generatePath(Path.Article, { id: action.articleId }));
        return;
      case "link":
        void navigate(Path.Appliances, { state: NAME_TO_LINK(action.name) });
        return;
      case "type_setting":
        void navigate(action.setting === "kwh_price" ? Path.Appliances : Path.Venue);
        return;
      default:
        return;
    }
  };
}

/** The button of the line of a cause, named with what it acts on; none for a cause without one. */
function ButtonOfTheCause({ cause }: { readonly cause: ShownCause }): ReactElement | null {
  const { t } = useTranslation();
  const open = useOpenTheCause();
  const { action } = cause;
  const said =
    action.kind === "give_price"
      ? {
          text: t("recipes.page.cost.givePrice"),
          name: t("recipes.page.cost.givePriceTo", { name: cause.labelShown }),
        }
      : action.kind === "link"
        ? {
            text: t("recipes.page.cost.link"),
            name: t("recipes.page.cost.linkName", { name: action.name }),
          }
        : action.kind === "type_setting"
          ? {
              text: t("recipes.page.cost.typeSetting"),
              name: t("recipes.page.cost.typeSettingNamed", { name: cause.labelShown }),
            }
          : undefined;
  if (said === undefined) {
    return null;
  }
  return (
    <Button size={ButtonSize.Small} aria-label={said.name} onClick={() => open(action)}>
      {said.text}
    </Button>
  );
}

/** Each part of a full cost, a line with its swatch, its detail and its value per unit. */
function PartLines({
  parts,
  isIncomplete,
}: {
  readonly parts: readonly ShownFullCostPart[];
  readonly isIncomplete: boolean;
}): ReactElement {
  return (
    <>
      {parts.map((part) => (
        <Line
          key={part.part}
          swatch={isIncomplete && part.isIncomplete ? Swatch.Warn : SWATCH_OF[part.part]}
          label={part.labelShown}
          detail={part.detailShown}
          value={part.valueShown}
          isStruck={!part.isCounted}
        />
      ))}
    </>
  );
}

/**
 * A complete cost: the figure per unit of the yield, the batch "avant les coûts de chaque canal",
 * the stack of its parts where the core draws them, each part on its line, then the total.
 */
function CompleteCost({ cost }: { readonly cost: ShownFullCost }): ReactElement {
  const stacked = cost.parts.flatMap(({ part, share }) =>
    share === null
      ? []
      : [{ drawnStart: share.drawnStart, drawnWidth: share.drawnWidth, swatch: SWATCH_OF[part] }],
  );
  return (
    <>
      <Figure value={cost.amountShown} unit={cost.perShown} />
      <p className="recipe-inspector-text">{cost.batchSaid}</p>
      <div className="recipe-cost-stack">
        <CostStack parts={stacked} label={cost.sharesShown} />
      </div>
      <Lines>
        <PartLines parts={cost.parts} isIncomplete={false} />
        <Line label={cost.totalLabelShown} value={cost.amountShown} isTotal />
      </Lines>
    </>
  );
}

/**
 * An incomplete cost: the callout of what it is at least and why, each cause a line with its
 * button; then, in a section of their own, the parts already counted and the total at least.
 */
function IncompleteCost({ cost }: { readonly cost: ShownFullCost }): ReactElement {
  const { t } = useTranslation();
  return (
    <>
      <Callout title={cost.atLeastSaid ?? cost.costShown}>
        <p>{cost.incompleteSaid}</p>
      </Callout>
      <section className="recipe-cost-causes" aria-label={t("recipes.page.cost.missing")}>
        <Lines>
          {cost.causes.map((cause) => (
            <Line
              key={`${cause.labelShown}-${cause.detailShown}`}
              swatch={Swatch.Warn}
              label={cause.labelShown}
              detail={cause.detailShown}
            >
              <ButtonOfTheCause cause={cause} />
            </Line>
          ))}
        </Lines>
      </section>
    </>
  );
}

/** The parts an incomplete cost already counts, and its total at least. */
function CountedParts({ cost }: { readonly cost: ShownFullCost }): ReactElement {
  const { t } = useTranslation();
  return (
    <section className="recipe-inspector-section" aria-label={t("recipes.page.cost.counted")}>
      <SectionHeader title={t("recipes.page.cost.counted")} />
      <Lines>
        <PartLines parts={cost.parts} isIncomplete />
        <Line label={cost.totalLabelShown} value={cost.amountShown} isTotal />
      </Lines>
    </section>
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

/** The totals of the times of the steps and what they cost, as the core writes them, or none. */
function Times({ times }: { readonly times: readonly ShownTimeOfTheSteps[] }): ReactElement {
  const { t } = useTranslation();
  return (
    <section className="recipe-inspector-section" aria-label={t("recipes.page.cost.times")}>
      <SectionHeader title={t("recipes.page.cost.times")} />
      {times.length === 0 ? (
        <Text tone={TextTone.Muted}>{t("recipes.page.cost.noTime")}</Text>
      ) : (
        <Lines>
          {times.map((time) => (
            <Line
              key={time.labelShown}
              label={time.labelShown}
              detail={time.detailShown}
              value={time.valueShown}
            />
          ))}
        </Lines>
      )}
    </section>
  );
}

/**
 * The inspector of the page (CPT-14.3): "Coût de revient complet", per unit of the yield as a
 * figure, the batch before the costs of each channel, the stack of its four parts and each on its
 * line, labour struck through when it is left out; or, when it is incomplete, the callout of what
 * it is at least with each cause and its button, then "Ce qui est déjà compté". Then the prices
 * grown old, and "Les temps", each total with what it costs. Nothing of the cost until the core
 * answered it.
 */
export function RecipeInspector({
  fullCost,
  isCostStale,
  oldPrices = [],
  oldAfter,
}: {
  readonly fullCost: FullCostShown | undefined;
  readonly isCostStale: boolean;
  /** The prices the cost is costed at that grew old, none when none did. */
  readonly oldPrices?: readonly DatedPriceOnItsPage[];
  /** The days after which a price grows old, as the station sets them. */
  readonly oldAfter: number;
}): ReactElement {
  const { t } = useTranslation();
  const cost = fullCost?.cost;
  const isLabourLeftOut = cost?.labour === "left_out";
  const title =
    cost?.isIncomplete === true
      ? t("recipes.page.cost.incompleteTitle")
      : t("recipes.page.cost.title");
  const meta =
    cost?.isIncomplete === true
      ? t(
          isLabourLeftOut
            ? "recipes.page.cost.incompleteWithoutLabour"
            : "recipes.page.cost.incomplete",
        )
      : isLabourLeftOut
        ? t("recipes.page.cost.withoutLabour")
        : undefined;
  return (
    <Inspector label={t("recipes.page.inspector")} isFocusable>
      <section className="recipe-cost" aria-label={title}>
        <SectionHeader title={title} meta={meta} />
        {cost === undefined ? null : cost.isIncomplete ? (
          <IncompleteCost cost={cost} />
        ) : (
          <CompleteCost cost={cost} />
        )}
        {/* There before a failure, so that what it then says is announced. */}
        <p className="recipe-page-refusal" role="status">
          {isCostStale ? t("recipes.page.costStale") : ""}
        </p>
      </section>
      {cost?.isIncomplete === true ? <CountedParts cost={cost} /> : null}
      {oldPrices.length === 0 ? null : <OldPrices prices={oldPrices} days={oldAfter} />}
      {fullCost === undefined ? null : <Times times={fullCost.steps.times} />}
    </Inspector>
  );
}
