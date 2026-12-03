import type { NoUnitPriceKind } from "../api/bindings.ts";

/** What a line says of each kind of reason an article has no unit price, in a few words. */
export const REASONS = {
  no_offer: "purchasing.articles.noOffer",
  no_price: "purchasing.articles.noPrice",
  missing_piece_weight: "purchasing.articles.missingPieceWeight",
  missing_litre_weight: "purchasing.articles.missingLitreWeight",
  pack_does_not_convert: "purchasing.articles.packDoesNotConvert",
} as const satisfies Record<NoUnitPriceKind, string>;
