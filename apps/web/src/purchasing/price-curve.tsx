import {
  ButtonSize,
  ConfirmationDialog,
  FieldType,
  InlineField,
  Popover,
  PriceChart,
  Trash2Icon,
  TriggerLook,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { OfferPrices, PurchasePrice } from "./offer-prices.ts";
import { CHART_HEIGHT, CHART_WIDTH, chartOf } from "./price-curve.ts";

/** A price as a point of the curve and its text alternative name it: `9,40 € le 12 nov. 2026`. */
export function pointName(t: TFunction, price: PurchasePrice): string {
  return t(`purchasing.article.prices.point.${price.standing}`, {
    amount: price.amount,
    day: price.day,
  });
}

/** What the points of the curve do with their price: correct its amount, or remove it. */
export type PriceChanges = {
  /** Sends the amount typed; says whether the API kept it. */
  readonly onCorrect: (price: PurchasePrice, typed: string) => Promise<boolean>;
  readonly onRemove: (price: PurchasePrice) => void;
  /** Forgets why a correction was refused, once it is put back. */
  readonly onRevert: () => void;
  /** Why the correction of a price was refused, said beside its amount. */
  readonly refusalOf: (price: PurchasePrice) => string | undefined;
};

/**
 * What a point opens: the amount of its price, corrected where it is shown, and the removal of
 * the price, which asks first.
 */
function PriceOfThePoint({
  price,
  changes,
}: {
  readonly price: PurchasePrice;
  readonly changes: PriceChanges;
}): ReactElement {
  const { t } = useTranslation();
  const { day } = price;
  const error = changes.refusalOf(price);
  return (
    <div className="price-curve-point">
      <InlineField
        label={t("purchasing.article.prices.correction", { day })}
        value={price.value}
        type={FieldType.Decimal}
        after={t("purchasing.article.prices.euro")}
        onCommit={(typed) => changes.onCorrect(price, typed)}
        onRevert={changes.onRevert}
        {...(error === undefined ? {} : { error })}
      />
      <ConfirmationDialog
        trigger={{
          label: t("purchasing.article.prices.remove"),
          icon: Trash2Icon,
          size: ButtonSize.Small,
        }}
        title={t("purchasing.article.prices.removeTitle")}
        sentence={t("purchasing.article.prices.removeSentence", {
          amount: price.amount,
          day,
        })}
        confirmLabel={t("purchasing.article.prices.removeConfirm")}
        cancelLabel={t("purchasing.article.cancel")}
        isDestructive
        onConfirm={() => changes.onRemove(price)}
      />
    </div>
  );
}

/**
 * The chart of the prices of the preferred offer, Prune A's `PriceChart`: the steps of the prices
 * in time, each labelled with its amount and its day, the last ending in its dot; each point a
 * button over its step that opens its price. The text alternative of the figure lists every price,
 * from the earliest.
 */
export function PriceCurve({
  read,
  changes,
}: {
  readonly read: OfferPrices;
  readonly changes: PriceChanges;
}): ReactElement | null {
  const { t } = useTranslation();
  const chart = chartOf(read);
  if (chart === undefined) {
    return null;
  }
  const [first, ...others] = chart.points.map((point) => {
    const { price } = point;
    const name = pointName(t, price);
    return {
      day: point.day,
      value: point.value,
      text: price.amount,
      date: price.dayOfTheYear,
      action: (
        <Popover
          trigger={{ look: TriggerLook.Point, label: name, tone: price.standing }}
          label={name}
        >
          <PriceOfThePoint price={price} changes={changes} />
        </Popover>
      ),
    };
  });
  if (first === undefined) {
    return null;
  }
  return (
    <figure className="price-curve" aria-label={t("purchasing.article.prices.curve")}>
      <PriceChart
        label={t("purchasing.article.prices.chart")}
        actionsLabel={t("purchasing.article.prices.points")}
        points={[first, ...others]}
        min={chart.min}
        max={chart.max}
        days={chart.days}
        width={CHART_WIDTH}
        height={CHART_HEIGHT}
      />
      <figcaption className="visually-hidden">
        {t("purchasing.article.prices.listed")}
        <ul>
          {chart.points.map(({ price }) => (
            <li key={price.id}>{pointName(t, price)}</li>
          ))}
        </ul>
      </figcaption>
    </figure>
  );
}
