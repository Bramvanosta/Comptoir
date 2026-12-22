import {
  BadgeColour,
  Button,
  ButtonType,
  ButtonVariant,
  CalendarIcon,
  ChannelCard,
  ChannelGrid,
  type ChannelSold,
  ChannelTone,
  CoffeeIcon,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  type Icon,
  iconOfKey,
  Line,
  Lines,
  PackageIcon,
  Pager,
  PagerKind,
  RowTone,
  Select,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  ShoppingBagIcon,
  StoreIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type ReactElement,
  type RefObject,
  type SubmitEvent,
  useEffect,
  useEffectEvent,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type {
  ErrorDto,
  CountedParts,
  MarginStateShown,
  PackagingChoice,
  SaleCreation,
  ShownChannelOfARecipe,
  ShownMargin,
  ShownSale,
  SoldProduct,
  VatRateChoice,
} from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { failureOf, priceRefusalOf } from "../profitability/channel-product-cells.tsx";
import { keyOfCountedParts } from "../profitability/station-preferences.tsx";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { SHOWN_AT_ONCE, UnsoldChannels, useChannelCarousel } from "./channel-carousel.tsx";
import type { RecipeChannelsRead } from "./recipe-channels.ts";

/**
 * The badges of the channels, in the order they were created: a channel has no icon of its own in
 * this version, and none is ever deleted (Q-1105), so that each keeps its badge (G-14.7-1).
 */
const CHANNEL_BADGES: readonly { readonly colour: BadgeColour; readonly icon: Icon }[] = [
  { colour: BadgeColour.Copper, icon: CoffeeIcon },
  { colour: BadgeColour.Blue, icon: ShoppingBagIcon },
  { colour: BadgeColour.Green, icon: StoreIcon },
  { colour: BadgeColour.Lavender, icon: CalendarIcon },
];

function badgeOfChannel(index: number): { readonly colour: BadgeColour; readonly icon: Icon } {
  return (
    CHANNEL_BADGES[index % CHANNEL_BADGES.length] ?? {
      colour: BadgeColour.Copper,
      icon: CoffeeIcon,
    }
  );
}

/** The tone of a margin, as its state against the target of the channel says it (Q-1009). */
const TONE_OF: Readonly<Record<MarginStateShown, ChannelTone>> = {
  reached: ChannelTone.Good,
  under: ChannelTone.Bad,
  incomplete: ChannelTone.Warn,
  no_target: ChannelTone.Plain,
  no_vat_rate: ChannelTone.Plain,
};

const ROW_TONE_OF: Readonly<Record<MarginStateShown, RowTone>> = {
  reached: RowTone.Good,
  under: RowTone.Bad,
  incomplete: RowTone.Warn,
  no_target: RowTone.Plain,
  no_vat_rate: RowTone.Plain,
};

/** What the packaging chosen is sent as when it is none. */
const NO_PACKAGING = "";

/** The quantity per piece a packaging is given at first. */
const ONE_PER_PIECE = "1";

/** The VAT and the price excluding tax, at a venue subject to VAT only (Q-1103). */
function taxLines(t: TFunction, margin: ShownMargin, subjectToVat: boolean) {
  if (!subjectToVat) {
    return [];
  }
  const vat = {
    label: t("recipes.page.channels.vat"),
    value: margin.vatRateShown ?? t("recipes.page.channels.vatMissing"),
  };
  return margin.priceExcludingTaxShown === null
    ? [vat]
    : [
        vat,
        {
          label: t("recipes.page.channels.priceExcludingTax"),
          value: margin.priceExcludingTaxShown,
        },
      ];
}

/** The card of a channel the recipe is sold on, every figure and sentence as the core wrote it. */
function soldOf(
  t: TFunction,
  channel: ShownChannelOfARecipe,
  margin: ShownMargin,
  subjectToVat: boolean,
): ChannelSold {
  const rate = margin.rateShown ?? "";
  return {
    priceLabel: t(
      subjectToVat
        ? "recipes.page.channels.sellingPrice"
        : "recipes.page.channels.sellingPriceWithoutVat",
    ),
    price: margin.priceShown,
    lines: [
      ...taxLines(t, margin, subjectToVat),
      { label: t("recipes.page.channels.recipeCost"), value: margin.costBeforeTheChannelShown },
      { label: t("recipes.page.channels.packaging"), value: margin.packagingShown },
      { label: t("recipes.page.channels.flatAmount"), value: margin.flatAmountShown },
    ],
    total: { label: t("recipes.page.channels.fullCost"), value: margin.fullCostShown },
    margin: { label: t("recipes.page.channels.margin"), value: margin.marginShown ?? "" },
    rate: { label: t("recipes.page.channels.rate"), value: rate },
    barLabel:
      channel.targetSaid === null
        ? t("recipes.page.channels.bar", { rate })
        : t("recipes.page.channels.barWithTarget", { rate, target: channel.targetSaid }),
    tone: TONE_OF[margin.state],
    ...(margin.rateDrawn === null ? {} : { rateDrawn: margin.rateDrawn }),
    ...(margin.targetDrawn === null ? {} : { targetDrawn: margin.targetDrawn }),
    ...(margin.noteShown === null ? {} : { note: margin.noteShown }),
  };
}

/** What the sheet of a sale holds, as typed or chosen. */
type Typed = {
  readonly price: string;
  /** The index of the VAT chosen among the choices the core answered. */
  readonly vat: string | undefined;
  readonly articleId: string;
  readonly quantity: string;
};

type Refused = {
  readonly price?: string;
  readonly vat?: string;
  readonly quantity?: string;
  readonly form?: string;
};

type NotDone<Data> = Exclude<Sent<Data, ErrorDto>, { data: Data }>;

/** The sale as the core reads it from what the sheet holds. */
function saleOf(
  product: SoldProduct,
  typed: Typed,
  vatChoices: readonly VatRateChoice[],
): SaleCreation {
  const vatRate = typed.vat === undefined ? "" : (vatChoices[Number(typed.vat)]?.vatRate ?? "");
  return {
    product,
    price: typed.price,
    vatRate,
    packaging:
      typed.articleId === NO_PACKAGING
        ? []
        : [{ articleId: typed.articleId, quantityPerPiece: typed.quantity }],
  };
}

/** Where a refusal of the core is said: on the field it names, or under the form. */
function refusalOf(t: TFunction, failed: NotDone<unknown>): Refused {
  if ("failure" in failed && failed.failure.kind === "invalid_input") {
    const field = refusedArgument(failed.failure.data);
    if (field === "price") {
      return { price: priceRefusalOf(t, failed) };
    }
    if (field === "vatRate") {
      return { vat: failureOf(t, failed) };
    }
    if (field?.endsWith("quantityPerPiece") === true) {
      return { quantity: t("recipes.page.channels.quantityRefused") };
    }
  }
  return { form: failureOf(t, failed) };
}

/**
 * The choices of VAT and of packaging of the recipe on the channel, as the core answers them, and
 * what the sheet holds at first: the price of the sale, its VAT, its packaging and its quantity.
 */
function useChoicesOfTheSale(
  channelId: string,
  product: SoldProduct,
  subjectToVat: boolean,
  onRead: (typed: Pick<Typed, "vat" | "articleId">) => void,
) {
  const [vatChoices, setVatChoices] = useState<readonly VatRateChoice[]>([]);
  const [packagingChoices, setPackagingChoices] = useState<readonly PackagingChoice[]>([]);
  // biome-ignore lint/correctness/useExhaustiveDependencies: read once, as the sheet opens.
  useEffect(() => {
    let isCurrent = true;
    const vat = subjectToVat
      ? sent(() => answerOrError(desktopApi.listVatRateChoices(channelId, product)))
      : Promise.resolve(undefined);
    const packaging = sent(() =>
      answerOrError(desktopApi.listPackagingChoices(channelId, product)),
    );
    void Promise.all([vat, packaging]).then(([vatRead, packagingRead]) => {
      if (!isCurrent) {
        return;
      }
      const vats = vatRead !== undefined && "data" in vatRead ? vatRead.data : [];
      const packs = "data" in packagingRead ? packagingRead.data : [];
      setVatChoices(vats);
      setPackagingChoices(packs);
      const chosenVat = vats.findIndex((choice) => choice.isChosen);
      onRead({
        vat: chosenVat === -1 ? undefined : String(chosenVat),
        articleId: packs.find((choice) => choice.isChosen)?.articleId ?? NO_PACKAGING,
      });
    });
    return () => {
      isCurrent = false;
    };
  }, [channelId, product.id, subjectToVat]);
  return { vatChoices, packagingChoices };
}

/**
 * The margin the core reads from what the sheet holds, each time it changes, once a price is
 * typed; the last kept while what is typed is refused.
 */
function useMarginPreview(
  channelId: string,
  sale: SaleCreation,
  countedParts: CountedParts,
  isReady: boolean,
): ShownMargin | undefined {
  const [preview, setPreview] = useState<ShownMargin | undefined>(undefined);
  const reads = useRef(0);
  const asked = JSON.stringify(sale);
  const countedKey = keyOfCountedParts(countedParts);
  // biome-ignore lint/correctness/useExhaustiveDependencies: the sale as typed and the parts counted by their key are what asks again.
  useEffect(() => {
    if (!isReady || sale.price.trim() === "") {
      return;
    }
    reads.current += 1;
    const read = reads.current;
    void sent(() =>
      answerOrError(desktopApi.readMarginOfASale(channelId, sale, countedParts)),
    ).then((answered) => {
      if (read === reads.current && "data" in answered) {
        setPreview(answered.data);
      }
    });
  }, [channelId, asked, countedKey, isReady]);
  return preview;
}

/**
 * The form of the sheet "Vendre sur …" (`Recette-edition-prix`): the price including tax, the VAT
 * the core proposes, the channel's first, the packaging and how many each piece takes; under them
 * the margin the core reads from what is typed, line by line down to the rate. Sold, the changes
 * are sent one by one once the core has read the whole sale without refusing it; not sold, the
 * sale is sent at once. A price emptied takes the recipe off the channel, behind the banner.
 */
function SaleForm({
  channel,
  product,
  subjectToVat,
  countedParts,
  priceInput,
  onDone,
  onTakenOff,
  onCancel,
}: {
  readonly channel: ShownChannelOfARecipe;
  readonly product: SoldProduct;
  readonly subjectToVat: boolean;
  readonly countedParts: CountedParts;
  readonly priceInput: RefObject<HTMLElement | null>;
  readonly onDone: () => void;
  readonly onTakenOff: (sale: ShownSale) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { sale } = channel;
  const quantity = sale?.packaging[0]?.quantityPerPiece ?? ONE_PER_PIECE;
  const [typed, setTyped] = useState<Typed>({
    price: sale?.price ?? "",
    vat: undefined,
    articleId: NO_PACKAGING,
    quantity,
  });
  const [first, setFirst] = useState<Typed | undefined>(undefined);
  const [refused, setRefused] = useState<Refused>({});
  const [isSending, setIsSending] = useState(false);
  // "Vendre" pressed before the choices of the sale are read: sent once they are.
  const [isPressedEarly, setIsPressedEarly] = useState(false);
  const { vatChoices, packagingChoices } = useChoicesOfTheSale(
    channel.channelId,
    product,
    subjectToVat,
    (read) => {
      setTyped((before) => ({ ...before, ...read }));
      setFirst({ price: sale?.price ?? "", quantity, ...read });
    },
  );
  const creation = saleOf(product, typed, vatChoices);
  const preview = useMarginPreview(channel.channelId, creation, countedParts, first !== undefined);
  const change = (changed: Partial<Typed>): void => {
    setTyped((before) => ({ ...before, ...changed }));
    setRefused({});
  };
  const packaging = packagingChoices.find(
    (choice) => (choice.articleId ?? NO_PACKAGING) === typed.articleId,
  );

  /** The changes of a sale, one command each, in the order the row of Canaux sends them. */
  async function sendTheChanges(): Promise<NotDone<ShownSale> | undefined> {
    const on = (write: () => Promise<ShownSale>) => sent(() => answerOrError(write()));
    const writes: (() => Promise<ShownSale>)[] = [];
    const { channelId } = channel;
    if (typed.price.trim() !== first?.price.trim()) {
      writes.push(() => desktopApi.changeSellingPrice(channelId, product, { price: typed.price }));
    }
    if (typed.vat !== first?.vat) {
      writes.push(() =>
        desktopApi.changeProductVatRate(channelId, product, { vatRate: creation.vatRate }),
      );
    }
    const isAnotherPackaging = typed.articleId !== first?.articleId;
    if (isAnotherPackaging) {
      const articleId = typed.articleId === NO_PACKAGING ? null : typed.articleId;
      writes.push(() => desktopApi.choosePackaging(channelId, product, { articleId }));
    }
    const quantityBefore = isAnotherPackaging ? ONE_PER_PIECE : first?.quantity;
    if (typed.articleId !== NO_PACKAGING && typed.quantity.trim() !== quantityBefore) {
      const { articleId, quantity } = typed;
      writes.push(() =>
        desktopApi.changePackagingQuantity(channelId, product, articleId, {
          quantityPerPiece: quantity,
        }),
      );
    }
    for (const write of writes) {
      const done = await on(write);
      if (!("data" in done)) {
        return done;
      }
    }
    return undefined;
  }

  /** Sends what the sheet holds, once its choices are read. */
  async function send(): Promise<void> {
    if (sale !== null && typed.price.trim() === "") {
      onTakenOff(sale);
      return;
    }
    setIsSending(true);
    const read = await sent(() =>
      answerOrError(desktopApi.readMarginOfASale(channel.channelId, creation, countedParts)),
    );
    if (!("data" in read)) {
      setIsSending(false);
      say(refusalOf(t, read));
      return;
    }
    const failed =
      sale === null
        ? await sent(() => answerOrError(desktopApi.sellProduct(channel.channelId, creation))).then(
            (done) => ("data" in done ? undefined : done),
          )
        : await sendTheChanges();
    setIsSending(false);
    if (failed === undefined) {
      onDone();
      return;
    }
    say(refusalOf(t, failed));
  }

  // A press before the choices are read is kept and sent once they are, never dropped.
  const sendOnceRead = useEffectEvent(() => {
    setIsPressedEarly(false);
    void send();
  });
  useEffect(() => {
    if (isPressedEarly && first !== undefined) {
      sendOnceRead();
    }
  }, [isPressedEarly, first]);

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    if (isSending || isPressedEarly) {
      return;
    }
    if (first === undefined) {
      setIsPressedEarly(true);
      return;
    }
    void send();
  }

  function say(refusal: Refused): void {
    setRefused(refusal);
    if (refusal.price !== undefined) {
      priceInput.current?.focus();
    }
  }

  const PackagingIcon =
    packaging?.icon == null ? undefined : iconOfKey(packaging.icon, PackageIcon);
  return (
    <form className="recipe-channels-sale" noValidate onSubmit={submit}>
      <SheetPart>
        <FieldGrid columns={FieldGridColumns.Two}>
          <Field
            label={t(
              subjectToVat
                ? "recipes.page.channels.sellingPrice"
                : "recipes.page.channels.sellingPriceWithoutVat",
            )}
            type={FieldType.Decimal}
            isFigure
            value={typed.price}
            onValueChange={(price) => change({ price })}
            ref={(input) => {
              priceInput.current = input;
            }}
            {...(refused.price === undefined ? {} : { error: refused.price })}
          />
          {subjectToVat ? (
            <Select
              label={t("recipes.page.channels.vat")}
              options={vatChoices.map((choice, index) => ({
                value: String(index),
                label: choice.labelShown,
              }))}
              {...(typed.vat === undefined ? {} : { value: typed.vat })}
              onValueChange={(vat) => change({ vat })}
              {...(refused.vat === undefined ? {} : { error: refused.vat })}
            />
          ) : (
            <span />
          )}
          <Select
            label={t("recipes.page.channels.packaging")}
            options={packagingChoices.map((choice) => ({
              value: choice.articleId ?? NO_PACKAGING,
              label: choice.name,
            }))}
            value={typed.articleId}
            {...(PackagingIcon === undefined ? {} : { icon: PackagingIcon })}
            onValueChange={(articleId) => change({ articleId })}
          />
          <Field
            label={t("recipes.page.channels.perPiece")}
            type={FieldType.Decimal}
            isFigure
            value={typed.quantity}
            disabled={typed.articleId === NO_PACKAGING}
            onValueChange={(quantity) => change({ quantity })}
            {...(refused.quantity === undefined ? {} : { error: refused.quantity })}
          />
        </FieldGrid>
      </SheetPart>
      {preview === undefined ? null : (
        <SheetPart isDivided>
          <Lines>
            {subjectToVat && preview.priceExcludingTaxShown !== null ? (
              <Line
                label={t("recipes.page.channels.priceExcludingTax")}
                value={preview.priceExcludingTaxShown}
                isTight
              />
            ) : null}
            <Line
              label={t("recipes.page.channels.recipeCost")}
              value={preview.costBeforeTheChannelShown}
              isTight
            />
            <Line
              label={t("recipes.page.channels.packaging")}
              value={preview.packagingShown}
              {...(packaging?.unitPriceShown == null ? {} : { detail: packaging.unitPriceShown })}
              isTight
            />
            <Line
              label={t("recipes.page.channels.flatAmount")}
              value={preview.flatAmountShown}
              isTight
            />
            <Line
              label={t("recipes.page.channels.fullCost")}
              value={preview.fullCostShown}
              isTotal
              isTight
            />
            <Line label={t("recipes.page.channels.margin")} value={preview.marginShown ?? ""} />
            <Line
              label={t("recipes.page.channels.rate")}
              value={preview.rateShown ?? ""}
              valueTone={ROW_TONE_OF[preview.state]}
              {...(channel.targetSaid === null ? {} : { detail: channel.targetSaid })}
            />
          </Lines>
        </SheetPart>
      )}
      {refused.form === undefined ? null : (
        <SheetPart>
          <p className="recipe-channels-refusal" role="alert">
            {refused.form}
          </p>
        </SheetPart>
      )}
      <SheetActions>
        <Button onClick={onCancel}>{t("recipes.page.channels.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending || isPressedEarly ? t("recipes.page.channels.sending") : undefined}
        >
          {sale === null
            ? t("recipes.page.channels.sell", { name: channel.name })
            : t("recipes.page.channels.save")}
        </Button>
      </SheetActions>
    </form>
  );
}

/**
 * "Par canal" (`Recette-edition`, CPT-14.7, CPT-43 of the acceptance of 0.3.0-rc.3): the channels
 * the recipe is sold on, in the order they were created, two cards at once in a carousel its
 * arrows move a card at a time. A card holds its price including tax, the lines down to its full
 * cost there and its margin in the tone of its state, as the core writes them, and opens the sheet
 * that changes the sale. The channels it is not sold on are named on one line under the cards,
 * "Lui donner un prix" opening the sheet that sells it there. A price emptied takes the recipe off
 * the channel behind the banner, the channel unsold while the banner shows. Nothing while the
 * channels are read, nor without a channel.
 */
export function RecipeChannels({
  recipeId,
  recipeName,
  channels,
}: {
  readonly recipeId: string;
  readonly recipeName: string;
  readonly channels: RecipeChannelsRead;
}): ReactElement | null {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater } = usePendingRemovals();
  const [opened, setOpened] = useState<string | undefined>(undefined);
  const openers = useRef(new Map<string, RefObject<HTMLElement | null>>());
  const priceInput = useRef<HTMLElement | null>(null);
  const { shown, countedParts } = channels;
  const openerOf = (channelId: string): RefObject<HTMLElement | null> => {
    const kept = openers.current.get(channelId);
    if (kept !== undefined) {
      return kept;
    }
    const made: RefObject<HTMLElement | null> = { current: null };
    openers.current.set(channelId, made);
    return made;
  };
  const sold = shown?.channels.filter((each) => each.margin !== null) ?? [];
  const carousel = useChannelCarousel(
    sold.map(({ channelId }) => channelId),
    (channelId) => openerOf(channelId).current?.focus(),
  );
  if (shown === undefined || countedParts === undefined || shown.channels.length === 0) {
    return null;
  }
  const product: SoldProduct = { kind: "recipe", id: recipeId };
  const channel = shown.channels.find(({ channelId }) => channelId === opened);
  const unsold = shown.channels.filter((each) => each.margin === null);

  function takeOff(on: ShownChannelOfARecipe, sale: ShownSale): void {
    setOpened(undefined);
    channels.stop({ saleId: sale.id, channelId: on.channelId });
    removeLater({
      id: sale.id,
      message: t("profitability.channels.removed", { channel: on.name, name: recipeName }),
      page: pathname,
      send: async () => {
        const stopped = await sent(() =>
          answerOrError(desktopApi.stopSelling(on.channelId, product)),
        );
        if ("data" in stopped) {
          return undefined;
        }
        if ("failure" in stopped && stopped.failure.kind === "product_not_sold") {
          return undefined;
        }
        return t("profitability.channels.notRemoved", {
          name: recipeName,
          channel: on.name,
          why: t(
            "isUnreachable" in stopped
              ? "profitability.channels.unreachable"
              : "profitability.channels.changeFailed",
          ),
        });
      },
      undo: () => undoneOrSaid(t, { kind: "sale", id: sale.id }),
      focusWhenBack: () => carousel.reveal(on.channelId),
    });
  }

  return (
    <section className="recipe-channels" aria-labelledby="channels-heading">
      <div className="recipe-channels-head">
        <h2 id="channels-heading" className="recipe-page-heading">
          <span className="recipe-page-heading-line">
            <span>{t("recipes.page.channels.title")} </span>
            <small>{shown.metaShown}</small>
          </span>
        </h2>
        {sold.length > SHOWN_AT_ONCE ? (
          <div className="recipe-channels-pager">
            <Pager
              kind={PagerKind.Carousel}
              at={t("recipes.page.channels.shownAt", {
                first: carousel.at + 1,
                second: carousel.at + 2,
                count: sold.length,
              })}
              previousLabel={t("recipes.page.channels.previous")}
              nextLabel={t("recipes.page.channels.next")}
              hasPrevious={carousel.hasPrevious}
              hasNext={carousel.hasNext}
              onPrevious={carousel.previous}
              onNext={carousel.next}
            />
          </div>
        ) : null}
      </div>
      {sold.length === 0 ? null : (
        <ChannelGrid label={t("recipes.page.channels.grid")}>
          {sold.slice(carousel.at, carousel.at + SHOWN_AT_ONCE).map((each) => {
            const badge = badgeOfChannel(shown.channels.indexOf(each));
            return each.margin === null ? null : (
              <ChannelCard
                key={each.channelId}
                colour={badge.colour}
                icon={badge.icon}
                name={each.name}
                {...(each.targetShown === null ? {} : { target: each.targetShown })}
                sold={soldOf(t, each, each.margin, shown.subjectToVat)}
                onOpen={() => setOpened(each.channelId)}
                label={t("recipes.page.channels.change", { name: each.name })}
                opener={openerOf(each.channelId)}
              />
            );
          })}
        </ChannelGrid>
      )}
      {unsold.length === 0 ? null : (
        <UnsoldChannels channels={unsold} onGivePrice={setOpened} openerOf={openerOf} />
      )}
      {channel === undefined ? null : (
        <Sheet
          title={t("recipes.page.channels.sheetTitle", { name: channel.name })}
          text={
            channel.targetSaid === null
              ? recipeName
              : t("recipes.page.channels.sheetText", {
                  name: recipeName,
                  target: channel.targetSaid,
                })
          }
          badge={badgeOfChannel(shown.channels.indexOf(channel))}
          width={SheetWidth.Sale}
          opener={openerOf(channel.channelId)}
          initialFocus={priceInput}
          open
          onOpenChange={(isOpen) => {
            if (!isOpen) {
              setOpened(undefined);
            }
          }}
        >
          <SaleForm
            channel={channel}
            product={product}
            subjectToVat={shown.subjectToVat}
            countedParts={countedParts}
            priceInput={priceInput}
            onDone={() => {
              setOpened(undefined);
              if (channel.sale === null) {
                carousel.reveal(channel.channelId);
              }
              channels.readAgain();
            }}
            onTakenOff={(sale) => takeOff(channel, sale)}
            onCancel={() => setOpened(undefined)}
          />
        </Sheet>
      )}
    </section>
  );
}
