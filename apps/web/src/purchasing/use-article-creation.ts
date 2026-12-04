import type { TFunction } from "i18next";
import { useTranslation } from "react-i18next";
import { generatePath } from "react-router";
import type { ArticleCreation as ArticleCreationOfTheCore, ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type CreationRefusal, useCreation } from "../creation/use-creation.ts";
import { Path } from "../routes/paths.ts";

/** What creates an article: its name as typed, its type, its unit, and its first offer, if any. */
export type ArticleCreation = Pick<
  ArticleCreationOfTheCore,
  "name" | "type" | "unit" | "firstOffer"
>;

/** The fields of the sheet a refusal is said on, in their order. */
export const ARTICLE_FIELDS = ["name", "supplier", "size", "packName", "amount"] as const;
export type ArticleField = (typeof ARTICLE_FIELDS)[number];

// The argument a refusal names, and the field of the sheet it is: the name of the article, then
// those of its first offer, as the core names them (decisions.md, CPT-25.13).
const FIELD_OF: Readonly<Record<string, ArticleField>> = {
  name: "name",
  packSize: "size",
  packName: "packName",
  amount: "amount",
};

/** What is said on a field of the first offer the core refused, by its reason. */
function offerRefusal(
  t: TFunction,
  field: Exclude<ArticleField, "name" | "supplier">,
  reason: string | null | undefined,
): string {
  if (field === "size") {
    return reason === "empty"
      ? t("purchasing.article.sizeMissing")
      : t("purchasing.article.sizeRefused");
  }
  if (field === "packName") {
    return t("purchasing.article.packNameRefused");
  }
  if (reason === "ambiguous") {
    return t("purchasing.article.prices.amountAmbiguous");
  }
  return t("purchasing.article.prices.amountRefused");
}

/**
 * Creates an article through the core, with its first offer when one is given, both in one write
 * (P-18), and opens it, its row selected, once created; otherwise keeps why, said on the field the
 * core refused: the name (another article has it, it is empty, or it is no name), the supplier no
 * one has any more, the size, the name of the pack or the amount of the offer; for the form
 * otherwise. Nothing is created when anything is refused.
 */
export function useArticleCreation() {
  const { t } = useTranslation();

  function refusalOf(error: ErrorDto): CreationRefusal<ArticleField> {
    if (error.kind === "article_name_already_used") {
      return {
        name:
          error.data.article === undefined
            ? t("purchasing.creation.nameUsedByAnother")
            : t("purchasing.creation.nameUsed", { name: error.data.article.name }),
      };
    }
    if (error.kind === "unknown_supplier") {
      return { supplier: t("purchasing.article.supplierUnknown") };
    }
    if (error.kind === "invalid_input") {
      const field = FIELD_OF[refusedArgument(error.data)];
      if (field === "name") {
        return {
          name: t(
            error.data.reason === "empty"
              ? "purchasing.creation.nameMissing"
              : "purchasing.creation.nameRefused",
          ),
        };
      }
      if (field !== undefined && field !== "supplier") {
        return { [field]: offerRefusal(t, field, error.data.reason) };
      }
    }
    return { form: t("purchasing.creation.unexpected") };
  }

  return useCreation({
    send: (creation: ArticleCreation) => answerOrError(desktopApi.createArticle(creation)),
    refusalOf,
    pathOf: ({ id }) => generatePath(Path.Article, { id }),
    unreachable: { form: t("purchasing.creation.unreachable") },
  });
}
