import { Button, ButtonSize, ButtonVariant, Field, PlusIcon, Select } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Created, useCreationAsked } from "../creation/creation-asked.ts";
import { ListInvitation } from "../listing/list-invitation.tsx";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ArticleCreationForm } from "./article-creation-form.tsx";
import { ALL_TYPES, type ArticleFilter, isFiltering, NO_FILTER } from "./article-filter.ts";
import { ARTICLE_TYPES } from "./article-types.ts";
import { ArticlesTable } from "./articles-table.tsx";
import { type ListedArticles, useListedArticles } from "./listed-articles.ts";

/**
 * How many articles there are, and how many have no price when some have none, as the core
 * counts and writes them.
 */
function summaryOf({ countShown, withoutPriceShown }: ListedArticles, t: TFunction): string {
  return withoutPriceShown === null
    ? countShown
    : t("purchasing.articles.summaryWithoutPrice", {
        summary: countShown,
        withoutPrice: withoutPriceShown,
      });
}

/**
 * What the search and the filter the articles were asked for keep, said while one of them is
 * used: how many articles, as the core writes them, or that none matches; nothing otherwise.
 */
function resultsOf({ askedFor, articles, keptShown }: ListedArticles, t: TFunction): string {
  if (!isFiltering(askedFor)) {
    return "";
  }
  return articles.length === 0 ? t("purchasing.articles.noMatch") : keptShown;
}

/** The search by name and the filter by type, which keep the articles shown. */
function FilterTools({
  filter,
  onChange,
}: {
  readonly filter: ArticleFilter;
  readonly onChange: (filter: ArticleFilter) => void;
}): ReactElement {
  const { t } = useTranslation();
  const types = [
    { value: ALL_TYPES, label: t("purchasing.articles.allTypes") },
    ...ARTICLE_TYPES.map((type) => ({
      value: type,
      label: t(`purchasing.articles.ofType.${type}`),
    })),
  ];
  return (
    <>
      <div className="purchasing-search">
        <Field
          label={t("purchasing.articles.search")}
          isLabelHidden
          placeholder={t("purchasing.articles.search")}
          value={filter.search}
          onValueChange={(search) => onChange({ ...filter, search })}
        />
      </div>
      <div className="purchasing-type">
        <Select
          label={t("purchasing.articles.typeFilter")}
          isLabelHidden
          options={types}
          value={filter.type}
          onValueChange={(type) => {
            const chosen =
              type === ALL_TYPES ? ALL_TYPES : ARTICLE_TYPES.find((one) => one === type);
            if (chosen !== undefined) {
              onChange({ ...filter, type: chosen });
            }
          }}
        />
      </div>
    </>
  );
}

/**
 * The articles the core kept, with the search, the filter by type and the creation of an article
 * above them; with no article at all, the invitation to create the first one in their place. How
 * many there are is said in the head of the screen.
 */
function ArticlesShown({
  listed,
  hasFailed,
  filter,
  onFilter,
  onReadAgain,
  onSummary,
}: {
  readonly listed: ListedArticles;
  /** That the core did not answer the last filter: what was listed stays, and it is said. */
  readonly hasFailed: boolean;
  readonly filter: ArticleFilter;
  readonly onFilter: (filter: ArticleFilter) => void;
  /** Asks the core again for the filter of now. */
  readonly onReadAgain: () => void;
  readonly onSummary: (summary: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [isCreating, setIsCreating] = useState(false);
  useCreationAsked(Created.Article, () => setIsCreating(true));
  const newArticle = useRef<HTMLElement>(null);
  const summary = summaryOf(listed, t);
  const shown = listed.articles;
  const isEmpty = listed.count === 0;
  useEffect(() => onSummary(isEmpty ? "" : summary), [onSummary, isEmpty, summary]);

  function stopCreating(): void {
    setIsCreating(false);
    // The button that opened the form, or the invitation's, which the form replaced.
    requestAnimationFrame(() => newArticle.current?.focus());
  }

  return (
    <>
      {isEmpty ? null : (
        <div className="purchasing-tools">
          <FilterTools filter={filter} onChange={onFilter} />
          <Button
            variant={ButtonVariant.Primary}
            onClick={() => setIsCreating(true)}
            ref={newArticle}
          >
            <PlusIcon />
            {t("purchasing.articles.newArticle")}
          </Button>
          {/* There before the search, so that what it then says is announced. */}
          <p className="purchasing-results" role="status" aria-live="polite">
            {hasFailed ? t("purchasing.articles.loadFailed") : resultsOf(listed, t)}
          </p>
          {hasFailed ? (
            <Button size={ButtonSize.Small} onClick={onReadAgain}>
              {t("listing.retry")}
            </Button>
          ) : null}
        </div>
      )}
      {isCreating ? <ArticleCreationForm onCancel={stopCreating} /> : null}
      {isEmpty && !isCreating ? (
        <ListInvitation
          none={t("purchasing.articles.none")}
          invitation={t("purchasing.articles.noneInvitation")}
          action={t("purchasing.articles.createFirst")}
          onAct={() => setIsCreating(true)}
          ref={newArticle}
        />
      ) : null}
      {isEmpty ? null : (
        <>
          {shown.length === 0 ? null : <ArticlesTable articles={shown} />}
          <p className="purchasing-note">{t("purchasing.articles.note")}</p>
        </>
      )}
    </>
  );
}

/**
 * The list once asked: nothing while it loads, the articles, or the failure and a new try. A
 * failure after the first answer keeps the articles listed and says it beside them.
 */
function ArticlesList({
  onRetry,
  onSummary,
}: {
  readonly onRetry: () => void;
  readonly onSummary: (summary: string) => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const [filter, setFilter] = useState(NO_FILTER);
  const { listed, hasFailed, readAgain } = useListedArticles(filter);
  if (listed !== undefined) {
    return (
      <ArticlesShown
        listed={listed}
        hasFailed={hasFailed}
        filter={filter}
        onFilter={setFilter}
        onReadAgain={readAgain}
        onSummary={onSummary}
      />
    );
  }
  return hasFailed ? (
    <ListingFailure message={t("purchasing.articles.loadFailed")} onRetry={onRetry} />
  ) : null;
}

/**
 * The tab Articles of Purchasing: the articles, those without a price first with the reason, each
 * with its preferred offer and its unit price, which a search by name and a filter by type keep,
 * and the creation of an article, which opens its page.
 */
export function ArticlesTab({
  onSummary,
}: {
  /** Says how many articles there are, which the head of the screen shows. */
  readonly onSummary: (summary: string) => void;
}): ReactElement {
  // Each try mounts the list again, which asks the core again.
  const [tries, setTries] = useState(0);
  return (
    <div className="purchasing-panel">
      <ArticlesList
        key={tries}
        onRetry={() => setTries((count) => count + 1)}
        onSummary={onSummary}
      />
    </div>
  );
}
