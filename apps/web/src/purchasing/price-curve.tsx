import {
  Button,
  ButtonType,
  ButtonVariant,
  ConfirmationDialog,
  Field,
  FieldType,
  Popover,
  PriceChart,
  Trash2Icon,
  TriggerLook,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useState } from "react";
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
 * What a point opens, Prune A's popover of a price: its day as its title, its amount before tax,
 * which "Enregistrer" or Enter sends as typed, and the removal of the price, which asks first. An
 * amount the core refuses is said under it; once the core kept it, the popover closes.
 */
function PriceOfThePoint({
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
        <ConfirmationDialog
          trigger={{
            label: t("purchasing.article.prices.remove"),
            icon: Trash2Icon,
            variant: ButtonVariant.Plain,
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
  // The price whose point is open, one at a time.
  const [opened, setOpened] = useState<string | undefined>(undefined);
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
          open={opened === price.id}
          onOpenChange={(isOpen) => {
            setOpened(isOpen ? price.id : undefined);
            // A correction refused and left is put back.
            if (!isOpen) {
              changes.onRevert();
            }
          }}
        >
          <PriceOfThePoint
            price={price}
            changes={changes}
            onCorrected={() => setOpened(undefined)}
          />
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
