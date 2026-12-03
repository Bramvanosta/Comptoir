import type { TFunction } from "i18next";
import { useCallback, useRef } from "react";
import type { ErrorDto } from "../api/bindings.ts";
import type { Sent } from "../api/sent.ts";
import type { Category } from "./listed-recipes.ts";

/** A creation or a change of a category that did not go through: refused, or not answered. */
export type CategoryWriteFailed = Exclude<Sent<Category, ErrorDto>, { data: Category }>;

/** What is said beside the name of a category the core refused, or that did not reach it. */
export function refusalOfACategory(t: TFunction, failed: CategoryWriteFailed): string {
  if ("isUnreachable" in failed) {
    return t("recipes.page.unreachable");
  }
  const { failure } = failed;
  switch (failure.kind) {
    case "category_name_already_used":
      return failure.data.category === undefined
        ? t("recipes.category.nameUsedByAnother")
        : t("recipes.category.nameUsed", { name: failure.data.category.name });
    case "invalid_input":
      return t(
        failure.data.reason === "empty"
          ? "recipes.category.nameMissing"
          : "recipes.category.nameRefused",
      );
    case "unknown_category":
      return t("recipes.category.unknown");
    default:
      return t("recipes.page.changeFailed");
  }
}

/**
 * Runs the writes given to it one after the other, each once the one before has ended, whatever
 * became of it: the categories are one order, and a move judged on an order that another write is
 * about to change would be sent on what is no longer true.
 */
export function useInTurn(): <Result>(work: () => Promise<Result>) => Promise<Result> {
  const last = useRef<Promise<unknown>>(Promise.resolve());
  return useCallback(<Result>(work: () => Promise<Result>): Promise<Result> => {
    const next = last.current.then(work);
    last.current = next.catch(() => undefined);
    return next;
  }, []);
}
