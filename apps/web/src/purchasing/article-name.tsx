import { InlineField, InlineFieldSize } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import type { Article } from "./article-page.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";

/** A change of an article the core refused, or did not answer. */
export type ArticleChangeNotDone = Exclude<Sent<Article, ErrorDto>, { data: Article }>;

/** What is said beside the name when the core refused it, or did not answer. */
function refusalOf(t: TFunction, failed: ArticleChangeNotDone): string {
  if ("isUnreachable" in failed) {
    return t("purchasing.article.unreachable");
  }
  const { failure } = failed;
  if (failure.kind === "article_name_already_used") {
    return failure.data.article === undefined
      ? t("purchasing.creation.nameUsedByAnother")
      : t("purchasing.creation.nameUsed", { name: failure.data.article.name });
  }
  if (failure.kind !== "invalid_input") {
    return t("purchasing.article.changeFailed");
  }
  return t(
    failure.data.reason === "empty"
      ? "purchasing.creation.nameMissing"
      : "purchasing.creation.nameRefused",
  );
}

/**
 * The name of the article, changed where it is shown: the title of the page, an inline field.
 * What is typed is sent as typed, and the core's refusal is said beside it.
 */
export function ArticleName({
  article,
  onChanged,
}: {
  readonly article: Article;
  readonly onChanged: (article: Article) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [error, setError] = useState<string | undefined>(undefined);

  async function rename(typed: string): Promise<boolean> {
    const renamed = await sent(() =>
      answerOrError(desktopApi.changeArticle(article.id, { name: typed })),
    );
    if ("data" in renamed) {
      setError(undefined);
      onChanged(renamed.data);
      return true;
    }
    setError(refusalOf(t, renamed));
    return false;
  }

  return (
    <>
      {/* The title as assistive technology reads it; the field shows it to the eye. */}
      <h1 className="visually-hidden">{article.name}</h1>
      <InlineField
        label={t("purchasing.article.name")}
        value={article.name}
        maxLength={LONGEST_NAME}
        size={InlineFieldSize.Title}
        onCommit={rename}
        onRevert={() => setError(undefined)}
        {...(error === undefined ? {} : { error })}
      />
    </>
  );
}
