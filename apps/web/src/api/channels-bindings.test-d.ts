import { describe, expectTypeOf, it } from "vitest";
import type {
  ChannelChange,
  ChannelsNamed,
  commands,
  ErrorDto,
  PackagingChoice,
  ProductProposals,
  ProductsSoldOnChannel,
  SaleCreation,
  ShownChannel,
  ShownChannels,
  ShownMargin,
  ShownSale,
  Sidebar,
  VatRateChoice,
} from "./bindings.ts";

// CPT-13.8 AC4: the commands of the channels and of the sales, generated from the core. A screen
// reads each setting written by the core and as its field holds it, sends what a person typed as
// typed, and tells a refusal apart by its kind.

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

describe("the commands of the channels and of the sales", () => {
  it("CPT-13.8 AC4: a channel answers its settings written and as typed, null until typed", () => {
    expectTypeOf<Answer<typeof commands.listChannels>>().toEqualTypeOf<ShownChannels>();
    expectTypeOf<Answer<typeof commands.readChannel>>().toEqualTypeOf<ShownChannel>();
    expectTypeOf<Answer<typeof commands.createChannel>>().toEqualTypeOf<ShownChannel>();
    expectTypeOf<Answer<typeof commands.changeChannel>>().toEqualTypeOf<ShownChannel>();
    expectTypeOf<ShownChannel["defaultVatRate"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownChannel["flatAmountPerPieceValue"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownChannel["targetMarginRate"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ChannelChange["targetMarginRate"]>().toEqualTypeOf<string | undefined>();
  });

  it("CPT-13.8 AC4: a sale is sent as typed, with its product and its packaging", () => {
    expectTypeOf<Parameters<typeof commands.sellProduct>[1]>().toEqualTypeOf<SaleCreation>();
    expectTypeOf<SaleCreation["price"]>().toEqualTypeOf<string>();
    expectTypeOf<SaleCreation["product"]["kind"]>().toEqualTypeOf<"recipe" | "article">();
    expectTypeOf<SaleCreation["packaging"][number]["quantityPerPiece"]>().toEqualTypeOf<string>();
    for (const command of [
      "sellProduct",
      "changeSellingPrice",
      "changeProductVatRate",
      "addPackaging",
      "changePackagingQuantity",
      "removePackaging",
    ] as const) {
      expectTypeOf<Answer<(typeof commands)[typeof command]>>().toEqualTypeOf<ShownSale>();
    }
    expectTypeOf<ShownSale["vatRate"]>().toEqualTypeOf<string | null>();
    expectTypeOf<Failure<typeof commands.sellProduct>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-13.8 AC4: the refusals of a channel and of a sale are kinds of the typed error", () => {
    expectTypeOf<
      | "channel_name_already_used"
      | "unknown_channel"
      | "product_not_counted_in_pieces"
      | "product_already_sold"
      | "product_not_sold"
      | "article_not_packaging"
      | "article_already_packing"
      | "article_not_packing"
    >().toExtend<ErrorDto["kind"]>();
    expectTypeOf<
      Extract<ErrorDto, { kind: "unknown_channel" }>["data"]["field"]
    >().toEqualTypeOf<string>();
  });

  it("CPT-13.9: a recipe or an article sold or used as packaging is refused naming the channels", () => {
    for (const command of ["deleteRecipe", "changeRecipe"] as const) {
      expectTypeOf<"recipe_sold">().toExtend<Failure<(typeof commands)[typeof command]>["kind"]>();
    }
    for (const command of ["deleteArticle", "changeArticle"] as const) {
      expectTypeOf<"article_sold" | "article_used_as_packaging">().toExtend<
        Failure<(typeof commands)[typeof command]>["kind"]
      >();
    }
    for (const kind of ["recipe_sold", "article_sold", "article_used_as_packaging"] as const) {
      expectTypeOf<
        Extract<ErrorDto, { kind: typeof kind }>["data"]
      >().toEqualTypeOf<ChannelsNamed>();
    }
    expectTypeOf<ChannelsNamed["channels"][number]>().toEqualTypeOf<{ id: string; name: string }>();
    expectTypeOf<ChannelsNamed["channelsShown"]>().toEqualTypeOf<string>();
  });

  it("CPT-13.11 AC1: the channels come with their count written, and the sidebar counts them", () => {
    expectTypeOf<ShownChannels["channels"]>().toEqualTypeOf<ShownChannel[]>();
    expectTypeOf<ShownChannels["countShown"]>().toEqualTypeOf<string>();
    expectTypeOf<Sidebar["profitability"]["channelsShown"]>().toEqualTypeOf<string>();
  });

  it("CPT-13.11 AC2: the products to sell are searched on a channel with the labour switch", () => {
    type Sent = Parameters<typeof commands.listProductsToSell>;
    expectTypeOf<Sent[0]>().toEqualTypeOf<string>();
    expectTypeOf<Sent[1]>().toEqualTypeOf<string>();
    expectTypeOf<Sent[2]>().toEqualTypeOf<"included" | "left_out">();
    expectTypeOf<Answer<typeof commands.listProductsToSell>>().toEqualTypeOf<ProductProposals>();
    type Proposal = ProductProposals["proposals"][number];
    expectTypeOf<Proposal["product"]["kind"]>().toEqualTypeOf<"recipe" | "article">();
    expectTypeOf<Proposal["subtitleShown"]>().toEqualTypeOf<string>();
    expectTypeOf<Proposal["fullCostShown"]>().toEqualTypeOf<string>();
    expectTypeOf<Proposal["fullCostDetailShown"]>().toEqualTypeOf<string>();
    expectTypeOf<Proposal["categoryId"]>().toEqualTypeOf<string | null>();
    expectTypeOf<Failure<typeof commands.listProductsToSell>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-13.11 AC3 and AC4: the choices of VAT and of packaging of a product on a channel", () => {
    expectTypeOf<Answer<typeof commands.listVatRateChoices>>().toEqualTypeOf<VatRateChoice[]>();
    expectTypeOf<VatRateChoice["vatRate"]>().toEqualTypeOf<string>();
    expectTypeOf<VatRateChoice["isTheChannels"]>().toEqualTypeOf<boolean>();
    expectTypeOf<Answer<typeof commands.listPackagingChoices>>().toEqualTypeOf<PackagingChoice[]>();
    expectTypeOf<PackagingChoice["articleId"]>().toEqualTypeOf<string | null>();
    expectTypeOf<PackagingChoice["unitPriceShown"]>().toEqualTypeOf<string | null>();
  });

  it("CPT-13.5: the products sold on a channel come as its table shows them, with the labour switch", () => {
    type Sent = Parameters<typeof commands.readProductsSoldOnChannel>;
    expectTypeOf<Sent[0]>().toEqualTypeOf<string>();
    expectTypeOf<Sent[1]>().toEqualTypeOf<"included" | "left_out">();
    expectTypeOf<
      Answer<typeof commands.readProductsSoldOnChannel>
    >().toEqualTypeOf<ProductsSoldOnChannel>();
    type Sold = ProductsSoldOnChannel["products"][number];
    expectTypeOf<ProductsSoldOnChannel["subjectToVat"]>().toEqualTypeOf<boolean>();
    expectTypeOf<ProductsSoldOnChannel["productsShown"]>().toEqualTypeOf<string>();
    expectTypeOf<Sold["packagingNamed"]>().toEqualTypeOf<string | null>();
    expectTypeOf<Sold["marginCellShown"]>().toEqualTypeOf<string | null>();
    expectTypeOf<Sold["rateCellShown"]>().toEqualTypeOf<string>();
    expectTypeOf<Sold["isToLookAt"]>().toEqualTypeOf<boolean>();
    expectTypeOf<Sold["margin"]>().toEqualTypeOf<ShownMargin>();
  });
});
