import {
  Button,
  ButtonVariant,
  Line,
  Lines,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, ShownArticle, ShownOfferMove } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { ArticleChoice } from "./article-choice.tsx";
import type { Article, Offer } from "./article-page.ts";
import { SUPPLIER_BADGE } from "./supplier-report-cells.tsx";
import "./moves.css";

/** What a call that did not go through says: the sentence of the core, or that it did not answer. */
export function refusalOf<T>(
  t: TFunction,
  failed: Exclude<Sent<T, ErrorDto>, { data: T }>,
): string {
  return "isUnreachable" in failed ? t("purchasing.article.unreachable") : failed.failure.message;
}

/** The text of the sheet before the core previewed a move: the pack and its price, or its pack. */
function textOf(t: TFunction, offer: Offer): string {
  const pack = offer.packStartingASentence;
  return offer.currentPrice === null
    ? t("purchasing.article.move.textWithoutAPrice", { pack })
    : t("purchasing.article.move.text", {
        pack: t("purchasing.article.packAt", { pack, price: offer.currentPrice }),
      });
}

/** The lines of what a move or a merge changes, as the core writes them. */
export function ChangesShown({
  label,
  changes,
}: {
  readonly label: string;
  readonly changes: ShownOfferMove["changes"];
}): ReactElement {
  return (
    <SheetPart isDivided label={label}>
      <Lines>
        {changes.map((change) => (
          <Line
            key={change.label}
            label={change.label}
            {...(change.detail === null ? {} : { detail: change.detail })}
            {...(change.value === null ? {} : { value: change.value })}
          />
        ))}
      </Lines>
    </SheetPart>
  );
}

/**
 * The sheet "Déplacer l'offre de …" (mockup `Article-deplacer-offre`), opened from the menu "…" of
 * an offer: the supplier in its title with its truck, the pack and the price of the offer in its
 * text, "Vers l'article", the articles with their search, the note of the core under the article
 * chosen, and "Ce qui change" as the core previews the move to it, nothing written. "Déplacer"
 * sends the move once an article is chosen; a refusal of the core, of the preview or of the move,
 * is said in the sheet with its sentence, which stays open.
 */
export function OfferMoveSheet({
  article,
  offer,
  onMoved,
  onClose,
}: {
  readonly article: Article;
  /** The offer moved, the sheet open while there is one. */
  readonly offer: Offer | undefined;
  /** The offer went to the article chosen. */
  readonly onMoved: (to: ShownArticle) => void;
  readonly onClose: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const [chosen, setChosen] = useState<ShownArticle | undefined>(undefined);
  // The move to the article chosen as the core previews it, and why the core refused it.
  const [shown, setShown] = useState<ShownOfferMove | undefined>(undefined);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const [isMoving, setIsMoving] = useState(false);
  // The latest article chosen: a preview that answers after a later choice is dropped.
  const latest = useRef<string | undefined>(undefined);

  function close(): void {
    setChosen(undefined);
    setShown(undefined);
    setRefusal(undefined);
    latest.current = undefined;
    onClose();
  }

  async function choose(to: ShownArticle): Promise<void> {
    if (offer === undefined) {
      return;
    }
    setChosen(to);
    setShown(undefined);
    setRefusal(undefined);
    latest.current = to.id;
    const preview = await sent(() =>
      answerOrError(desktopApi.previewOfferMove(offer.id, to.id, null)),
    );
    if (latest.current !== to.id) {
      return;
    }
    if ("data" in preview) {
      setShown(preview.data);
    } else {
      setRefusal(refusalOf(t, preview));
    }
  }

  async function move(): Promise<void> {
    if (offer === undefined || chosen === undefined) {
      return;
    }
    setIsMoving(true);
    const moved = await sent(() => answerOrError(desktopApi.moveOffer(offer.id, chosen.id, null)));
    setIsMoving(false);
    if ("data" in moved) {
      close();
      onMoved(chosen);
      return;
    }
    setRefusal(refusalOf(t, moved));
  }

  if (offer === undefined) {
    return null;
  }
  return (
    <Sheet
      title={shown?.title ?? t("purchasing.article.move.title", { supplier: offer.supplier.name })}
      text={shown?.text ?? textOf(t, offer)}
      badge={SUPPLIER_BADGE}
      width={SheetWidth.Sale}
      open
      onOpenChange={(isOpen) => {
        if (!isOpen) {
          close();
        }
      }}
    >
      <SheetPart>
        <ArticleChoice
          label={t("purchasing.article.move.to")}
          chosen={chosen}
          type={null}
          without={article.id}
          hint={shown?.note}
          onChosen={(to) => void choose(to)}
        />
        {refusal === undefined ? null : (
          <p className="article-sheet-refusal" role="alert">
            {refusal}
          </p>
        )}
      </SheetPart>
      {shown === undefined ? null : (
        <ChangesShown label={t("purchasing.article.move.changes")} changes={shown.changes} />
      )}
      <SheetActions>
        <Button onClick={close}>{t("purchasing.article.cancel")}</Button>
        <Button
          variant={ButtonVariant.Primary}
          disabled={shown === undefined}
          busy={isMoving ? t("purchasing.article.move.moving") : undefined}
          onClick={() => void move()}
        >
          {t("purchasing.article.move.move")}
        </Button>
      </SheetActions>
    </Sheet>
  );
}
