import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import { Path } from "../routes/paths.ts";
import { nameOfComponent } from "./component-line.tsx";
import type { RecipeShown } from "./recipe-page.ts";

type Cost = RecipeShown["cost"];
type Missing = Cost["missing"][number];
type Line = Cost["lines"][number];

/** How many colours the parts of the bar take in turn: the tokens `--seg-1` to `--seg-4`. */
const COLOURS_OF_THE_BAR = 4;

type Share = NonNullable<Extract<Line, { readonly outcome: "priced" }>["share"]>;

/**
 * A part of the cost: the line of a component that has a cost and a share of the total, with the
 * name of its component.
 */
type Part = {
  readonly id: string;
  readonly name: string;
  readonly costShown: string;
  readonly share: Share;
};

/**
 * The parts of the cost, in the order of the components: a line that misses has none, and none has
 * one when the total is nothing.
 */
function partsOf({ recipe, cost }: RecipeShown): readonly Part[] {
  const nameOf = new Map(
    recipe.components.map((component) => [component.id, nameOfComponent(component)]),
  );
  return cost.lines.flatMap((line) =>
    line.outcome === "priced" && line.share !== null
      ? [
          {
            id: line.componentId,
            name: nameOf.get(line.componentId) ?? "",
            costShown: line.costShown,
            share: line.share,
          },
        ]
      : [],
  );
}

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
      {parts.map(({ id, share }, place) => (
        <rect
          key={id}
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
 * That the cost is incomplete, and what it misses: each article a link to its page, then what the
 * core says of it, the reason and the nested recipes it is in.
 */
function MissingNotice({ missing }: { readonly missing: readonly Missing[] }): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="recipe-cost-missing">
      <p>{t("recipes.page.cost.incomplete")}</p>
      <ul>
        {missing.map((item) => (
          <li key={`${item.article.id}-${item.saidShown}`}>
            <Link to={generatePath(Path.Article, { id: item.article.id })}>
              {item.article.name}
            </Link>
            {t("recipes.page.cost.missing.said", { said: item.saidShown })}
          </li>
        ))}
      </ul>
    </div>
  );
}

/**
 * The material cost beside the components: per unit of the yield, large, and for the batch; an at
 * least when it is incomplete, with what it misses; the bar of what each component weighs, and
 * its legend with the amount of each.
 */
export function RecipeCostCard({
  shown,
  isCostStale,
}: {
  readonly shown: RecipeShown;
  readonly isCostStale: boolean;
}): ReactElement {
  const { t } = useTranslation();
  const { cost } = shown;
  const parts = partsOf(shown);
  return (
    <section className="recipe-cost" aria-labelledby="cost-heading">
      <div className="recipe-cost-head">
        <h2 id="cost-heading" className="ui-label">
          {t("recipes.page.cost.title")}
        </h2>
        <span className="recipe-cost-batch">
          {t("recipes.page.cost.batch", { amount: cost.totalShown })}
        </span>
      </div>
      <p className="recipe-cost-per-unit">
        {cost.atLeastShown === null ? null : <small>{cost.atLeastShown} </small>}
        {cost.perUnitShown} <small>{cost.perShown}</small>
      </p>
      {parts.length === 0 ? null : (
        <>
          <CostBar parts={parts} sharesShown={cost.sharesShown} />
          <ul className="recipe-cost-legend">
            {parts.map(({ id, name, costShown }, place) => (
              <li key={id}>
                <b data-part={(place % COLOURS_OF_THE_BAR) + 1} />
                <span>{name}</span>
                <span className="recipe-cost-amount">{costShown}</span>
              </li>
            ))}
          </ul>
        </>
      )}
      {cost.isIncomplete ? <MissingNotice missing={cost.missing} /> : null}
      {/* There before a failure, so that what it then says is announced. */}
      <p className="recipe-page-refusal" role="status">
        {isCostStale ? t("recipes.page.costStale") : ""}
      </p>
    </section>
  );
}
