import {
  BadgeColour,
  Button,
  ButtonVariant,
  ChevronRightIcon,
  EllipsisIcon,
  Line,
  Lines,
  Menu,
  Sheet,
  SheetActions,
  SheetPart,
  SheetRole,
  SheetWidth,
  TriangleAlertIcon,
} from "@comptoir/ui";
import { type ReactElement, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link, useNavigate } from "react-router";
import type { ArticleUse, ErrorDto, ShownArticle } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { Path } from "../routes/paths.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import { ArticleMergeSheet } from "./article-merge-sheet.tsx";
import type { Article } from "./article-page.ts";

/** A read or a write that did not go through: refused, or not answered. */
type Failed = { readonly failure: ErrorDto } | { readonly isUnreachable: true };

/** The entries of the menu of an article. */
const Action = { Merge: "merge", Delete: "delete" } as const;

/**
 * Why the article is kept, said in a sheet: the recipes that use it, each a link to its page, with
 * how many they are as the core writes it; or, with no recipe, that its offers use it.
 */
type Kept =
  | { readonly recipes: readonly ArticleUse[]; readonly recipesShown: string }
  | { readonly offers: true };

/**
 * The sheet that says the article cannot be deleted (Prune A, "Suppression refusée"): the signal
 * badge, the article named in its title, the recipes that use it, each a link to its page, and
 * "OK", which closes it, the focus back on the menu.
 */
function DeletionRefused({
  article,
  kept,
  onClose,
}: {
  readonly article: Article;
  readonly kept: Kept | undefined;
  readonly onClose: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const ok = useRef<HTMLButtonElement>(null);
  const text =
    kept === undefined || "offers" in kept
      ? t("purchasing.article.offersUseIt")
      : t("purchasing.article.recipesUseIt", {
          count: kept.recipes.length,
          recipes: kept.recipesShown,
        });
  return (
    <Sheet
      title={t("purchasing.article.cannotBeDeleted", { name: article.name })}
      text={text}
      badge={{ colour: BadgeColour.Signal, icon: TriangleAlertIcon }}
      role={SheetRole.AlertDialog}
      width={SheetWidth.Confirmation}
      open={kept !== undefined}
      onOpenChange={(isOpen) => {
        if (!isOpen) {
          onClose();
        }
      }}
      initialFocus={ok}
    >
      {kept === undefined || "offers" in kept ? null : (
        <SheetPart>
          <div className="article-deletion-uses">
            <Lines>
              {kept.recipes.map((recipe) => (
                <Line
                  key={recipe.id}
                  isTight
                  label={
                    <Link to={generatePath(Path.Recipe, { id: recipe.id })}>{recipe.name}</Link>
                  }
                  value={<ChevronRightIcon />}
                />
              ))}
            </Lines>
          </div>
        </SheetPart>
      )}
      <SheetActions>
        <Button ref={ok} variant={ButtonVariant.Primary} onClick={onClose}>
          {t("purchasing.article.ok")}
        </Button>
      </SheetActions>
    </Sheet>
  );
}

/**
 * The menu "…" of the inspector of an article (P-16): "Fusionner avec un autre article…" opens
 * the sheet of the merge (CPT-15.13). "Supprimer l'article" first asks the core
 * what uses the article. One that recipes or offers use is kept, and a sheet says why; any other
 * is deleted at once behind the banner of its deletion and Articles opens on its first article,
 * "Annuler" bringing it back from the change journal.
 */
export function ArticleMenu({
  article,
  onSaid,
}: {
  readonly article: Article;
  /** Says why a deletion did not go through, or nothing when one is asked again. */
  readonly onSaid: (said: string | undefined) => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { removeLater } = usePendingRemovals();
  const [kept, setKept] = useState<Kept | undefined>(undefined);
  const [isMerging, setIsMerging] = useState(false);

  const notDone = (failed: Failed) =>
    "isUnreachable" in failed
      ? t("purchasing.article.unreachable")
      : t("purchasing.article.changeFailed");

  /** Sends the deletion, and says why when it did not go through. */
  async function sendTheDeletion(): Promise<string | undefined> {
    const deleted = await sent(() => answerOrError(desktopApi.deleteArticle(article.id)));
    // An article the core no longer has is deleted all the same.
    if ("data" in deleted || ("failure" in deleted && deleted.failure.kind === "unknown_article")) {
      return undefined;
    }
    const why =
      "failure" in deleted && deleted.failure.kind === "article_in_use"
        ? t("purchasing.article.articleInUse", { uses: deleted.failure.data.usesShown })
        : notDone(deleted);
    return t("purchasing.article.notDeleted", { name: article.name, why });
  }

  async function remove(): Promise<void> {
    onSaid(undefined);
    const read = await sent(() => answerOrError(desktopApi.readArticleUses(article.id)));
    if (!("data" in read)) {
      onSaid(notDone(read));
      return;
    }
    const { uses, recipesShown } = read.data;
    const recipes = uses.filter(({ kind }) => kind === "recipe");
    if (recipes.length > 0) {
      setKept({ recipes, recipesShown });
      return;
    }
    if (uses.length > 0) {
      setKept({ offers: true });
      return;
    }
    removeLater({
      id: article.id,
      message: t("purchasing.article.deleted", { name: article.name }),
      page: Path.Purchasing,
      send: sendTheDeletion,
      undo: () => undoneOrSaid(t, { kind: "article", id: article.id }),
    });
    navigate(Path.Purchasing, { replace: true });
  }

  /**
   * The merge is written: the article merged leaves the list behind the banner of its deletion,
   * whose "Annuler" brings it back from the change journal with what the merge moved, its page
   * opened again; the article kept opens.
   */
  function merged(into: ShownArticle): void {
    onSaid(undefined);
    removeLater({
      id: article.id,
      message: t("purchasing.article.merge.merged", { name: article.name, kept: into.name }),
      page: generatePath(Path.Article, { id: into.id }),
      // The merge was written as the sheet sent it: the banner has nothing more to send.
      send: () => Promise.resolve(undefined),
      undo: async () => {
        const said = await undoneOrSaid(t, { kind: "article", id: article.id });
        if (said === undefined) {
          navigate(generatePath(Path.Article, { id: article.id }), { replace: true });
        }
        return said;
      },
    });
    navigate(generatePath(Path.Article, { id: into.id }), { replace: true });
  }

  // "Supprimer" (⌘⌫) in the menu Édition does what the item of this menu does, but while a sheet
  // is open over the article: the sheet of its merge, or the one that says why it stays.
  useMenuItem(MenuItem.Delete, isMerging || kept !== undefined ? undefined : () => void remove());

  return (
    <>
      <Menu
        trigger={{
          label: t("purchasing.article.actions"),
          icon: EllipsisIcon,
          isLabelHidden: true,
          variant: ButtonVariant.Plain,
        }}
        items={[
          { value: Action.Merge, label: t("purchasing.article.merge.open") },
          {
            value: Action.Delete,
            label: t("purchasing.article.deleteArticle"),
            shortcut: "⌘⌫",
            isSeparated: true,
          },
        ]}
        onChoose={(value) => {
          if (value === Action.Merge) {
            setIsMerging(true);
          } else {
            void remove();
          }
        }}
      />
      <DeletionRefused article={article} kept={kept} onClose={() => setKept(undefined)} />
      <ArticleMergeSheet
        article={article}
        isOpen={isMerging}
        onMerged={merged}
        onClose={() => setIsMerging(false)}
      />
    </>
  );
}
