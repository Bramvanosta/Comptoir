import { Popover, TriggerLook } from "@comptoir/ui";
import { type ReactElement, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { ConversionsForm } from "../purchasing/article-conversions.tsx";
import type { Article } from "../purchasing/article-page.ts";

/**
 * "Sans conversion" on the line of an ingredient the cost cannot convert, which opens the
 * conversions of its article where it is: the weight of a piece and of a litre, none set for it,
 * the weight of a litre of water suggested in its field, to be checked. Once the article has them,
 * the line and the cost are read again. The article is read with the line, so that its form is
 * there when it opens; until it is, or when it cannot be, the line says "Sans conversion" alone.
 */
export function MissingWeight({
  articleId,
  name,
  onChanged,
}: {
  readonly articleId: string;
  /** The name of the article, which names what the text opens. */
  readonly name: string;
  readonly onChanged: () => Promise<void>;
}): ReactElement {
  const { t } = useTranslation();
  const [article, setArticle] = useState<Article | undefined>(undefined);
  const [isOpen, setIsOpen] = useState(false);
  useEffect(() => {
    let isCurrent = true;
    void sent(() => answerOrError(desktopApi.readArticle(articleId))).then((read) => {
      if (isCurrent && "data" in read) {
        setArticle(read.data);
      }
    });
    return () => {
      isCurrent = false;
    };
  }, [articleId]);
  if (article === undefined) {
    return <>{t("recipes.page.withoutConversion")}</>;
  }
  return (
    <Popover
      trigger={{
        look: TriggerLook.Text,
        label: t("recipes.page.withoutConversion"),
        name: t("recipes.page.missingWeight.name", { name }),
        isPopUp: true,
      }}
      label={t("purchasing.article.conversionsTitle")}
      open={isOpen}
      onOpenChange={setIsOpen}
    >
      <p className="article-popover-title" aria-hidden="true">
        {t("recipes.page.missingWeight.title", { name })}
      </p>
      <ConversionsForm
        article={article}
        usual={{ litreWeight: t("recipes.page.missingWeight.usualLitre") }}
        onChanged={(changed) => {
          setIsOpen(false);
          setArticle(changed);
          void onChanged();
        }}
        onCancel={() => setIsOpen(false)}
      />
    </Popover>
  );
}
