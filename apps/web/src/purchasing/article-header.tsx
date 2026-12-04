import { Button, ButtonVariant, Popover, TriggerLook } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ArticleConversions } from "./article-conversions.tsx";
import { type ArticleChangeNotDone, ArticleName } from "./article-name.tsx";
import type { Article } from "./article-page.ts";
import { ARTICLE_TYPES, type ArticleType, TYPE_SHOWN } from "./article-types.ts";

/** What is said in the choice of the type when the core refused it, or did not answer. */
function refusalOfAType(t: TFunction, failed: ArticleChangeNotDone): string {
  if ("isUnreachable" in failed) {
    return t("purchasing.article.unreachable");
  }
  const { failure } = failed;
  if (failure.kind === "article_used_as_an_ingredient") {
    return t("purchasing.article.usedAsAnIngredient", { recipes: failure.data.recipesUsingIt });
  }
  return t("purchasing.article.changeFailed");
}

/**
 * The chip of the type of the article, which opens the choice of another: the type it has is
 * pressed, another is sent at once. A change to packaging the core refuses, since a recipe uses the
 * article as an ingredient, is said in the choice with the recipes named.
 */
function TypeChip({
  article,
  onChanged,
}: {
  readonly article: Article;
  readonly onChanged: (article: Article) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const [sending, setSending] = useState<ArticleType | undefined>(undefined);
  const shown = TYPE_SHOWN[article.type];

  function open(isOpened: boolean): void {
    setIsOpen(isOpened);
    setRefusal(undefined);
  }

  async function choose(type: ArticleType): Promise<void> {
    if (type === article.type) {
      open(false);
      return;
    }
    setSending(type);
    const changed = await sent(() => answerOrError(desktopApi.changeArticle(article.id, { type })));
    setSending(undefined);
    if ("data" in changed) {
      open(false);
      onChanged(changed.data);
      return;
    }
    setRefusal(refusalOfAType(t, changed));
  }

  return (
    <Popover
      trigger={{
        look: TriggerLook.Chip,
        label: t(shown.label),
        badge: { colour: shown.colour, icon: shown.icon },
      }}
      label={t("purchasing.article.typeTitle")}
      open={isOpen}
      onOpenChange={open}
    >
      <p className="ui-label">{t("purchasing.article.typeTitle")}</p>
      {ARTICLE_TYPES.map((type) => {
        const { icon: TypeIcon, label } = TYPE_SHOWN[type];
        return (
          <Button
            key={type}
            aria-pressed={type === article.type}
            variant={type === article.type ? ButtonVariant.Primary : ButtonVariant.Secondary}
            busy={sending === type ? t("purchasing.article.changing") : undefined}
            onClick={() => choose(type)}
          >
            <TypeIcon aria-hidden />
            {t(label)}
          </Button>
        );
      })}
      {refusal === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {refusal}
        </p>
      )}
    </Popover>
  );
}

/**
 * The head of the page of an article: the toolbar with the badge of its type, its name and what
 * acts on the whole article; then its name changed where it is shown and the chips of its type and
 * of its unit, which open the choice of another type and the conversions of the article.
 */
export function ArticleHeader({
  article,
  onChanged,
  onConversionsChanged,
  actions,
}: {
  readonly article: Article;
  readonly onChanged: (article: Article) => void;
  /** The article once its conversions changed, which change the unit prices of its offers. */
  readonly onConversionsChanged: (article: Article) => void;
  readonly actions: ReactNode;
}): ReactElement {
  const { t } = useTranslation();
  const shown = TYPE_SHOWN[article.type];
  return (
    <header className="article-page-head">
      <ScreenToolbar
        title={article.name}
        subtitle={t("purchasing.article.where")}
        isReachedFromAList
        badge={{ colour: shown.colour, icon: shown.icon }}
      >
        {actions}
      </ScreenToolbar>
      <div className="article-page-facts">
        <div className="article-page-title">
          <div className="article-page-names">
            <ArticleName article={article} onChanged={onChanged} />
          </div>
        </div>
        <div className="article-page-chips">
          <TypeChip article={article} onChanged={onChanged} />
          <ArticleConversions article={article} onChanged={onConversionsChanged} />
        </div>
      </div>
    </header>
  );
}
