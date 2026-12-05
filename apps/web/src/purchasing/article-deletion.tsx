import { ButtonSize, ConfirmationDialog, Trash2Icon } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { Path } from "../routes/paths.ts";
import type { Article } from "./article-page.ts";

/**
 * The button that deletes the article, after a question that a destructive answer only confirms:
 * once the core has deleted it, or no longer has it, the list of the articles, read again, opens
 * on its first article; an article something uses is kept, and what uses it is said as the core
 * writes it, every offer and every recipe named.
 */
export function ArticleDeletion({
  article,
  onRefused,
  onDeleted,
}: {
  readonly article: Article;
  /** Says why the article was kept, or nothing when a new deletion is asked. */
  readonly onRefused: (refusal: string | undefined) => void;
  /** Says the article left, which the list reads again for. */
  readonly onDeleted: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();

  async function remove(): Promise<void> {
    onRefused(undefined);
    const deleted = await sent(() => answerOrError(desktopApi.deleteArticle(article.id)));
    if ("isUnreachable" in deleted) {
      onRefused(t("purchasing.article.unreachable"));
      return;
    }
    if ("data" in deleted || deleted.failure.kind === "unknown_article") {
      onDeleted();
      navigate(Path.Purchasing);
      return;
    }
    const { failure } = deleted;
    onRefused(
      failure.kind === "article_in_use"
        ? t("purchasing.article.articleInUse", { uses: failure.data.usesShown })
        : t("purchasing.article.changeFailed"),
    );
  }

  return (
    <ConfirmationDialog
      trigger={{
        label: t("purchasing.article.deleteArticle"),
        icon: Trash2Icon,
        size: ButtonSize.Small,
      }}
      title={t("purchasing.article.deleteArticleTitle")}
      sentence={t("purchasing.article.deleteArticleSentence", { name: article.name })}
      confirmLabel={t("purchasing.article.deleteArticle")}
      cancelLabel={t("purchasing.article.cancel")}
      isDestructive
      onConfirm={() => {
        void remove();
      }}
    />
  );
}
