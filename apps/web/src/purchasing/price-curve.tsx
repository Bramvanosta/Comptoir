import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  Popover,
  PriceChart,
  Trash2Icon,
  TriggerLook,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type ReactNode, type SubmitEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type { OfferPrices, PurchasePrice } from "./offer-prices.ts";
import { CHART_HEIGHT, CHART_WIDTH, chartOf, Period } from "./price-curve.ts";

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
 * What a point opens, Prune A's popover of a price: its day as its title, its amount before tax,
 * which "Enregistrer" or Enter sends as typed, and the removal of the price, behind its banner. An
 * amount the core refuses is said under it; once the core kept it, the popover closes.
 */
export function PriceOfThePoint({
  price,
  changes,
  onCorrected,
}: {
  readonly price: PurchasePrice;
  readonly changes: PriceChanges;
  readonly onCorrected: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { day } = price;
  const [typed, setTyped] = useState(price.value);
  const [isSending, setIsSending] = useState(false);
  const error = changes.refusalOf(price);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    setIsSending(true);
    const isKept = await changes.onCorrect(price, typed);
    setIsSending(false);
    if (isKept) {
      onCorrected();
    }
  }

  return (
    <form className="price-curve-point" noValidate onSubmit={submit}>
      <p className="article-popover-title" aria-hidden="true">
        {t("purchasing.article.prices.pointTitle", { day })}
      </p>
      <div className="article-figure-field">
        <Field
          label={t("purchasing.article.prices.correction")}
          type={FieldType.Decimal}
          value={typed}
          onValueChange={setTyped}
          after={t("purchasing.article.prices.euro")}
          required
          {...(error === undefined ? {} : { error })}
        />
      </div>
      <div className="price-curve-point-actions">
        <Button variant={ButtonVariant.Plain} onClick={() => changes.onRemove(price)}>
          <Trash2Icon aria-hidden />
          {t("purchasing.article.prices.remove")}
        </Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("purchasing.article.prices.saving") : undefined}
        >
          {t("purchasing.article.prices.save")}
        </Button>
      </div>
    </form>
  );
}

/** The price whose correction is open, one at a time, and where it was opened from. */
export type OpenedPrice = {
  readonly id: string;
  /** The point of the chart, or another control of the section, which the popover is placed by. */
  readonly from: "chart" | "section";
};

/**
 * The chart of the prices of the preferred offer over a period, Prune A's `PriceChart` as Bram
 * validated it at the acceptance of 0.1.0-rc.5: the steps of the prices in the unit of the
 * figure, the current price, the lowest and the highest labelled; each change a point, a button
 * over its step that opens its price, whose tooltip says its day and its amount. The text
 * alternative of the figure lists every price, from the earliest.
 */
export function PriceCurve({
  read,
  period,
  changes,
  opened,
  onOpened,
}: {
  readonly read: OfferPrices;
  readonly period: Period;
  readonly changes: PriceChanges;
  readonly opened: OpenedPrice | undefined;
  readonly onOpened: (opened: OpenedPrice | undefined) => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const chart = chartOf(read, period);
  if (chart === undefined) {
    return null;
  }
  const per = read.per;
  const [first, ...others] = chart.points.map((point) => {
    const { price } = point;
    const name = pointName(t, price);
    return {
      day: point.day,
      value: point.value,
      text: price.shown,
      isCarried: point.isCarried,
      ...(point.isCarried
        ? {}
        : {
            tip: (
              <>
                {`${price.day}, `}
                <b>{price.shown}</b>
                {per === null ? null : ` ${t("purchasing.article.prices.per", { unit: per })}`}
              </>
            ),
            action: (
              <Popover
                trigger={{ look: TriggerLook.Point, label: name, tone: price.standing }}
                label={name}
                open={opened?.id === price.id && opened.from === "chart"}
                onOpenChange={(isOpen) => {
                  onOpened(isOpen ? { id: price.id, from: "chart" } : undefined);
                  // A correction refused and left is put back.
                  if (!isOpen) {
                    changes.onRevert();
                  }
                }}
              >
                <PriceOfThePoint
                  price={price}
                  changes={changes}
                  onCorrected={() => onOpened(undefined)}
                />
              </Popover>
            ),
          }),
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
        tipHint={t("purchasing.article.prices.tipHint")}
        lowestWord={t("purchasing.article.prices.lowest")}
        highestWord={t("purchasing.article.prices.highest")}
        points={[first, ...others]}
        current={chart.current}
        days={chart.days}
        today={chart.today}
        ticks={chart.ticks}
        width={CHART_WIDTH}
        height={CHART_HEIGHT}
      />
      <figcaption className="visually-hidden">
        {t("purchasing.article.prices.listed")}
        <ul>
          {read.prices.map((price) => (
            <li key={price.id}>{pointName(t, price)}</li>
          ))}
        </ul>
      </figcaption>
    </figure>
  );
}

/**
 * The prices of an offer drawn alone, Prune A's `PriceChart` as the inspector of an article draws
 * it (decided by Bram on 2026-12-05) without a point that opens its price: only the current price,
 * the lowest and the highest carry an amount, the axis marks four days at most. Its title before
 * the chart (`children`); the text alternative lists every price, from the earliest. The page of a
 * supplier in the report draws it (CPT-15.12), and the comparison of the offers of an article
 * (CPT-15.1). Nothing for an offer without a price.
 */
export function PricesDrawn({
  prices,
  label,
  width,
  height,
  className,
  children,
}: {
  readonly prices: OfferPrices;
  /** What the chart shows, its accessible name. */
  readonly label: string;
  readonly width: number;
  readonly height: number;
  readonly className: string;
  readonly children?: ReactNode;
}): ReactElement | null {
  const { t } = useTranslation();
  const chart = chartOf(prices, Period.All, width);
  if (chart === undefined) {
    return null;
  }
  const [first, ...others] = chart.points.map((point) => ({
    day: point.day,
    value: point.value,
    text: point.price.shown,
    isCarried: point.isCarried,
  }));
  if (first === undefined) {
    return null;
  }
  return (
    <figure className={className}>
      {children}
      <PriceChart
        label={label}
        lowestWord={t("purchasing.article.prices.lowest")}
        highestWord={t("purchasing.article.prices.highest")}
        points={[first, ...others]}
        current={chart.current}
        days={chart.days}
        today={chart.today}
        ticks={chart.ticks}
        width={width}
        height={height}
      />
      <figcaption className="visually-hidden">
        <ul>
          {prices.prices.map((price) => (
            <li key={price.id}>{pointName(t, price)}</li>
          ))}
        </ul>
      </figcaption>
    </figure>
  );
}
