import { Button, ButtonSize, List, Menu, PlusIcon, ScaleIcon } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type RefObject, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useLocation, useNavigate, useSearchParams } from "react-router";
import type { DeletionToUndo, ShownArticle } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useIsDrawn, usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { ArticleParameter, Path } from "../routes/paths.ts";
import type { Article, Offer, Variant } from "./article-page.ts";
import {
  NewVariant,
  VariantAddition,
  VariantAdditionPopover,
  VariantHead,
} from "./article-variants.tsx";
import { type AddedOffer, OfferAdditionForm } from "./offer-addition-form.tsx";
import { OfferLine } from "./offer-line.tsx";
import { OfferMoveSheet } from "./offer-move-sheet.tsx";
import type { PriceAddition } from "./offer-price-change.tsx";
import { useOldPriceDays } from "./old-prices.ts";

export type ArticleOffersProps = {
  readonly article: Article;
  /** The offers, each with what the core writes of it. */
  readonly offers: readonly Offer[];
  /** The variants of the article, the one for the article first; none for an article without. */
  readonly variants: readonly Variant[];
  /**
   * Whether its offers can be compared, as the core rules it: two offers or more of one variant,
   * or of an article without variants (CPT-15.1).
   */
  readonly canBeCompared: boolean;
  /** Today at the venue as the core writes the day of a price, which a new offer is priced from. */
  readonly todayShown: string;
  /** Shows the article as the core answered a change of its variants. */
  readonly onArticleChanged: (article: Article) => void;
  /**
   * Reads the offers again with their unit prices, after an offer is chosen, added or deleted;
   * answers them when that read is the one the page shows, nothing when it failed or a later one
   * superseded it.
   */
  readonly onChanged: () => Promise<readonly Offer[] | undefined>;
  /** Says what changed in the status region of the page, which announces it. */
  readonly onSaid: (said: string) => void;
  /** How "Prix de l'offre retenue" adds a price to the preferred offer, once its prices are read. */
  readonly preferredPrices: RefObject<PriceAddition | undefined>;
};

/**
 * What is said when the deletion of an offer was refused, or did not reach the core; nothing once
 * it is deleted, or once the core no longer has it.
 */
async function deletionOf(t: TFunction, offer: Offer): Promise<string | undefined> {
  const deleted = await sent(() => answerOrError(desktopApi.deleteOffer(offer.id)));
  if ("isUnreachable" in deleted) {
    return t("purchasing.article.unreachable");
  }
  if ("data" in deleted || deleted.failure.kind === "unknown_offer") {
    return undefined;
  }
  if (deleted.failure.kind === "offer_in_use") {
    return t("purchasing.article.offerInUse", { uses: deleted.failure.data.usesShown });
  }
  return deleted.failure.kind === "offer_is_preferred"
    ? t("purchasing.article.offerIsPreferred")
    : t("purchasing.article.changeFailed");
}

/**
 * What is said when the deletion of a variant was refused, or did not reach the core; nothing once
 * it is deleted, or once the core no longer has it.
 */
async function deletionOfAVariant(
  t: TFunction,
  variant: Variant,
): Promise<{ readonly refused: string } | { readonly article: Article | undefined }> {
  const deleted = await sent(() => answerOrError(desktopApi.deleteVariant(variant.id)));
  if ("isUnreachable" in deleted) {
    return { refused: t("purchasing.article.unreachable") };
  }
  if ("data" in deleted) {
    return { article: deleted.data };
  }
  const { failure } = deleted;
  if (failure.kind === "unknown_variant") {
    return { article: undefined };
  }
  if (failure.kind === "variant_has_offers") {
    return { refused: t("purchasing.article.variants.hasOffers") };
  }
  if (failure.kind === "variant_in_use") {
    return { refused: t("purchasing.article.variants.inUse", { uses: failure.data.usesShown }) };
  }
  return { refused: t("purchasing.article.changeFailed") };
}

/** Where the form of a new offer is open: nowhere, among the offers, or in a variant. */
const AMONG_THE_OFFERS = "";

/** The entries of the menu + under the offers of an article without variants. */
const Addition = { Offer: "offer", Variant: "variant" } as const;

/**
 * "Comparer les offres", before the menu + under the offers of an article with two offers or more (`Article-comparer-bouton`): it opens the comparison of its offers, the cheapest that is
 * not the preferred one selected, as the core chooses it.
 */
function CompareOffers({ article }: { readonly article: Article }): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  return (
    <Button
      size={ButtonSize.Small}
      onClick={() => void navigate(generatePath(Path.OfferComparison, { id: article.id }))}
    >
      <ScaleIcon />
      {t("purchasing.article.compareOffers")}
    </Button>
  );
}

/**
 * The offers of the article in the inspector, "Offres" and how many: rows of Prune A's `List`, the
 * preferred one first and selected, each other with its difference to the preferred one; under
 * them on one row, "Comparer les offres" when they compare and the menu + (CPT-7 of the acceptance
 * of 0.3.0-rc.1): "Ajouter une offre", whose form is the last row of the list, and "Ajouter une
 * variante", which makes the first variants of an article that has offers (mockup
 * Variante-premiere); an article without offers has "Ajouter une offre" alone, a button. Making an
 * offer the preferred one moves the selection to it and the focus to its row; a refusal is said
 * under the rows. An article with variants shows "Variantes" instead (mockup Variante-article): each variant its head
 * and its offers, "Retenir" choosing the preferred offer of its variant, or a dashed row and
 * "Ajouter une offre" for a variant without offer; "Ajouter une variante" at the end.
 */
export function ArticleOffers({
  article,
  offers,
  variants,
  canBeCompared,
  todayShown,
  onArticleChanged,
  onChanged,
  onSaid,
  preferredPrices,
}: ArticleOffersProps): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater, isHidden } = usePendingRemovals();
  const isDrawn = useIsDrawn();
  const headingId = useId();
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const [choosing, setChoosing] = useState<string | undefined>(undefined);
  // The offer whose sheet "Déplacer l'offre de …" is open.
  const [moving, setMoving] = useState<Offer | undefined>(undefined);
  const oldAfter = useOldPriceDays();
  const [parameters, setParameters] = useSearchParams();
  // Where the form of a new offer is open: among the offers, in the variant of its identifier;
  // at once where the address asks for it, as "Ajouter une offre" of the comparison of the offers
  // does (CPT-15.1): among the offers of an article without variants, in the variant it names of
  // an article with variants.
  const [addingTo, setAddingTo] = useState<string | undefined>(() => {
    const asked = parameters.get(ArticleParameter.NewOffer);
    if (asked === null) {
      return undefined;
    }
    if (variants.length === 0) {
      return AMONG_THE_OFFERS;
    }
    return variants.some(({ id }) => id === asked) ? asked : undefined;
  });
  // How many times the form closed: the button that opens it takes the focus once it is drawn
  // again, which an answer of the core may come before.
  const [additionsClosed, setAdditionsClosed] = useState(0);
  const lines = useRef(new Map<string, HTMLLIElement>());
  const heads = useRef(new Map<string, HTMLDivElement>());
  const heading = useRef<HTMLHeadingElement>(null);
  // What adds among the offers, "Ajouter une offre" or the menu +, which takes the focus back.
  const addition = useRef<HTMLElement | null>(null);
  // Whether the form of the first variants is open, from the menu +.
  const [isAddingAVariant, setIsAddingAVariant] = useState(false);

  useEffect(() => {
    if (additionsClosed > 0) {
      addition.current?.focus();
    }
  }, [additionsClosed]);

  // The form asked by the address opens once: the address forgets it, in place of its entry.
  // biome-ignore lint/correctness/useExhaustiveDependencies: read once, as the article opens.
  useEffect(() => {
    if (parameters.has(ArticleParameter.NewOffer)) {
      // A new set of the others, as Safari before 14 has no `delete`.
      setParameters(
        (before) =>
          new URLSearchParams([...before].filter(([name]) => name !== ArticleParameter.NewOffer)),
        { replace: true },
      );
    }
  }, []);

  /** Shows the article a change of its variants answered, reads the offers again, and says it. */
  async function variantsChanged(changed: Article, said: string): Promise<void> {
    setRefusal(undefined);
    onArticleChanged(changed);
    if ((await onChanged()) !== undefined) {
      onSaid(said);
    }
  }

  async function chooseForTheArticle(variant: Variant): Promise<void> {
    setRefusal(undefined);
    const chosen = await sent(() => answerOrError(desktopApi.chooseVariantForArticle(variant.id)));
    if ("data" in chosen) {
      await variantsChanged(
        chosen.data,
        t("purchasing.article.variants.chosen", { name: variant.name }),
      );
      heads.current.get(variant.id)?.focus();
      return;
    }
    setRefusal(
      "isUnreachable" in chosen
        ? t("purchasing.article.unreachable")
        : chosen.failure.kind === "variant_without_offer"
          ? t("purchasing.article.variants.withoutOffer")
          : t("purchasing.article.changeFailed"),
    );
  }

  /**
   * Deletes the variant at once behind the banner that brings it back, as an offer; a variant the
   * core keeps shows again with why.
   */
  function removeTheVariant(variant: Variant): void {
    setRefusal(undefined);
    removeLater({
      id: variant.id,
      message: t("purchasing.article.variants.removed", { name: variant.name }),
      page: pathname,
      send: async () => {
        const deleted = await deletionOfAVariant(t, variant);
        if ("refused" in deleted) {
          return t("purchasing.article.variants.notDeleted", {
            name: variant.name,
            why: deleted.refused,
          });
        }
        if (isDrawn.current) {
          if (deleted.article !== undefined) {
            onArticleChanged(deleted.article);
          }
          await onChanged();
        }
        return undefined;
      },
      undo: () => broughtBack({ kind: "variant", id: variant.id }),
      focusWhenBack: () => heads.current.get(variant.id)?.focus(),
    });
    heading.current?.focus();
  }

  /**
   * Undoes the deletion of an offer or of a variant, and reads the offers and the variants again
   * once it is back, so that the focus finds it.
   */
  async function broughtBack(deletion: DeletionToUndo): Promise<string | undefined> {
    const said = await undoneOrSaid(t, deletion);
    if (said === undefined && isDrawn.current) {
      await onChanged();
    }
    return said;
  }

  /** Closes the form of a new offer, and says the offer added. */
  async function added(offer: AddedOffer): Promise<void> {
    setAddingTo(undefined);
    // The offer added is named as the core writes it once the offers are read again; when that
    // read failed or a later one superseded it, by its supplier alone: the addition is said
    // either way, so that it is not made twice.
    const shown = (await onChanged())?.find(({ id }) => id === offer.id);
    onSaid(
      shown === undefined
        ? t("purchasing.article.addedOfSupplier", { supplier: offer.supplier.name })
        : t("purchasing.article.added", {
            offer: t("purchasing.articles.offer", {
              supplier: shown.supplier.name,
              pack: shown.pack,
            }),
          }),
    );
    if (offer.variantId === null) {
      setAdditionsClosed((count) => count + 1);
    } else {
      lines.current.get(offer.id)?.focus();
    }
  }

  /** Closes the form of a new offer without adding it, the focus back where it was asked. */
  function cancelTheAddition(): void {
    const variant = addingTo;
    setAddingTo(undefined);
    if (variant === undefined || variant === AMONG_THE_OFFERS) {
      setAdditionsClosed((count) => count + 1);
    } else {
      heads.current.get(variant)?.focus();
    }
  }

  async function choose(offer: Offer): Promise<void> {
    setChoosing(offer.id);
    setRefusal(undefined);
    const chosen = await sent(() =>
      answerOrError(desktopApi.choosePreferredOffer(article.id, { offerId: offer.id })),
    );
    setChoosing(undefined);
    if (!("data" in chosen)) {
      setRefusal(
        t(
          "isUnreachable" in chosen
            ? "purchasing.article.unreachable"
            : "purchasing.article.changeFailed",
        ),
      );
      return;
    }
    // A later choice, read after this one, says and focuses what it chose.
    if ((await onChanged()) === undefined) {
      return;
    }
    const named = { supplier: offer.supplier.name, pack: offer.pack };
    onSaid(t("purchasing.article.chosen", { offer: t("purchasing.articles.offer", named) }));
    lines.current.get(offer.id)?.focus();
  }

  /** Reads the offers again once one is changed, and says so, the focus back on its card. */
  async function changed(offer: Offer): Promise<void> {
    setRefusal(undefined);
    if ((await onChanged()) === undefined) {
      return;
    }
    onSaid(t("purchasing.article.offerChanged", { supplier: offer.supplier.name }));
    lines.current.get(offer.id)?.focus();
  }

  /**
   * Deletes the offer at once behind the banner that brings it back, as the deletion of an article
   * (decisions.md, "A deletion written at once, undone from the journal"); an offer the core keeps
   * shows again with why under the banner.
   */
  function remove(offer: Offer): void {
    setRefusal(undefined);
    const named = t("purchasing.articles.offer", {
      supplier: offer.supplier.name,
      pack: offer.pack,
    });
    removeLater({
      id: offer.id,
      message: t("purchasing.article.offerRemoved", { offer: named }),
      page: pathname,
      send: async () => {
        const refused = await deletionOf(t, offer);
        if (refused !== undefined) {
          return t("purchasing.article.offerNotDeleted", { offer: named, why: refused });
        }
        if (isDrawn.current) {
          await onChanged();
        }
        return undefined;
      },
      undo: () => broughtBack({ kind: "offer", id: offer.id }),
      focusWhenBack: () => lines.current.get(offer.id)?.focus(),
    });
    heading.current?.focus();
  }

  /**
   * Reads the offers again once one went to another article, and says so, the focus on the
   * heading of the offers, which no longer hold it.
   */
  async function moved(offer: Offer, to: ShownArticle): Promise<void> {
    setRefusal(undefined);
    const readAgain = await onChanged();
    heading.current?.focus();
    if (readAgain === undefined) {
      return;
    }
    const named = t("purchasing.articles.offer", {
      supplier: offer.supplier.name,
      pack: offer.pack,
    });
    onSaid(t("purchasing.article.move.moved", { offer: named, article: to.name }));
  }

  const shown = offers.filter(({ id }) => !isHidden(id));
  const variantsShown = variants.filter(({ id }) => !isHidden(id));
  // "Comparer les offres" as the core rules it, unless the deletion of an offer is under way: the
  // offers are read again once it is done.
  const compare =
    canBeCompared && shown.length === offers.length ? <CompareOffers article={article} /> : null;

  /** The card of an offer, which keeps its line to be focused. */
  const card = (offer: Offer) => (
    <OfferLine
      key={offer.id}
      offer={offer}
      oldAfter={oldAfter}
      isChoosing={choosing === offer.id}
      onChoose={() => choose(offer)}
      onDelete={() => remove(offer)}
      onMove={() => setMoving(offer)}
      onChanged={() => {
        void changed(offer);
      }}
      preferredPrices={preferredPrices}
      onPricesChanged={onChanged}
      onSaid={onSaid}
      onNotOpened={() => setRefusal(t("purchasing.article.pageNotOpened"))}
      ref={(line) => {
        if (line === null) {
          lines.current.delete(offer.id);
        } else {
          lines.current.set(offer.id, line);
        }
      }}
    />
  );
  const additionIn = (variantId?: string) => (
    <OfferAdditionForm
      article={article}
      today={todayShown}
      {...(variantId === undefined ? {} : { variantId })}
      onAdded={added}
      onCancel={cancelTheAddition}
    />
  );
  const refused = (
    <>
      {refusal === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {refusal}
        </p>
      )}
      <OfferMoveSheet
        article={article}
        offer={moving}
        onMoved={(to) => {
          if (moving !== undefined) {
            void moved(moving, to);
          }
        }}
        onClose={() => setMoving(undefined)}
      />
    </>
  );

  if (variants.length > 0) {
    return (
      <section className="article-inspector-section" aria-labelledby={headingId}>
        <h2 id={headingId} className="article-inspector-heading" ref={heading} tabIndex={-1}>
          {t("purchasing.article.variants.title")}
          <small> {variantsShown.length}</small>
        </h2>
        {variantsShown.map((variant) => {
          const ofTheVariant = shown.filter(({ variantId }) => variantId === variant.id);
          const isAddingHere = addingTo === variant.id;
          return (
            <div key={variant.id} className="article-variant">
              <VariantHead
                article={article}
                variant={variant}
                ref={(head) => {
                  if (head === null) {
                    heads.current.delete(variant.id);
                  } else {
                    heads.current.set(variant.id, head);
                  }
                }}
                onChoose={() => void chooseForTheArticle(variant)}
                onAddOffer={() => setAddingTo(variant.id)}
                onDelete={() => removeTheVariant(variant)}
                onChanged={(changedArticle, said) => {
                  void variantsChanged(changedArticle, said).then(() =>
                    heads.current.get(variant.id)?.focus(),
                  );
                }}
              />
              {ofTheVariant.length === 0 && !isAddingHere ? (
                <div className="article-variant-empty">
                  <span>{t("purchasing.article.variants.noOffer")}</span>
                  <Button
                    size={ButtonSize.Small}
                    aria-label={t("purchasing.article.variants.addOfferTo", { name: variant.name })}
                    onClick={() => setAddingTo(variant.id)}
                  >
                    <PlusIcon />
                    {t("purchasing.article.variants.addOffer")}
                  </Button>
                </div>
              ) : (
                <List label={t("purchasing.article.variants.offersOf", { name: variant.name })}>
                  {ofTheVariant.map(card)}
                  {isAddingHere ? additionIn(variant.id) : null}
                </List>
              )}
            </div>
          );
        })}
        {refused}
        <div className="article-inspector-actions" data-start="">
          {compare}
          <VariantAddition
            article={article}
            offers={shown}
            kind={NewVariant.Another}
            onAdded={(changedArticle, said) => void variantsChanged(changedArticle, said)}
          />
        </div>
      </section>
    );
  }

  const isAdding = addingTo === AMONG_THE_OFFERS;
  return (
    <section className="article-inspector-section" aria-labelledby={headingId}>
      <h2 id={headingId} className="article-inspector-heading" ref={heading} tabIndex={-1}>
        {t("purchasing.article.offers")}
        {shown.length === 0 ? null : <small> {shown.length}</small>}
      </h2>
      {shown.length === 0 && !isAdding ? (
        <p className="article-inspector-none">{t("purchasing.article.noOffer")}</p>
      ) : (
        <List label={t("purchasing.article.offers")}>
          {shown.map(card)}
          {isAdding ? additionIn() : null}
        </List>
      )}
      {refused}
      {isAdding ? null : (
        <div className="article-inspector-actions" data-start="">
          {compare}
          {/* The current offers go into the first variant: an article without one has none to make. */}
          {shown.length === 0 ? (
            <Button
              size={ButtonSize.Small}
              onClick={() => setAddingTo(AMONG_THE_OFFERS)}
              ref={addition}
            >
              <PlusIcon />
              {t("purchasing.article.addOffer")}
            </Button>
          ) : (
            <>
              <Menu
                trigger={{
                  label: t("purchasing.article.additions"),
                  icon: PlusIcon,
                  isLabelHidden: true,
                  size: ButtonSize.Small,
                }}
                triggerRef={addition}
                items={[
                  { value: Addition.Offer, label: t("purchasing.article.addOffer") },
                  { value: Addition.Variant, label: t("purchasing.article.variants.add") },
                ]}
                onChoose={(value) => {
                  if (value === Addition.Offer) {
                    setAddingTo(AMONG_THE_OFFERS);
                  } else {
                    setIsAddingAVariant(true);
                  }
                }}
              />
              <VariantAdditionPopover
                article={article}
                offers={shown}
                kind={NewVariant.First}
                anchor={addition}
                isOpen={isAddingAVariant}
                onOpenChange={setIsAddingAVariant}
                onAdded={(changedArticle, said) => void variantsChanged(changedArticle, said)}
              />
            </>
          )}
        </div>
      )}
    </section>
  );
}
