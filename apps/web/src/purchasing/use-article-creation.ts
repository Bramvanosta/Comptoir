import { useTranslation } from "react-i18next";
import { generatePath } from "react-router";
import type { ArticleCreation as ArticleCreationOfTheCore, ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type CreationRefusal, useCreation } from "../creation/use-creation.ts";
import { Path } from "../routes/paths.ts";

/** What creates an article: its name as typed, its type and its unit. */
export type ArticleCreation = Pick<ArticleCreationOfTheCore, "name" | "type" | "unit">;

// The field of the arguments a refusal of the name names.
const NAME_FIELD = "name";

/**
 * Creates an article through the core and opens its page once it is created; otherwise keeps why,
 * said on the name when it is the name that is refused (another article has it, it is empty, or it
 * is no name), for the form otherwise.
 */
export function useArticleCreation() {
  const { t } = useTranslation();

  function refusalOf(error: ErrorDto): CreationRefusal<"name"> {
    if (error.kind === "article_name_already_used") {
      return {
        name:
          error.data.article === undefined
            ? t("purchasing.creation.nameUsedByAnother")
            : t("purchasing.creation.nameUsed", { name: error.data.article.name }),
      };
    }
    if (error.kind === "invalid_input" && error.data.field === NAME_FIELD) {
      return {
        name: t(
          error.data.reason === "empty"
            ? "purchasing.creation.nameMissing"
            : "purchasing.creation.nameRefused",
        ),
      };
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
