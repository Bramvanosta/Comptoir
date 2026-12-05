import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonVariant,
  Content,
  DownloadIcon,
  EmptyState,
  iconOfKey,
  LeafIcon,
  PackageIcon,
  PlusIcon,
  Select,
  Split,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useEffect, useEffectEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate, useParams } from "react-router";
import { desktopApi } from "../api/desktop-client.ts";
import { Created, useCreationAsked } from "../creation/creation-asked.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ArticleCreationSheet } from "./article-creation-sheet.tsx";
import { ALL_TYPES, type ArticleFilter, isFiltering, NO_FILTER } from "./article-filter.ts";
import { ArticleInspector } from "./article-inspector.tsx";
import { ARTICLE_TYPES } from "./article-types.ts";
import { ArticlesTable } from "./articles-table.tsx";
import { type ListedArticles, useListedArticles } from "./listed-articles.ts";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";
import "./article-page.css";
import "./purchasing.css";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";

/**
 * How many articles there are, and how many have no price when some have none, as the core
 * counts and writes them; that there is none.
 */
function summaryOf({ count, countShown, withoutPriceShown }: ListedArticles, t: TFunction): string {
  if (count === 0) {
    return t("purchasing.articles.none");
  }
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

/** The pop-up of the type, which keeps the articles of one type. */
function TypeFilter({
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
    <div className="purchasing-type">
      <Select
        label={t("purchasing.articles.typeFilter")}
        isLabelHidden
        options={types}
        value={filter.type}
        onValueChange={(type) => {
          const chosen = type === ALL_TYPES ? ALL_TYPES : ARTICLE_TYPES.find((one) => one === type);
          if (chosen !== undefined) {
            onChange({ ...filter, type: chosen });
          }
        }}
      />
    </div>
  );
}

/** The badges of the three types of article, as Prune A draws them over the empty list. */
const MARKS_OF_THE_TYPES = [
  { colour: BadgeColour.TypeIngredient, icon: LeafIcon },
  { colour: BadgeColour.TypeEmballage, icon: PackageIcon },
  { colour: BadgeColour.TypeRevendu, icon: iconOfKey("coffee", LeafIcon) },
];

/**
 * The list with no article at all: the badges of the three types, what an article is, "Nouvel
 * article" and "Importer des données…", which starts the import of the menu Fichier, its dialogs
 * the shell's. An import that does not start is said under the buttons.
 */
function ArticlesEmpty({ onCreate }: { readonly onCreate: () => void }): ReactElement {
  const { t } = useTranslation();
  const [hasImportFailed, setHasImportFailed] = useState(false);

  function startImport(): void {
    setHasImportFailed(false);
    desktopApi.startImport().catch(() => setHasImportFailed(true));
  }

  return (
    <EmptyState
      marks={MARKS_OF_THE_TYPES}
      title={t("purchasing.articles.empty.title")}
      text={t("purchasing.articles.empty.text")}
    >
      <div className="purchasing-empty-actions">
        <Button variant={ButtonVariant.Primary} onClick={onCreate}>
          <PlusIcon />
          {t("purchasing.articles.newArticle")}
        </Button>
        <Button onClick={startImport}>
          <DownloadIcon />
          {t("purchasing.articles.empty.import")}
        </Button>
        {hasImportFailed ? (
          <p className="purchasing-empty-failure" role="alert">
            {t("purchasing.articles.empty.importFailed")}
          </p>
        ) : null}
      </div>
    </EmptyState>
  );
}

/**
 * What the search and the type keep, said while one of them is used: read to assistive
 * technology, and shown to the eye when none matches or the core did not answer, with a new try.
 */
function ArticlesResults({
  listed,
  hasFailed,
  onReadAgain,
}: {
  readonly listed: ListedArticles;
  readonly hasFailed: boolean;
  readonly onReadAgain: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const said = hasFailed ? t("purchasing.articles.loadFailed") : resultsOf(listed, t);
  const isShown = hasFailed || (isFiltering(listed.askedFor) && listed.articles.length === 0);
  return (
    <div className="purchasing-results" data-shown={isShown ? "" : undefined}>
      {/* There before the search, so that what it then says is announced. */}
      <p role="status" aria-live="polite" className={isShown ? undefined : "visually-hidden"}>
        {said}
      </p>
      {hasFailed ? (
        <Button size={ButtonSize.Small} onClick={onReadAgain}>
          {t("listing.retry")}
        </Button>
      ) : null}
    </div>
  );
}

/** The article the address names, or else the first the table shows; none in an empty table. */
function selectedOf(
  articles: ListedArticles["articles"],
  chosen: string | undefined,
): string | undefined {
  return chosen ?? articles[0]?.id;
}

/**
 * The articles the core kept, under the toolbar with how many there are, the pop-up of the type,
 * the search and "Nouvel article": the table, and the inspector of the article selected; with no
 * article at all, the empty state in their place.
 */
function ListedArticlesShown({
  listed,
  chosen,
  hasFailed,
  filter,
  onFilter,
  onReadAgain,
}: {
  readonly listed: ListedArticles;
  /** The article the address names, if it names one. */
  readonly chosen: string | undefined;
  /** That the core did not answer the last filter: what was listed stays, and it is said. */
  readonly hasFailed: boolean;
  readonly filter: ArticleFilter;
  readonly onFilter: (filter: ArticleFilter) => void;
  /** Asks the core again for the filter of now. */
  readonly onReadAgain: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [isCreating, setIsCreating] = useState(false);
  useCreationAsked(Created.Article, () => setIsCreating(true));
  const { isHidden } = usePendingRemovals();
  // An article deleted behind its banner leaves the table at once.
  const articles = listed.articles.filter(({ id }) => !isHidden(id));
  const isEmpty = listed.count === 0;
  const selected = selectedOf(articles, chosen);

  const toolbar = (
    <ScreenToolbar title={t("purchasing.tabs.articles")} subtitle={summaryOf(listed, t)}>
      {isEmpty ? null : (
        <>
          <TypeFilter filter={filter} onChange={onFilter} />
          <ScreenSearchField
            label={t("purchasing.articles.search")}
            value={filter.search}
            onValueChange={(search) => onFilter({ ...filter, search })}
            shortcut="⌘F"
          />
        </>
      )}
      <ArticleCreationSheet isOpen={isCreating} onOpenChange={setIsCreating} />
    </ScreenToolbar>
  );
  if (isEmpty) {
    return (
      <Content>
        {toolbar}
        <ArticlesEmpty onCreate={() => setIsCreating(true)} />
      </Content>
    );
  }
  return (
    <Split>
      {toolbar}
      <Content>
        <div className="purchasing-articles">
          <ArticlesResults listed={listed} hasFailed={hasFailed} onReadAgain={onReadAgain} />
          {articles.length === 0 ? null : (
            <ArticlesTable
              articles={articles}
              selected={selected}
              onSelect={(id) =>
                void navigate(generatePath(Path.Article, { id }), { replace: true })
              }
            />
          )}
        </div>
      </Content>
      {selected === undefined ? null : (
        <ArticleInspector id={selected} onListChanged={onReadAgain} />
      )}
    </Split>
  );
}

/**
 * Reads the articles again once a deletion is sent behind its banner, the sidebar's counts with
 * them; the deletions sent before the list opened are in its first answer.
 */
function useReadAfterADeletion(readAgain: () => void): void {
  const { sentCount } = usePendingRemovals();
  const readAfterTheDeletion = useEffectEvent(readAgain);
  const sentBefore = useRef(sentCount);
  useEffect(() => {
    if (sentCount !== sentBefore.current) {
      sentBefore.current = sentCount;
      readAfterTheDeletion();
    }
  }, [sentCount]);
}

/**
 * The list once asked: the toolbar alone while it loads, the articles, or the failure and a new
 * try. A failure after the first answer keeps the articles listed and says it beside them. The
 * counts of the sidebar are read once the list answered, and again with it. An article the
 * address names that the list does not hold, one just created, reads the list again.
 */
function ArticlesList({ onRetry }: { readonly onRetry: () => void }): ReactElement {
  const { t } = useTranslation();
  const { id: chosen } = useParams();
  const [filter, setFilter] = useState(NO_FILTER);
  const { listed, hasFailed, readAgain } = useListedArticles(filter);
  useReadAfterADeletion(readAgain);
  usePurchasingInTheSidebar(PurchasingSubEntry.Articles, {
    isAsked: listed !== undefined,
    counted: listed === undefined ? "" : `${listed.countShown} ${listed.withoutPriceShown}`,
  });
  const isListed = listed?.articles.some(({ id }) => id === chosen) ?? true;
  const isFiltered = listed === undefined || isFiltering(listed.askedFor);
  // biome-ignore lint/correctness/useExhaustiveDependencies: the article chosen is what asks again.
  useEffect(() => {
    if (chosen !== undefined && !isListed && !isFiltered) {
      readAgain();
    }
  }, [chosen]);
  if (listed !== undefined) {
    return (
      <ListedArticlesShown
        listed={listed}
        chosen={chosen}
        hasFailed={hasFailed}
        filter={filter}
        onFilter={setFilter}
        onReadAgain={readAgain}
      />
    );
  }
  return (
    <Content>
      <ScreenToolbar title={t("purchasing.tabs.articles")} />
      {hasFailed ? (
        <ListingFailure message={t("purchasing.articles.loadFailed")} onRetry={onRetry} />
      ) : null}
    </Content>
  );
}

/**
 * Articles (CPT-06.5, CPT-25.20), one screen of the table and the inspector: the articles, those
 * without a price first with the reason, each with its icon, its preferred offer and its unit
 * price, which the pop-up of the type and the search keep; the inspector of the article the
 * address names, or of the first; and the creation of an article, which selects its row. The same
 * screen at the address of Articles and at that of an article.
 */
export function ArticlesScreen(): ReactElement {
  // Each try mounts the list again, which asks the core again.
  const [tries, setTries] = useState(0);
  return <ArticlesList key={tries} onRetry={() => setTries((count) => count + 1)} />;
}
