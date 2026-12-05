import { LockIcon, Menu, type MenuItem, PencilIcon, TriggerLook } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { Named, ShownOffer } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { detailLineOf, OfferTags, tagsOf } from "../purchasing/offer-details.tsx";
import { type Asked, type OffersAndVariants, VariantChoice } from "./variant-choice.tsx";

// The entry of the menu that goes back to the preferred offer of the article.
const PREFERRED = "preferred";

/** The unit price of an offer as the menu writes it at the end of its entry. */
function figureOf(t: TFunction, offer: ShownOffer): string {
  return offer.unitPrice.outcome === "priced"
    ? offer.unitPrice.shown
    : t("recipes.page.offer.withoutPrice");
}

/** The entries of the menu: the preferred offer of the article first, then each of its offers. */
function itemsOf(
  t: TFunction,
  offers: readonly ShownOffer[],
  offerId: string | null,
): readonly MenuItem[] {
  const preferred = offers.find((offer) => offer.isPreferred);
  return [
    {
      value: PREFERRED,
      label: t("recipes.page.offer.preferred"),
      isChecked: offerId === null,
      ...(preferred === undefined
        ? {}
        : {
            figure: figureOf(t, preferred),
            detail: t("recipes.page.offer.today", { supplier: preferred.supplier.name }),
          }),
    },
    ...offers.map((offer, index) => {
      const detail = detailLineOf(t, offer.details);
      return {
        value: offer.id,
        label: t("recipes.page.offer.named", { supplier: offer.supplier.name, pack: offer.pack }),
        figure: figureOf(t, offer),
        isChecked: offer.id === offerId,
        isSeparated: index === 0,
        ...(detail === undefined ? {} : { detail }),
      };
    }),
  ];
}

export type OfferChoiceProps = {
  /** The article of the line, whose offers the menu lists. */
  readonly articleId: string;
  /** The name of the article, as the trigger is named for assistive technology. */
  readonly name: string;
  /** The offer the line is pinned on, `null` for the preferred one of the article. */
  readonly offerId: string | null;
  /** The variant of its article the line asks for, `null` for any. */
  readonly variant: Named | null;
  /**
   * An offer was chosen, `null` for the preferred one, or a variant for an article with variants:
   * sends it, and says whether it was made.
   */
  readonly onChoose: (asked: Partial<Asked>) => Promise<boolean>;
  /** Whether the details of the offer the line is pinned on are shown under its subtitle. */
  readonly onDetailed?: (isDetailed: boolean) => void;
};

/**
 * The offer a line of an ingredient is costed at, in the subtitle of the line, as a pop-up in its
 * text (mockup Offre-recette-choix): "offre retenue" for the preferred offer of the article, shown
 * under the pointer; the supplier of the offer chosen otherwise, always shown, after a lock, "sans
 * prix" in the tone of a warning when it has none. Its menu lists the preferred offer of the
 * article, then each offer with its unit price and its details, the one that counts checked. Under
 * a line pinned on an offer, its brand, range and label as tags and its note after a pencil
 * (mockup Offre-recette-choisie), last in the subtitle. The offers are read when the line is
 * pinned, and when the menu opens.
 *
 * The line of an article with variants asks for any variant, a variant or an offer of one instead,
 * in a popover (`VariantChoice`): the offers and the variants of its article are read once the line
 * shows, to know whether it has variants, and again when the popover opens. The details of the
 * offer it is pinned on then start with its supplier, which the subtitle no longer says.
 */
export function OfferChoice({
  articleId,
  name,
  offerId,
  variant,
  onChoose,
  onDetailed,
}: OfferChoiceProps): ReactElement {
  const { t } = useTranslation();
  const [listed, setListed] = useState<OffersAndVariants | undefined>(undefined);
  const isReading = useRef(false);
  const read = useCallback(async () => {
    if (isReading.current) {
      return;
    }
    isReading.current = true;
    const answered = await sent(() => answerOrError(desktopApi.listOffersOfArticle(articleId)));
    isReading.current = false;
    if ("data" in answered) {
      setListed({ offers: answered.data.offers, variants: answered.data.variants });
    }
  }, [articleId]);
  useEffect(() => {
    void read();
  }, [read]);

  const offers = listed?.offers;
  const pinned = offers?.find((offer) => offer.id === offerId);
  const hasVariants = variant !== null || (listed?.variants.length ?? 0) > 0;
  // The supplier of the offer pinned on, first among its details, for an article with variants.
  const tags =
    pinned === undefined
      ? []
      : hasVariants
        ? [pinned.supplier.name, ...tagsOf(pinned.details)]
        : tagsOf(pinned.details);
  const isWithoutPrice = pinned !== undefined && pinned.unitPrice.outcome !== "priced";
  const label =
    offerId === null
      ? t("recipes.page.offer.preferredShort")
      : pinned === undefined
        ? t("recipes.page.offer.chosen")
        : isWithoutPrice
          ? t("recipes.page.offer.supplierWithoutPrice", { supplier: pinned.supplier.name })
          : pinned.supplier.name;
  const hasDetails = pinned !== undefined && (tags.length > 0 || pinned.details.note !== null);
  useEffect(() => {
    onDetailed?.(hasDetails);
  }, [hasDetails, onDetailed]);
  const details =
    pinned === undefined || !hasDetails ? null : (
      <span className="component-line-offer-details">
        <OfferTags tags={tags} />
        {pinned.details.note === null ? null : (
          <span className="component-line-offer-note">
            <PencilIcon />
            {pinned.details.note}
          </span>
        )}
      </span>
    );
  if (hasVariants) {
    return (
      <>
        <VariantChoice
          name={name}
          offerId={offerId}
          variant={variant}
          listed={listed}
          onOpen={() => void read()}
          onChoose={onChoose}
        />
        {details}
      </>
    );
  }
  return (
    <>
      <span
        className="component-line-offer"
        data-preferred={offerId === null ? "" : undefined}
        data-tone={isWithoutPrice ? "warn" : undefined}
      >
        {t("recipes.page.offer.before")}
        <Menu
          trigger={{
            look: TriggerLook.Text,
            label,
            name: t("recipes.page.offer.name", { name, offer: label }),
            isPopUp: true,
            ...(offerId === null ? {} : { icon: LockIcon }),
          }}
          isAlignedOnTheStart
          onOpen={() => void read()}
          items={itemsOf(t, offers ?? [], offerId)}
          onChoose={(value) => void onChoose({ offerId: value === PREFERRED ? null : value })}
        />
      </span>
      {details}
    </>
  );
}
