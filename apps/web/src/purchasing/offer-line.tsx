import {
  Badge,
  BadgeColour,
  Button,
  ButtonSize,
  ConfirmationDialog,
  Tag,
  TagTone,
  Trash2Icon,
  TruckIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement, Ref } from "react";
import { useTranslation } from "react-i18next";
import type { Offer } from "./article-page.ts";
import { REASONS } from "./unit-price-reasons.ts";

/**
 * What a line says under the supplier: the pack and its current price, `Plaque de 1 kg à 9,40 €`,
 * then, for an offer the core compares with the preferred one, its difference to it,
 * `5,3 % de moins`.
 */
function descriptionOf(t: TFunction, offer: Offer): string {
  const pack = offer.packStartingASentence;
  const priced =
    offer.currentPrice === null
      ? pack
      : t("purchasing.article.packAt", { pack, price: offer.currentPrice });
  const { difference } = offer;
  return difference === null
    ? priced
    : t(`purchasing.article.difference.${difference.way}`, {
        description: priced,
        percent: difference.percent,
      });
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
 * An offer as a line: the badge of a supplier, its name, its pack and its current price, its unit
 * price in a pill, or why it has none; then, for the preferred offer, the tag that says so and the
 * frame of the line, for another, the button that makes it the preferred one; and the bin, which
 * asks before it deletes.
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
    <li
      className="offer-line"
      data-preferred={offer.isPreferred ? "" : undefined}
      tabIndex={-1}
      ref={ref}
    >
      <Badge colour={BadgeColour.TypeFournisseur} icon={TruckIcon} />
      <span className="offer-line-names">
        <strong>{offer.supplier.name}</strong>
        <span className="offer-line-kind">{descriptionOf(t, offer)}</span>
      </span>
      <span
        className="offer-line-price"
        data-unpriced={unitPrice.outcome === "priced" ? undefined : ""}
      >
        {unitPrice.outcome === "priced" ? (
          unitPrice.shown
        ) : (
          <Tag tone={TagTone.Warn}>{t(REASONS[unitPrice.reason])}</Tag>
        )}
      </span>
      <span className="offer-line-actions">
        {offer.isPreferred ? (
          <Tag tone={TagTone.Good}>{t("purchasing.article.preferred")}</Tag>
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
          }}
          title={t("purchasing.article.deleteOfferTitle")}
          sentence={t("purchasing.article.deleteOfferSentence", { offer: named })}
          confirmLabel={t("purchasing.article.deleteOffer")}
          cancelLabel={t("purchasing.article.cancel")}
          isDestructive
          onConfirm={onDelete}
        />
      </span>
    </li>
  );
}
