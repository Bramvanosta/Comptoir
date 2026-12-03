import {
  ButtonSize,
  ConfirmationDialog,
  FieldType,
  InlineField,
  Popover,
  Trash2Icon,
  TriggerLook,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { OfferPrices, PurchasePrice } from "./offer-prices.ts";
import { CURVE_HEIGHT, CURVE_WIDTH, type CurvePoint, curveOf } from "./price-curve.ts";

// Above a point, the baseline of the label of its amount, clear of its round target; the baseline
// of the labels of the days.
const ABOVE_A_POINT = 25;
const LINE_OF_THE_DAYS = CURVE_HEIGHT - 6;
// The side of the round target of a point, which a finger finds: the button of `TriggerLook.Point`.
const TARGET = 40;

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

/** The labels of a point, for the eye: its amount above it, its day under the curve. */
function Labels({ point }: { readonly point: CurvePoint }): ReactElement {
  const { price, x, y } = point;
  return (
    <g data-standing={price.standing}>
      <text x={x} y={y - ABOVE_A_POINT}>
        {price.amount}
      </text>
      <text x={x} y={LINE_OF_THE_DAYS}>
        {price.dayOfTheYear}
      </text>
    </g>
  );
}

/** A point of the curve: a button named by its price, which opens it to correct or remove it. */
function Point({
  point,
  changes,
}: {
  readonly point: CurvePoint;
  readonly changes: PriceChanges;
}): ReactElement {
  const { t } = useTranslation();
  const { price, x, y } = point;
  const name = pointName(t, price);
  return (
    <foreignObject x={x - TARGET / 2} y={y - TARGET / 2} width={TARGET} height={TARGET}>
      <Popover
        trigger={{ look: TriggerLook.Point, label: name, tone: price.standing }}
        label={name}
      >
        <PriceOfThePoint price={price} changes={changes} />
      </Popover>
    </foreignObject>
  );
}

/**
 * The curve of the prices of the preferred offer, as the mockup draws it: the steps of the
 * prices in time, each point labelled with its amount and its day, the current one marked, one
 * that waits drawn open on a dashed step; each point a button that opens its price. Drawn as SVG,
 * whose places are attributes: the policy of the page refuses a style. Two drawings lie one on the
 * other: the steps and the labels, which assistive technology does not read, and the points over
 * them. The text alternative of the figure lists every price, from the earliest.
 */
export function PriceCurve({
  read,
  changes,
}: {
  readonly read: OfferPrices;
  readonly changes: PriceChanges;
}): ReactElement {
  const { t } = useTranslation();
  const curve = curveOf(read);
  const drawing = {
    viewBox: `0 0 ${curve.width} ${CURVE_HEIGHT}`,
    width: curve.width,
    height: CURVE_HEIGHT,
    "data-wide": curve.width > CURVE_WIDTH ? "" : undefined,
  };
  return (
    <figure className="price-curve" aria-label={t("purchasing.article.prices.curve")}>
      <div className="price-curve-drawing">
        <svg {...drawing} aria-hidden="true">
          {curve.counted === undefined ? null : (
            <path className="price-curve-line" d={curve.counted} />
          )}
          {curve.waiting === undefined ? null : (
            <path className="price-curve-line" data-standing="waiting" d={curve.waiting} />
          )}
          {curve.points.map((point) => (
            <Labels key={point.price.id} point={point} />
          ))}
        </svg>
        <svg {...drawing} className="price-curve-points">
          <title>{t("purchasing.article.prices.points")}</title>
          {curve.points.map((point) => (
            <Point key={point.price.id} point={point} changes={changes} />
          ))}
        </svg>
      </div>
      <figcaption className="visually-hidden">
        {t("purchasing.article.prices.listed")}
        <ul>
          {curve.points.map(({ price }) => (
            <li key={price.id}>{pointName(t, price)}</li>
          ))}
        </ul>
      </figcaption>
    </figure>
  );
}
