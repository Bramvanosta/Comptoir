import {
  Button,
  ButtonVariant,
  LockIcon,
  Menu,
  type MenuItem,
  Popover,
  TriggerLook,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import type { Named, ShownOffer, ShownVariant } from "../api/bindings.ts";
import { detailLineOf } from "../purchasing/offer-details.tsx";

/** The entry of a pop-up that asks for no variant, or for the preferred offer. */
const ANY = "any";
const PREFERRED = "preferred";

/** The offers of an article with variants and its variants, as the core answers them. */
export type OffersAndVariants = {
  readonly offers: readonly ShownOffer[];
  readonly variants: readonly ShownVariant[];
};

/** What a line asks for: an offer, a variant, or neither, any variant at the preferred offer. */
export type Asked = { readonly offerId: string | null; readonly variantId: string | null };

/** The unit price of an offer as a pop-up writes it at the end of its entry. */
function figureOfAnOffer(t: TFunction, offer: ShownOffer | undefined): string {
  return offer?.unitPrice.outcome === "priced"
    ? offer.unitPrice.shown
    : t("recipes.page.offer.withoutPrice");
}

/** The unit price of a variant at its preferred offer, or that it has no offer, or no price. */
function figureOfAVariant(t: TFunction, variant: ShownVariant): string {
  if (variant.offerCount === 0) {
    return t("recipes.page.variant.noOffer");
  }
  return variant.unitPrice ?? t("recipes.page.offer.withoutPrice");
}

/**
 * What the subtitle of a line says it asks for, and whether in the tone of a warning: "toute
 * variante"; the name of the variant asked for, or of the variant of the offer it is pinned on,
 * said "aucune offre" or "sans prix" when it has neither; "offre choisie" until the offers are read.
 */
export function askedOf(
  t: TFunction,
  { offerId, variant }: { readonly offerId: string | null; readonly variant: Named | null },
  listed: OffersAndVariants | undefined,
): { readonly label: string; readonly isWarn: boolean } {
  if (offerId !== null) {
    const pinned = listed?.offers.find(({ id }) => id === offerId);
    const ofThePinned = listed?.variants.find(({ id }) => id === pinned?.variantId);
    if (pinned === undefined || ofThePinned === undefined) {
      return { label: t("recipes.page.offer.chosen"), isWarn: false };
    }
    return pinned.unitPrice.outcome === "priced"
      ? { label: ofThePinned.name, isWarn: false }
      : {
          label: t("recipes.page.variant.withoutPrice", { variant: ofThePinned.name }),
          isWarn: true,
        };
  }
  if (variant === null) {
    return { label: t("recipes.page.variant.any"), isWarn: false };
  }
  const asked = listed?.variants.find(({ id }) => id === variant.id);
  if (asked === undefined || asked.unitPrice !== null) {
    return { label: variant.name, isWarn: false };
  }
  return {
    label: t(
      asked.offerCount === 0
        ? "recipes.page.variant.withoutOffer"
        : "recipes.page.variant.withoutPrice",
      { variant: variant.name },
    ),
    isWarn: true,
  };
}

/** The variant and the offer chosen in the popover, before they are applied. */
type Choice = { readonly variant: string; readonly offer: string };

/** What the line asks for, as the popover first chooses it. */
function choiceOf(asked: Asked, listed: OffersAndVariants): Choice {
  if (asked.offerId !== null) {
    const pinned = listed.offers.find(({ id }) => id === asked.offerId);
    return { variant: pinned?.variantId ?? ANY, offer: asked.offerId };
  }
  return { variant: asked.variantId ?? ANY, offer: PREFERRED };
}

/** What a choice asks the core for: an offer, a variant at its preferred offer, or neither. */
function askedBy({ variant, offer }: Choice): Asked {
  if (offer !== PREFERRED) {
    return { offerId: offer, variantId: null };
  }
  return { offerId: null, variantId: variant === ANY ? null : variant };
}

/** The entries of the pop-up of the variant: any variant, then each variant with its price. */
function variantItems(
  t: TFunction,
  listed: OffersAndVariants,
  chosen: string,
): readonly MenuItem[] {
  const preferred = listed.offers.find(({ isPreferred }) => isPreferred);
  return [
    {
      value: ANY,
      label: t("recipes.page.variant.anyVariant"),
      detail: t("recipes.page.variant.anyDetail"),
      figure: figureOfAnOffer(t, preferred),
      isChecked: chosen === ANY,
    },
    ...listed.variants.map((variant, index) => ({
      value: variant.id,
      label: variant.name,
      figure: figureOfAVariant(t, variant),
      isChecked: chosen === variant.id,
      isSeparated: index === 0,
    })),
  ];
}

/**
 * The entries of the pop-up of the offer: the preferred offer of the variant chosen, then each of
 * its offers with its price and its details; the preferred offer of the article alone for any
 * variant.
 */
function offerItems(t: TFunction, listed: OffersAndVariants, chosen: Choice): readonly MenuItem[] {
  const variant = listed.variants.find(({ id }) => id === chosen.variant);
  if (variant === undefined) {
    return [
      {
        value: PREFERRED,
        label: t("recipes.page.variant.preferredOfTheArticle"),
        figure: figureOfAnOffer(
          t,
          listed.offers.find(({ isPreferred }) => isPreferred),
        ),
        isChecked: true,
      },
    ];
  }
  const offers = listed.offers.filter(({ variantId }) => variantId === variant.id);
  return [
    {
      value: PREFERRED,
      label: t("recipes.page.variant.preferredOfTheVariant"),
      figure: figureOfAVariant(t, variant),
      isChecked: chosen.offer === PREFERRED,
    },
    ...offers.map((offer, index) => {
      const detail = detailLineOf(t, offer.details);
      return {
        value: offer.id,
        label: t("recipes.page.offer.named", { supplier: offer.supplier.name, pack: offer.pack }),
        figure: figureOfAnOffer(t, offer),
        isChecked: offer.id === chosen.offer,
        isSeparated: index === 0,
        ...(detail === undefined ? {} : { detail }),
      };
    }),
  ];
}

/** A pop-up of the popover, its label on its left and the price of what it chose on its right. */
function ChoiceRow({
  label,
  items,
  name,
  onChoose,
}: {
  readonly label: string;
  readonly items: readonly MenuItem[];
  /** How assistive technology names the pop-up, with what it shows. */
  readonly name: (chosen: string) => string;
  readonly onChoose: (value: string) => void;
}): ReactElement {
  const chosen = items.find(({ isChecked }) => isChecked === true) ?? items[0];
  const shown = chosen?.label ?? "";
  return (
    <div className="variant-choice-row">
      <span className="ui-label" aria-hidden="true">
        {label}
      </span>
      <span className="variant-choice-pop-up">
        <Menu
          trigger={{ look: TriggerLook.PopUp, label: shown, name: name(shown) }}
          isAlignedOnTheStart
          items={items}
          onChoose={onChoose}
        />
      </span>
      <span className="variant-choice-price">{chosen?.figure}</span>
    </div>
  );
}

/**
 * What a line asks for, in its popover (mockup Variante-recette-choix): the variant, any variant
 * at the preferred offer of the article or one of them, then the offer, the preferred one of the
 * variant or one of its offers, each with its price per kilogram; what any variant costs today.
 * Applied, what was chosen is sent; cancelled, nothing is.
 */
function VariantChoiceForm({
  name,
  asked,
  listed,
  onApply,
  onCancel,
}: {
  readonly name: string;
  readonly asked: Asked;
  readonly listed: OffersAndVariants;
  readonly onApply: (asked: Asked) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [chosen, setChosen] = useState<Choice>(() => choiceOf(asked, listed));
  const preferred = listed.offers.find(({ isPreferred }) => isPreferred);
  const ofThePreferred = listed.variants.find(({ id }) => id === preferred?.variantId);
  return (
    <div className="variant-choice">
      <p className="variant-choice-title" aria-hidden="true">
        {t("recipes.page.variant.title", { name })}
      </p>
      <ChoiceRow
        label={t("recipes.page.variant.variant")}
        items={variantItems(t, listed, chosen.variant)}
        name={(shown) => t("recipes.page.variant.variantChosen", { chosen: shown })}
        onChoose={(variant) => setChosen({ variant, offer: PREFERRED })}
      />
      <ChoiceRow
        label={t("recipes.page.variant.offer")}
        items={offerItems(t, listed, chosen)}
        name={(shown) => t("recipes.page.variant.offerChosen", { chosen: shown })}
        onChoose={(offer) => setChosen({ ...chosen, offer })}
      />
      {preferred === undefined || ofThePreferred === undefined ? null : (
        <p className="variant-choice-note">
          {t("recipes.page.variant.anyToday", {
            variant: ofThePreferred.name,
            supplier: preferred.supplier.name,
            price: figureOfAnOffer(t, preferred),
          })}
        </p>
      )}
      <div className="variant-choice-actions">
        <Button onClick={onCancel}>{t("recipes.page.variant.cancel")}</Button>
        <Button variant={ButtonVariant.Primary} onClick={() => onApply(askedBy(chosen))}>
          {t("recipes.page.variant.apply")}
        </Button>
      </div>
    </div>
  );
}

export type VariantChoiceProps = {
  /** The name of the article, which titles the popover. */
  readonly name: string;
  readonly offerId: string | null;
  readonly variant: Named | null;
  /** The offers and the variants of the article, once read. */
  readonly listed: OffersAndVariants | undefined;
  /** The popover opens: the offers and the variants are read again. */
  readonly onOpen: () => void;
  /** Sends what the line asks for, and says whether it was made. */
  readonly onChoose: (asked: Asked) => Promise<boolean>;
};

/**
 * What a line of an article with variants asks for, in the subtitle of the line as a pop-up in
 * its text (mockups Variante-recette-choix and Variante-recette-lignes): "toute variante", always
 * shown; the variant asked for, or the variant of the offer it is pinned on, after a lock, "aucune
 * offre" or "sans prix" in the tone of a warning. It opens the popover of what the line asks for.
 */
export function VariantChoice({
  name,
  offerId,
  variant,
  listed,
  onOpen,
  onChoose,
}: VariantChoiceProps): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const { label, isWarn } = askedOf(t, { offerId, variant }, listed);
  const isAny = offerId === null && variant === null;
  return (
    <span
      className="component-line-offer"
      data-any={isAny ? "" : undefined}
      data-tone={isWarn ? "warn" : undefined}
    >
      {t("recipes.page.offer.before")}
      <Popover
        trigger={{
          look: TriggerLook.Text,
          label,
          name: t("recipes.page.variant.name", { name, asked: label }),
          isPopUp: true,
          ...(isAny ? {} : { icon: LockIcon }),
        }}
        label={t("recipes.page.variant.title", { name })}
        open={isOpen && listed !== undefined}
        onOpenChange={(isOpened) => {
          if (isOpened) {
            onOpen();
          }
          setIsOpen(isOpened);
        }}
      >
        {listed === undefined ? null : (
          <VariantChoiceForm
            name={name}
            asked={{ offerId, variantId: variant?.id ?? null }}
            listed={listed}
            onApply={(chosen) => {
              if (chosen.offerId === offerId && chosen.variantId === (variant?.id ?? null)) {
                setIsOpen(false);
                return;
              }
              void onChoose(chosen).then((isMade) => {
                if (isMade) {
                  setIsOpen(false);
                }
              });
            }}
            onCancel={() => setIsOpen(false)}
          />
        )}
      </Popover>
    </span>
  );
}
