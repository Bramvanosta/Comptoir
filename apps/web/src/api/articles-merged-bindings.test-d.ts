import { describe, expectTypeOf, it } from "vitest";
import type {
  ChannelsOfAField,
  commands,
  ErrorDto,
  Named,
  OfferMovedShown,
  OfferWithItsUnitPrice,
  PackNotConverting,
  QuantitiesNotConverting,
  RefusedField,
  ShownArticleMerge,
  ShownChange,
  ShownOfferMove,
  UsesOfAnArticle,
} from "./bindings.ts";

// CPT-15.11 AC4: the move of an offer and the merge of two articles, generated from the core. A
// screen sends the offer and the article, or the article kept, the one merged and the offer chosen,
// and shows every line the core writes; each refusal of the domain is a kind of the typed error.

/** What a command answers when it does not fail. */
type Answer<Command extends (...args: never[]) => Promise<unknown>> = Extract<
  Awaited<ReturnType<Command>>,
  { status: "ok" }
>["data"];

/** What a command answers when it fails. */
type Failure<Command extends (...args: never[]) => Promise<unknown>> = Extract<
  Awaited<ReturnType<Command>>,
  { status: "error" }
>["error"];

/** The data of a kind of the typed error. */
type DataOf<Kind extends ErrorDto["kind"]> =
  Extract<ErrorDto, { kind: Kind }> extends {
    data: infer Data;
  }
    ? Data
    : never;

describe("the commands of the move of an offer", () => {
  it("CPT-15.11 AC4: an offer is moved to an article, or a variant of it, and answers the offer", () => {
    expectTypeOf<Parameters<typeof commands.moveOffer>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Parameters<typeof commands.moveOffer>[1]>().toEqualTypeOf<string>();
    expectTypeOf<Parameters<typeof commands.moveOffer>[2]>().toEqualTypeOf<string | null>();
    expectTypeOf<Answer<typeof commands.moveOffer>>().toEqualTypeOf<OfferWithItsUnitPrice>();
    expectTypeOf<Failure<typeof commands.moveOffer>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-15.11 AC4: the preview of a move answers its lines and the recipes it completes", () => {
    expectTypeOf<Parameters<typeof commands.previewOfferMove>[2]>().toEqualTypeOf<string | null>();
    expectTypeOf<Answer<typeof commands.previewOfferMove>>().toEqualTypeOf<ShownOfferMove>();
    expectTypeOf<ShownOfferMove["changes"][number]>().toEqualTypeOf<ShownChange>();
    expectTypeOf<ShownChange["detail"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownOfferMove["becomesPreferred"]>().toEqualTypeOf<boolean>();
    expectTypeOf<ShownOfferMove["preferredKeptOfferId"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownOfferMove["recipesCompleted"][number]>().toEqualTypeOf<Named>();
    expectTypeOf<Failure<typeof commands.previewOfferMove>>().toEqualTypeOf<ErrorDto>();
  });
});

describe("the commands of the merge of two articles", () => {
  it("CPT-15.11 AC4: a merge and its preview take the articles and the offer chosen, or none", () => {
    for (const command of ["previewArticleMerge", "mergeArticles"] as const) {
      expectTypeOf<Parameters<(typeof commands)[typeof command]>[0]>().toEqualTypeOf<string>();
      expectTypeOf<Parameters<(typeof commands)[typeof command]>[1]>().toEqualTypeOf<string>();
      expectTypeOf<Parameters<(typeof commands)[typeof command]>[2]>().toEqualTypeOf<
        string | null
      >();
    }
    expectTypeOf<Answer<typeof commands.previewArticleMerge>>().toEqualTypeOf<ShownArticleMerge>();
    expectTypeOf<Answer<typeof commands.mergeArticles>>().toEqualTypeOf<ShownArticleMerge>();
    expectTypeOf<ShownArticleMerge["offersMoved"][number]>().toEqualTypeOf<OfferMovedShown>();
    expectTypeOf<ShownArticleMerge["recipesHoldingBoth"][number]>().toEqualTypeOf<Named>();
    expectTypeOf<ShownArticleMerge["holdingBothSaid"]>().toEqualTypeOf<string | null>();
    expectTypeOf<Failure<typeof commands.mergeArticles>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-15.11 AC4: each refusal of a move and of a merge is a kind of the typed error, with its data", () => {
    expectTypeOf<
      | "same_article"
      | "preferred_offer_with_others"
      | "pack_does_not_convert"
      | "offer_pinned"
      | "articles_of_different_types"
      | "article_with_variants"
      | "article_on_a_channel"
      | "quantity_does_not_convert"
      | "unknown_offer"
      | "unknown_article"
      | "unknown_variant"
      | "invalid_input"
    >().toExtend<ErrorDto["kind"]>();
    expectTypeOf<DataOf<"same_article">>().toEqualTypeOf<RefusedField>();
    expectTypeOf<DataOf<"pack_does_not_convert">>().toEqualTypeOf<PackNotConverting>();
    expectTypeOf<DataOf<"offer_pinned">>().toEqualTypeOf<UsesOfAnArticle>();
    expectTypeOf<DataOf<"article_on_a_channel">>().toEqualTypeOf<ChannelsOfAField>();
    expectTypeOf<DataOf<"quantity_does_not_convert">>().toEqualTypeOf<QuantitiesNotConverting>();
  });
});
