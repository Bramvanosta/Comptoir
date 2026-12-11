import { BadgeSize, Button, ButtonVariant, Popover, Tag, TriggerLook } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { IconPicker } from "../recipes/icon-picker.tsx";
import { ArticleConversions, weightsOf } from "./article-conversions.tsx";
import { type ArticleChangeNotDone, ArticleName } from "./article-name.tsx";
import type { Article } from "./article-page.ts";
import { ARTICLE_TYPES, type ArticleType, TYPE_SHOWN } from "./article-types.ts";
import { badgeOfArticle } from "./article-types.ts";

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
 * The tag of the type of the article, which opens the choice of another: the type it has is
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
      trigger={{ look: TriggerLook.Tag, label: t(shown.label) }}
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
 * The badge of the icon of the article, which opens the grid of the catalogue to choose another,
 * written by the core; a refusal is said in the grid.
 */
function ArticleIcon({
  article,
  onChanged,
}: {
  readonly article: Article;
  readonly onChanged: (article: Article) => void;
}): ReactElement {
  const { t } = useTranslation();

  async function choose(icon: string): Promise<string | undefined> {
    const changed = await sent(() => answerOrError(desktopApi.changeArticle(article.id, { icon })));
    if ("data" in changed) {
      onChanged(changed.data);
      return undefined;
    }
    return "isUnreachable" in changed
      ? t("purchasing.article.unreachable")
      : t("purchasing.article.changeFailed");
  }

  return (
    <IconPicker
      icon={article.icon}
      name={article.name}
      badge={badgeOfArticle(article)}
      size={BadgeSize.Large}
      title={t("icons.ofTheArticle")}
      onChoose={choose}
    />
  );
}

/**
 * The head of the inspector of an article, Prune A's `InspectorHeader`: the badge of its icon,
 * which opens the grid of the catalogue, its name changed where it is shown, and its tags: its
 * type and its unit, which open the choice of another type and the conversions of the article,
 * each weight the article holds, `60 g la pièce`,
 * then how many variants it has, and how many recipes use it, as the core writes it, once read; and its menu "…" at the end.
 */
export function ArticleHeader({
  article,
  recipesShown,
  variantsShown,
  menu,
  onChanged,
  onConversionsChanged,
}: {
  readonly article: Article;
  /** How many recipes use the article, written: `6 recettes`; nothing while read, or for none. */
  readonly recipesShown: string | undefined;
  /** How many variants the article has, written: `3 variantes`; nothing without variants. */
  readonly variantsShown?: string;
  /** The menu "…" of the article, at the end of the head. */
  readonly menu: ReactNode;
  readonly onChanged: (article: Article) => void;
  /** The article once its conversions changed, which change the unit prices of its offers. */
  readonly onConversionsChanged: (article: Article) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <header className="article-inspector-head">
      <ArticleIcon article={article} onChanged={onChanged} />
      <div className="article-inspector-names">
        <ArticleName article={article} onChanged={onChanged} />
        <div className="article-inspector-tags">
          <TypeChip article={article} onChanged={onChanged} />
          <ArticleConversions article={article} onChanged={onConversionsChanged} />
          {weightsOf(article, t).map((weight) => (
            <Tag key={weight}>{weight}</Tag>
          ))}
          {variantsShown === undefined ? null : <Tag>{variantsShown}</Tag>}
          {recipesShown === undefined ? null : <Tag>{recipesShown}</Tag>}
        </div>
      </div>
      <div className="article-inspector-menu">{menu}</div>
    </header>
  );
}
