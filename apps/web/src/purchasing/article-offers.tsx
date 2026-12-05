import { Button, ButtonSize, List, PlusIcon } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import type { Article, Offer } from "./article-page.ts";
import { OfferAdditionForm } from "./offer-addition-form.tsx";
import { OfferLine } from "./offer-line.tsx";

export type ArticleOffersProps = {
  readonly article: Article;
  /** The offers, each with what the core writes of it. */
  readonly offers: readonly Offer[];
  /**
   * Reads the offers again with their unit prices, after an offer is chosen, added or deleted;
   * answers them when that read is the one the page shows, nothing when it failed or a later one
   * superseded it.
   */
  readonly onChanged: () => Promise<readonly Offer[] | undefined>;
  /** Says what changed in the status region of the page, which announces it. */
  readonly onSaid: (said: string) => void;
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
  return deleted.failure.kind === "offer_is_preferred"
    ? t("purchasing.article.offerIsPreferred")
    : t("purchasing.article.changeFailed");
}

/**
 * The offers of the article in the inspector, "Offres" and how many: rows of Prune A's `List`, the
 * preferred one first and selected, each other with its difference to the preferred one; the
 * button that adds an offer, and its form, the last row of the list. Making an offer the preferred one moves the selection
 * to it and the focus to its row; a refusal is said under the rows.
 */
export function ArticleOffers({
  article,
  offers,
  onChanged,
  onSaid,
}: ArticleOffersProps): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const [choosing, setChoosing] = useState<string | undefined>(undefined);
  const [isAdding, setIsAdding] = useState(false);
  // How many times the form closed: the button that opens it takes the focus once it is drawn
  // again, which an answer of the core may come before.
  const [additionsClosed, setAdditionsClosed] = useState(0);
  const lines = useRef(new Map<string, HTMLLIElement>());
  const heading = useRef<HTMLHeadingElement>(null);
  const addition = useRef<HTMLElement>(null);

  useEffect(() => {
    if (additionsClosed > 0) {
      addition.current?.focus();
    }
  }, [additionsClosed]);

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

  async function remove(offer: Offer): Promise<void> {
    setRefusal(undefined);
    const refused = await deletionOf(t, offer);
    if (refused !== undefined) {
      setRefusal(refused);
      return;
    }
    await onChanged();
    onSaid(t("purchasing.article.offerDeleted"));
    heading.current?.focus();
  }

  return (
    <section className="article-inspector-section" aria-labelledby={headingId}>
      <h2 id={headingId} className="article-inspector-heading" ref={heading} tabIndex={-1}>
        {t("purchasing.article.offers")}
        {offers.length === 0 ? null : <small> {offers.length}</small>}
      </h2>
      {offers.length === 0 && !isAdding ? (
        <p className="article-inspector-none">{t("purchasing.article.noOffer")}</p>
      ) : (
        <List label={t("purchasing.article.offers")}>
          {offers.map((offer) => (
            <OfferLine
              key={offer.id}
              offer={offer}
              isChoosing={choosing === offer.id}
              onChoose={() => choose(offer)}
              onDelete={() => remove(offer)}
              ref={(line) => {
                if (line === null) {
                  lines.current.delete(offer.id);
                } else {
                  lines.current.set(offer.id, line);
                }
              }}
            />
          ))}
          {isAdding ? (
            <OfferAdditionForm
              article={article}
              onAdded={async (added) => {
                setIsAdding(false);
                // The offer added is named as the core writes it once the offers are read again;
                // when that read failed or a later one superseded it, by its supplier alone: the
                // addition is said either way, so that it is not made twice.
                const shown = (await onChanged())?.find(({ id }) => id === added.id);
                onSaid(
                  shown === undefined
                    ? t("purchasing.article.addedOfSupplier", { supplier: added.supplier.name })
                    : t("purchasing.article.added", {
                        offer: t("purchasing.articles.offer", {
                          supplier: shown.supplier.name,
                          pack: shown.pack,
                        }),
                      }),
                );
                setAdditionsClosed((count) => count + 1);
              }}
              onCancel={() => {
                setIsAdding(false);
                setAdditionsClosed((count) => count + 1);
              }}
            />
          ) : null}
        </List>
      )}
      {refusal === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {refusal}
        </p>
      )}
      {isAdding ? null : (
        <div className="article-inspector-actions" data-start="">
          <Button size={ButtonSize.Small} onClick={() => setIsAdding(true)} ref={addition}>
            <PlusIcon />
            {t("purchasing.article.addOffer")}
          </Button>
        </div>
      )}
    </section>
  );
}
