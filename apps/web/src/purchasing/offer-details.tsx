import type { TFunction } from "i18next";
import type { ReactElement } from "react";
import type { OfferDetails } from "../api/bindings.ts";
import "./offer-details.css";

/** The brand, the range and the label of an offer, in this order, those it has. */
export function tagsOf(details: OfferDetails): readonly string[] {
  return [details.brand, details.range, details.label].filter((tag): tag is string => tag !== null);
}

/**
 * The details of an offer on one line, as a menu says them under it, `Marque exemple, bio.
 * « Épuisé en décembre »`, or nothing when it has none. Its link is not said: it is opened from
 * the page of the article.
 */
export function detailLineOf(t: TFunction, details: OfferDetails): string | undefined {
  const tags = tagsOf(details).join(", ");
  const { note } = details;
  if (note === null) {
    return tags === "" ? undefined : tags;
  }
  return tags === ""
    ? t("purchasing.offerDetails.note", { note })
    : t("purchasing.offerDetails.tagsAndNote", { tags, note });
}

/** The brand, the range and the label of an offer as tags, or nothing when it has none. */
export function OfferTags({ tags }: { readonly tags: readonly string[] }): ReactElement | null {
  return tags.length === 0 ? null : (
    <span className="offer-tags">
      {tags.map((tag) => (
        <span key={tag} className="offer-tag">
          {tag}
        </span>
      ))}
    </span>
  );
}
