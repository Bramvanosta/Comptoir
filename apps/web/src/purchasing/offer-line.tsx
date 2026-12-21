import {
  Button,
  ButtonSize,
  ButtonVariant,
  EllipsisIcon,
  GlobeIcon,
  Menu,
  type MenuItem as MenuEntry,
  MenuItemTone,
  PencilIcon,
  Popover,
  Rate,
  RateTone,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type ReactElement,
  type Ref,
  type RefObject,
  useCallback,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import type { Offer } from "./article-page.ts";
import { OfferTags, tagsOf } from "./offer-details.tsx";
import { OfferEditForm } from "./offer-edit-form.tsx";
import { isOld } from "./old-prices.ts";
import { OfferPriceChange, type PriceAddition } from "./offer-price-change.tsx";
import { REASONS } from "./unit-price-reasons.ts";

/** The entries of the menu "…" of an offer. */
const Action = {
  ChangePrice: "change-price",
  Edit: "edit",
  Open: "open",
  Move: "move",
  Delete: "delete",
} as const;

/** The pack and its current price, `Seau de 3 kg à 52,62 €`, or the pack alone without a price. */
function packOf(t: TFunction, offer: Offer): string {
  const pack = offer.packStartingASentence;
  return offer.currentPrice === null
    ? pack
    : t("purchasing.article.packAt", { pack, price: offer.currentPrice });
}

/**
 * Its difference to the preferred offer in euros and in percent, `3,59 € de plus par kg (25,7 %)`,
 * in the tone of an alert when it costs more, of a good outcome when it costs less.
 */
function DifferenceOf({ offer }: { readonly offer: Offer }): ReactElement | null {
  const { t } = useTranslation();
  const { difference } = offer;
  if (difference === null) {
    return null;
  }
  const { way } = difference;
  return (
    <span className="offer-difference" data-way={way}>
      {way === "same"
        ? t("purchasing.article.difference.same")
        : t(`purchasing.article.difference.${way}`, {
            amount: difference.amount,
            per: difference.per,
            percent: difference.percent,
          })}
    </span>
  );
}

export type OfferLineProps = {
  readonly offer: Offer;
  /** The number of days after which a price is old: its price then says it. */
  readonly oldAfter: number;
  /** The offer being made the preferred one, if any. */
  readonly isChoosing: boolean;
  readonly onChoose: () => void;
  readonly onDelete: () => void;
  /** Opens the sheet that moves the offer to another article. */
  readonly onMove: () => void;
  /** The offer was changed: the offers are read again. */
  readonly onChanged: () => void;
  /** How "Prix de l'offre retenue" adds a price to the preferred offer, once its prices are read. */
  readonly preferredPrices: RefObject<PriceAddition | undefined>;
  /** Reads the offers again, once the current price of the offer changed. */
  readonly onPricesChanged: () => Promise<unknown>;
  /** Says what changed in the status region of the page. */
  readonly onSaid: (said: string) => void;
  /** The page of its product did not open: why, said under the offers. */
  readonly onNotOpened: () => void;
  /** The line, which takes the focus when its offer becomes the preferred one. */
  readonly ref?: Ref<HTMLLIElement>;
};

/**
 * An offer as a card of Prune A's `List` (mockup Offre-menu): on the line of its name, the pill
 * "Retenue" for the preferred offer, selected, and for the preferred offer of a variant, or the
 * button that makes another the preferred one, of its variant for an article with variants, then
 * its menu "…": "Changer le prix", which opens the form of a new price in a popover beside the
 * card (CPT-8 of the acceptance of 0.3.0-rc.1, reopened at that of 0.3.0-rc.2), as "Saisir un
 * nouveau prix" (⌥⌘P) does for the preferred offer, "Modifier l'offre", which opens its form in a
 * popover beside the card too, "Ouvrir la
 * page du produit" when it has a link, "Déplacer vers un autre article" for an offer that is not
 * the preferred one, which opens its sheet (CPT-15.13), and "Supprimer l'offre", behind the banner
 * that brings it back. Below, on the whole width of the card: its pack and its current price, its
 * unit price on the right, or why it has none; the day of its price when it grew old (mockup
 * Prix-ancien-article); its difference to the preferred offer; its brand, range and label as tags,
 * then the link to the page of its product; its note in an inset.
 */
export function OfferLine({
  offer,
  oldAfter,
  isChoosing,
  onChoose,
  onDelete,
  onMove,
  onChanged,
  preferredPrices,
  onPricesChanged,
  onSaid,
  onNotOpened,
  ref,
}: OfferLineProps): ReactElement {
  const { t } = useTranslation();
  const card = useRef<HTMLLIElement | null>(null);
  // The card is held by a callback that never changes, so that React never detaches it while the
  // popover is placed against it; the ref of the owner is the latest one given.
  const owners = useRef(ref);
  useLayoutEffect(() => {
    owners.current = ref;
  });
  const holdTheCard = useCallback((element: HTMLLIElement | null) => {
    card.current = element;
    const owner = owners.current;
    if (typeof owner === "function") {
      owner(element);
    } else if (owner !== undefined && owner !== null) {
      owner.current = element;
    }
  }, []);
  const [isEditing, setIsEditing] = useState(false);
  // Whether the form of a new price is open, and how many times its amount was asked for.
  const [isChangingThePrice, setIsChangingThePrice] = useState(false);
  const [amountAsked, setAmountAsked] = useState(0);
  const changeThePrice = (): void => {
    setIsChangingThePrice(true);
    setAmountAsked((count) => count + 1);
  };
  // "Saisir un nouveau prix" (⌥⌘P) in the menu Article opens the form of the preferred offer.
  useMenuItem(MenuItem.EnterNewPrice, offer.isPreferred ? changeThePrice : undefined);
  const { unitPrice, details } = offer;
  const named = t("purchasing.articles.offer", { supplier: offer.supplier.name, pack: offer.pack });
  const tags = tagsOf(details);
  const items: readonly MenuEntry[] = [
    { value: Action.ChangePrice, label: t("purchasing.article.prices.changeThePrice") },
    { value: Action.Edit, label: t("purchasing.article.offerEdit.open") },
    ...(details.link === null
      ? []
      : [{ value: Action.Open, label: t("purchasing.article.openProductPage") }]),
    // The preferred offer stays on its article, which the core refuses to move while it has others.
    ...(offer.isPreferred || offer.isPreferredInVariant
      ? []
      : [{ value: Action.Move, label: t("purchasing.article.move.open"), isSeparated: true }]),
    {
      value: Action.Delete,
      label: t("purchasing.article.deleteOffer"),
      tone: MenuItemTone.Danger,
      isSeparated: true,
    },
  ];
  const openThePage = async (): Promise<void> => {
    const opened = await sent(() => answerOrError(desktopApi.openProductPage(offer.id)));
    if (!("data" in opened)) {
      onNotOpened();
    }
  };
  return (
    <li
      ref={holdTheCard}
      tabIndex={-1}
      className="ui-row offer-card"
      data-top=""
      data-selected={offer.isPreferred ? "" : undefined}
    >
      <div className="offer-card-head">
        <b className="offer-card-name">{offer.supplier.name}</b>
        {offer.isPreferred || offer.isPreferredInVariant ? (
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
        <Menu
          trigger={{
            label: t("purchasing.article.offerActions", { offer: named }),
            icon: EllipsisIcon,
            isLabelHidden: true,
            variant: ButtonVariant.Plain,
            size: ButtonSize.Small,
          }}
          items={items}
          onChoose={(value) => {
            if (value === Action.ChangePrice) {
              changeThePrice();
            } else if (value === Action.Edit) {
              setIsEditing(true);
            } else if (value === Action.Open) {
              void openThePage();
            } else if (value === Action.Move) {
              onMove();
            } else {
              onDelete();
            }
          }}
        />
        <Popover
          anchor={card}
          label={t("purchasing.article.prices.changeThePriceOf", { offer: named })}
          open={isChangingThePrice}
          onOpenChange={setIsChangingThePrice}
        >
          <OfferPriceChange
            offerId={offer.id}
            label={t("purchasing.article.prices.changeThePriceOf", { offer: named })}
            preferred={preferredPrices}
            focusAsked={amountAsked}
            onPricesChanged={onPricesChanged}
            onSaid={onSaid}
            onSaved={() => {
              setIsChangingThePrice(false);
              card.current?.focus();
            }}
            onCancel={() => setIsChangingThePrice(false)}
          />
        </Popover>
        <Popover
          anchor={card}
          label={t("purchasing.article.offerEdit.title", { supplier: offer.supplier.name })}
          open={isEditing}
          onOpenChange={setIsEditing}
        >
          <OfferEditForm
            offer={offer}
            onChanged={(isChanged) => {
              setIsEditing(false);
              if (isChanged) {
                onChanged();
              }
            }}
            onCancel={() => setIsEditing(false)}
          />
        </Popover>
      </div>
      <div className="offer-card-body">
        <div className="offer-card-pack">
          <span>{packOf(t, offer)}</span>
          {unitPrice.outcome === "priced" ? (
            <b className="offer-card-unit">{unitPrice.shown}</b>
          ) : (
            <Rate tone={RateTone.Warn}>{t(REASONS[unitPrice.reason])}</Rate>
          )}
        </div>
        {unitPrice.outcome === "priced" && isOld(unitPrice.daysOld, oldAfter) ? (
          <span className="offer-card-old">
            {t("purchasing.article.priceOld", { day: unitPrice.since })}
          </span>
        ) : null}
        <DifferenceOf offer={offer} />
        {tags.length === 0 && details.link === null ? null : (
          <div className="offer-card-details">
            <OfferTags tags={tags} />
            {details.link === null ? null : (
              <button type="button" className="offer-card-link" onClick={() => void openThePage()}>
                <GlobeIcon />
                {t("purchasing.article.productPage")}
              </button>
            )}
          </div>
        )}
        {details.note === null ? null : (
          <p className="offer-card-note">
            <PencilIcon />
            <span>{details.note}</span>
          </p>
        )}
      </div>
    </li>
  );
}
