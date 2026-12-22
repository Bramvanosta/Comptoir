import {
  Badge,
  BadgeSize,
  Button,
  ButtonSize,
  Popover,
  TriggerLook,
  whenPointerMoves,
} from "@comptoir/ui";
import {
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
  useId,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { ArticleType, ShownArticle, ShownArticles } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { type AskedListing, useAskedListing } from "../listing/asked-listing.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { badgeOfArticle } from "./article-types.ts";
import { kindOfArticle } from "./articles-table.tsx";

/**
 * The articles whose name holds what was typed, of the type given or of any, without the article
 * the choice is made for, as the core keeps, orders and counts them (`useAskedListing`): asked at
 * once when the popover opens, again once the typing rests, the last answer kept while asking and
 * when the core fails.
 */
function useArticlesFound(
  typed: string,
  type: ArticleType | null,
  without: string,
): AskedListing<ShownArticles> {
  return useAskedListing(() => desktopApi.listArticles({ search: typed, type, without }), {
    atOnce: `${type ?? ""} ${without}`,
    resting: typed.trim(),
  });
}

/**
 * The search of the articles in the popover of the choice: the field, then the articles found,
 * each with its badge, its name and its type, the article chosen marked. The focus stays in the
 * field while the arrows walk the list (`aria-activedescendant`), the article chosen first
 * highlighted, else the first; Enter or a press chooses it.
 */
function ArticleSearch({
  chosen,
  type,
  without,
  field,
  onChosen,
}: {
  readonly chosen: ShownArticle | undefined;
  readonly type: ArticleType | null;
  readonly without: string;
  readonly field: RefObject<HTMLInputElement | null>;
  readonly onChosen: (article: ShownArticle) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState("");
  const [active, setActive] = useState<string | undefined>(undefined);
  const asked = useArticlesFound(typed, type, without);
  const found = asked.listed?.articles ?? [];
  const id = useId();
  // Read from the composition's own events, never `isComposing`, which WebKit gets wrong (as
  // `ProposalField` does).
  const isComposing = useRef(false);
  const keys = found.map((article) => article.id);
  const highlighted =
    active !== undefined && keys.includes(active)
      ? active
      : chosen !== undefined && keys.includes(chosen.id)
        ? chosen.id
        : keys[0];
  const optionId = (key: string) => `${id}-${key}`;

  function choose(key: string): void {
    const article = found.find(({ id: one }) => one === key);
    if (article !== undefined) {
      onChosen(article);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (isComposing.current) {
      return;
    }
    const at = highlighted === undefined ? -1 : keys.indexOf(highlighted);
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      if (keys.length > 0) {
        const step = event.key === "ArrowDown" ? 1 : -1;
        setActive(keys[(at + step + keys.length) % keys.length]);
      }
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (highlighted !== undefined) {
        choose(highlighted);
      }
    }
  }

  return (
    <div className="article-choice-search">
      <input
        ref={field}
        className="ui-input"
        type="search"
        role="combobox"
        aria-label={t("purchasing.article.choice.search")}
        aria-expanded="true"
        aria-controls={`${id}-list`}
        aria-autocomplete="list"
        aria-activedescendant={highlighted === undefined ? undefined : optionId(highlighted)}
        placeholder={t("purchasing.article.choice.search")}
        maxLength={LONGEST_NAME}
        autoComplete="off"
        value={typed}
        onChange={(event) => {
          setTyped(event.target.value);
          setActive(undefined);
        }}
        onKeyDown={onKeyDown}
        onCompositionStart={() => {
          isComposing.current = true;
        }}
        onCompositionEnd={() => {
          setTimeout(() => {
            isComposing.current = false;
          }, 0);
        }}
      />
      {/* A press in the list leaves the focus in the field, which holds the keys of the list. */}
      <div
        id={`${id}-list`}
        role="listbox"
        tabIndex={-1}
        className="ui-proposal-list"
        aria-label={t("purchasing.article.choice.articles")}
        onMouseDown={(event) => event.preventDefault()}
      >
        {found.map((article) => {
          const badge = badgeOfArticle(article);
          return (
            // The option is active by `aria-activedescendant`, never focused, and its keys are
            // those of the field, as the Authoring Practices' combobox has them.
            // biome-ignore lint/a11y/useFocusableInteractive: active, never focused.
            // biome-ignore lint/a11y/useKeyWithClickEvents: its keys are the field's.
            <div
              key={article.id}
              id={optionId(article.id)}
              role="option"
              className="ui-proposal"
              aria-selected={highlighted === article.id}
              data-highlighted={highlighted === article.id ? "" : undefined}
              {...whenPointerMoves(() => setActive(article.id))}
              onClick={() => choose(article.id)}
            >
              <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Line} />
              <span className="ui-proposal-text">
                <strong>{article.name}</strong>
                <span className="ui-proposal-detail">{kindOfArticle(t, article)}</span>
              </span>
              {article.id === chosen?.id ? (
                <span className="ui-proposal-value">{t("purchasing.article.choice.chosen")}</span>
              ) : null}
            </div>
          );
        })}
      </div>
      {/* There before the answer, so that what it then says is announced. */}
      <p
        role="status"
        aria-live="polite"
        className={asked.hasFailed ? undefined : "visually-hidden"}
      >
        {asked.hasFailed ? t("purchasing.articles.loadFailed") : asked.listed?.keptShown}
      </p>
      {asked.hasFailed ? (
        <Button size={ButtonSize.Small} onClick={asked.readAgain}>
          {t("listing.retry")}
        </Button>
      ) : null}
    </div>
  );
}

/**
 * The choice of an article in a sheet, Prune A's `PopUpButton` under its label: the article chosen
 * with its icon, or what to do while none is, which opens the popover of the articles with their
 * search, of the type given or of any, the article the choice is made for left out. A choice
 * closes the popover, the focus back on the pop-up, and is given to the owner. The note of the
 * core is said under it, or why the core refused it.
 */
export function ArticleChoice({
  label,
  chosen,
  type,
  without,
  hint,
  onChosen,
}: {
  readonly label: string;
  readonly chosen: ShownArticle | undefined;
  /** The type of the articles listed, or `null` for every type. */
  readonly type: ArticleType | null;
  /** The identifier of the article the choice is made for, which is not listed. */
  readonly without: string;
  /** What the core says under the article chosen. */
  readonly hint: string | undefined;
  readonly onChosen: (article: ShownArticle) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const search = useRef<HTMLInputElement>(null);
  const hintId = useId();
  const shown = chosen?.name ?? t("purchasing.article.choice.none");
  return (
    <div className="ui-field article-choice">
      {/* The pop-up is named by its label and the article chosen: the label is for the eye. */}
      <span className="ui-label" aria-hidden="true">
        {label}
      </span>
      <Popover
        trigger={{
          look: TriggerLook.PopUp,
          label: shown,
          name: t("purchasing.article.choice.named", { label, chosen: shown }),
          ...(chosen === undefined ? {} : { icon: badgeOfArticle(chosen).icon }),
          ...(hint === undefined ? {} : { describedBy: hintId }),
        }}
        label={t("purchasing.article.choice.popover", { label })}
        open={isOpen}
        onOpenChange={setIsOpen}
        initialFocus={search}
      >
        <ArticleSearch
          chosen={chosen}
          type={type}
          without={without}
          field={search}
          onChosen={(article) => {
            setIsOpen(false);
            onChosen(article);
          }}
        />
      </Popover>
      {hint === undefined ? null : (
        <span id={hintId} className="ui-hint">
          {hint}
        </span>
      )}
    </div>
  );
}
