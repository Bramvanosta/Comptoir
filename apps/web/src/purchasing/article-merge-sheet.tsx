import {
  Button,
  ButtonVariant,
  Select,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  Text,
  TextSize,
  TextTone,
} from "@comptoir/ui";
import { type ReactElement, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownArticle, ShownArticleMerge, ShownOffer } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { ArticleChoice } from "./article-choice.tsx";
import type { Article } from "./article-page.ts";
import { badgeOfArticle } from "./article-types.ts";
import { ChangesShown, refusalOf } from "./offer-move-sheet.tsx";
import "./moves.css";

/** The preferred offer of an article, as its offers are read; none when it has none or they failed. */
async function preferredOf(articleId: string): Promise<ShownOffer | undefined> {
  const listed = await desktopApi.listOffersOfArticle(articleId).catch(() => undefined);
  return listed?.offers.find(({ isPreferred }) => isPreferred);
}

/** The preferred offers of the article kept and of the article merged, when both have one. */
type BothOffers = readonly [ShownOffer, ShownOffer];

/**
 * The sheet "Fusionner …" (mockup `Article-fusionner`), opened from the menu "…" of an article:
 * the article merged in its title with its badge and the text of the core, "Garder", the articles
 * of its type with their search, the note of the core under the article kept, "Offre retenue"
 * when both articles have one, and "Ce que la fusion change" as the core previews it, nothing
 * written, then what a recipe holding both keeps and where the merge is undone. "Fusionner" sends
 * the merge once an article is kept and its last choice previewed, with the preferred offer of
 * that preview; a refusal of the core is said in the sheet with its sentence, which stays open,
 * "Offre retenue" kept.
 */
export function ArticleMergeSheet({
  article,
  isOpen,
  onMerged,
  onClose,
}: {
  /** The article merged. */
  readonly article: Article;
  readonly isOpen: boolean;
  /** The article was merged into the one kept. */
  readonly onMerged: (kept: ShownArticle) => void;
  readonly onClose: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const [kept, setKept] = useState<ShownArticle | undefined>(undefined);
  const [both, setBoth] = useState<BothOffers | undefined>(undefined);
  // The preferred offer chosen in "Offre retenue", `null` for the core's choice.
  const [chosenOffer, setChosenOffer] = useState<string | null>(null);
  const [shown, setShown] = useState<ShownArticleMerge | undefined>(undefined);
  const [isPreviewing, setIsPreviewing] = useState(false);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const [isMerging, setIsMerging] = useState(false);
  // The latest request previewed: a preview that answers after a later one is dropped.
  const latest = useRef(0);

  function close(): void {
    setKept(undefined);
    setBoth(undefined);
    setChosenOffer(null);
    setShown(undefined);
    setIsPreviewing(false);
    setRefusal(undefined);
    latest.current += 1;
    onClose();
  }

  /**
   * Previews the merge into the article kept with the preferred offer chosen, or the core's; a
   * new article kept reads the preferred offers of both. While it is asked, "Fusionner" waits;
   * the newest choice wins.
   */
  async function preview(
    into: ShownArticle,
    preferredOfferId: string | null,
    isNewlyKept: boolean,
  ): Promise<void> {
    latest.current += 1;
    const asked = latest.current;
    setRefusal(undefined);
    setIsPreviewing(true);
    const [answer, offers] = await Promise.all([
      sent(() =>
        answerOrError(desktopApi.previewArticleMerge(into.id, article.id, preferredOfferId)),
      ),
      isNewlyKept ? Promise.all([preferredOf(into.id), preferredOf(article.id)]) : undefined,
    ]);
    if (asked !== latest.current) {
      return;
    }
    setIsPreviewing(false);
    if (offers !== undefined) {
      const [ofTheKept, ofTheMerged] = offers;
      setBoth(
        ofTheKept === undefined || ofTheMerged === undefined ? undefined : [ofTheKept, ofTheMerged],
      );
    }
    if ("data" in answer) {
      setShown(answer.data);
    } else {
      setShown(undefined);
      setRefusal(refusalOf(t, answer));
    }
  }

  async function merge(): Promise<void> {
    if (kept === undefined || shown === undefined || isPreviewing) {
      return;
    }
    setIsMerging(true);
    const merged = await sent(() =>
      answerOrError(desktopApi.mergeArticles(kept.id, article.id, shown.preferredOfferId)),
    );
    setIsMerging(false);
    if ("data" in merged) {
      close();
      onMerged(kept);
      return;
    }
    setRefusal(refusalOf(t, merged));
  }

  if (!isOpen) {
    return null;
  }
  return (
    <Sheet
      title={shown?.title ?? t("purchasing.article.merge.title", { name: article.name })}
      text={shown?.text ?? t("purchasing.article.merge.text", { name: article.name })}
      badge={badgeOfArticle(article)}
      width={SheetWidth.Consequences}
      open
      onOpenChange={(open) => {
        if (!open) {
          close();
        }
      }}
    >
      <SheetPart>
        <ArticleChoice
          label={t("purchasing.article.merge.keep")}
          chosen={kept}
          type={article.type}
          without={article.id}
          hint={shown?.note}
          onChosen={(into) => {
            setKept(into);
            setBoth(undefined);
            setChosenOffer(null);
            setShown(undefined);
            void preview(into, null, true);
          }}
        />
        {kept === undefined || both === undefined ? null : (
          <Select
            label={t("purchasing.article.merge.preferredOffer")}
            options={both.map((offer) => ({
              value: offer.id,
              label: t("purchasing.articles.offer", {
                supplier: offer.supplier.name,
                pack: offer.pack,
              }),
            }))}
            value={chosenOffer ?? shown?.preferredOfferId ?? both[0].id}
            onValueChange={(offerId) => {
              setChosenOffer(offerId);
              void preview(kept, offerId, false);
            }}
          />
        )}
        {refusal === undefined ? null : (
          <p className="article-sheet-refusal" role="alert">
            {refusal}
          </p>
        )}
      </SheetPart>
      {shown === undefined ? null : (
        <>
          <ChangesShown label={t("purchasing.article.merge.changes")} changes={shown.changes} />
          <SheetPart>
            <Text tone={TextTone.Muted} size={TextSize.Small}>
              {shown.footnote}
            </Text>
          </SheetPart>
        </>
      )}
      <SheetActions>
        <Button onClick={close}>{t("purchasing.article.cancel")}</Button>
        <Button
          variant={ButtonVariant.Primary}
          disabled={shown === undefined || isPreviewing}
          busy={isMerging ? t("purchasing.article.merge.merging") : undefined}
          onClick={() => void merge()}
        >
          {t("purchasing.article.merge.merge")}
        </Button>
      </SheetActions>
    </Sheet>
  );
}
