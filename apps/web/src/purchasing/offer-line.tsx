import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonVariant,
  ConfirmationDialog,
  ListRow,
  Rate,
  RateTone,
  Trash2Icon,
  TruckIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement, ReactNode, Ref } from "react";
import { useTranslation } from "react-i18next";
import type { Offer } from "./article-page.ts";
import { REASONS } from "./unit-price-reasons.ts";

/**
 * What a line says under the supplier: the pack and its current price, `Plaque de 1 kg à 9,40 €`,
 * then, on a line of its own, for an offer the core compares with the preferred one, its
 * difference to it in euros and in percent, `0,50 € de moins par kg (5,3 %)`: in the tone of an
 * alert when it costs more, of a good outcome when it costs less. Every word read, never cut.
 */
function descriptionOf(t: TFunction, offer: Offer): ReactNode {
  const pack = offer.packStartingASentence;
  const priced =
    offer.currentPrice === null
      ? pack
      : t("purchasing.article.packAt", { pack, price: offer.currentPrice });
  const { difference } = offer;
  if (difference === null) {
    return priced;
  }
  const { way } = difference;
  return (
    <>
      {priced}
      {"\n"}
      <span className="offer-difference" data-way={way}>
        {way === "same"
          ? t("purchasing.article.difference.same")
          : t(`purchasing.article.difference.${way}`, {
              amount: difference.amount,
              per: difference.per,
              percent: difference.percent,
            })}
      </span>
    </>
  );
}

export type OfferLineProps = {
  readonly offer: Offer;
  /** The offer being made the preferred one, if any. */
  readonly isChoosing: boolean;
  readonly onChoose: () => void;
  readonly onDelete: () => void;
  /** The line, which takes the focus when its offer becomes the preferred one. */
  readonly ref?: Ref<HTMLLIElement>;
};

/**
 * An offer as a row of Prune A's `List`: the badge of a supplier, its name, its pack, its current
 * price and its difference to the preferred offer, and why it has no unit price when it has none;
 * then, for the preferred offer, the pill that says so and the row selected, for another, the
 * button that makes it the preferred one; and the bin, which asks before it deletes.
 */
export function OfferLine({
  offer,
  isChoosing,
  onChoose,
  onDelete,
  ref,
}: OfferLineProps): ReactElement {
  const { t } = useTranslation();
  const { unitPrice } = offer;
  const named = t("purchasing.articles.offer", { supplier: offer.supplier.name, pack: offer.pack });
  return (
    <ListRow
      badge={{ colour: BadgeColour.TypeFournisseur, icon: TruckIcon }}
      title={offer.supplier.name}
      subtitle={descriptionOf(t, offer)}
      isWrapped
      isSelected={offer.isPreferred}
      {...(ref === undefined ? {} : { ref })}
    >
      {unitPrice.outcome === "priced" ? null : (
        <Rate tone={RateTone.Warn}>{t(REASONS[unitPrice.reason])}</Rate>
      )}
      {offer.isPreferred ? (
        <Rate tone={RateTone.Good}>{t("purchasing.article.preferred")}</Rate>
      ) : (
        <Button
          size={ButtonSize.Small}
          aria-label={t("purchasing.article.chooseNamed", { offer: named })}
          busy={isChoosing ? t("purchasing.article.choosing") : undefined}
          onClick={onChoose}
        >
          {t("purchasing.article.choose")}
        </Button>
      )}
      <ConfirmationDialog
        trigger={{
          label: t("purchasing.article.deleteOfferNamed", { offer: named }),
          icon: Trash2Icon,
          isLabelHidden: true,
          size: ButtonSize.Small,
          variant: ButtonVariant.Quiet,
        }}
        title={t("purchasing.article.deleteOfferTitle")}
        sentence={t("purchasing.article.deleteOfferSentence", { offer: named })}
        confirmLabel={t("purchasing.article.deleteOffer")}
        cancelLabel={t("purchasing.article.cancel")}
        isDestructive
        onConfirm={onDelete}
      />
    </ListRow>
  );
}
