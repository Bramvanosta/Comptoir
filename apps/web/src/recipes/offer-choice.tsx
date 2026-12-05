import { LockIcon, Menu, type MenuItem, PencilIcon, TriggerLook } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownOffer } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { detailLineOf, OfferTags, tagsOf } from "../purchasing/offer-details.tsx";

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
  /** An offer was chosen, `null` for the preferred one: sends it, and says whether it was made. */
  readonly onChoose: (offerId: string | null) => Promise<boolean>;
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
 */
export function OfferChoice({
  articleId,
  name,
  offerId,
  onChoose,
  onDetailed,
}: OfferChoiceProps): ReactElement {
  const { t } = useTranslation();
  const [offers, setOffers] = useState<readonly ShownOffer[] | undefined>(undefined);
  const isReading = useRef(false);
  const read = useCallback(async () => {
    if (isReading.current) {
      return;
    }
    isReading.current = true;
    const listed = await sent(() => answerOrError(desktopApi.listOffersOfArticle(articleId)));
    if ("data" in listed) {
      setOffers(listed.data.offers);
    } else {
      isReading.current = false;
    }
  }, [articleId]);
  useEffect(() => {
    if (offerId !== null) {
      void read();
    }
  }, [offerId, read]);

  const pinned = offers?.find((offer) => offer.id === offerId);
  const isWithoutPrice = pinned !== undefined && pinned.unitPrice.outcome !== "priced";
  const label =
    offerId === null
      ? t("recipes.page.offer.preferredShort")
      : pinned === undefined
        ? t("recipes.page.offer.chosen")
        : isWithoutPrice
          ? t("recipes.page.offer.supplierWithoutPrice", { supplier: pinned.supplier.name })
          : pinned.supplier.name;
  const hasDetails =
    pinned !== undefined && (tagsOf(pinned.details).length > 0 || pinned.details.note !== null);
  useEffect(() => {
    onDetailed?.(hasDetails);
  }, [hasDetails, onDetailed]);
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
          onChoose={(value) => void onChoose(value === PREFERRED ? null : value)}
        />
      </span>
      {pinned === undefined || !hasDetails ? null : (
        <span className="component-line-offer-details">
          <OfferTags tags={tagsOf(pinned.details)} />
          {pinned.details.note === null ? null : (
            <span className="component-line-offer-note">
              <PencilIcon />
              {pinned.details.note}
            </span>
          )}
        </span>
      )}
    </>
  );
}
