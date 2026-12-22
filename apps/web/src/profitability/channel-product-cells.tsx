import {
  FieldType,
  InlineField,
  Menu,
  type MenuItem,
  TriggerLook,
  whenPointerEnters,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ErrorDto,
  PackagingChoice,
  ShownSale,
  SoldProduct,
  VatRateChoice,
} from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";

/** A product on a channel, as its row names it to the core and to the person. */
export type ProductOnChannel = {
  readonly channelId: string;
  readonly product: SoldProduct;
  readonly name: string;
};

type NotDone = Exclude<Sent<ShownSale, ErrorDto>, { data: ShownSale }>;

/** What is said of a change of a product the core refused or did not answer: why, in its words. */
export function failureOf(t: TFunction, failed: NotDone): string {
  return t(
    "isUnreachable" in failed
      ? "profitability.channels.unreachable"
      : "profitability.channels.changeFailed",
  );
}

/** What is said on the field of a price the core refused or did not answer. */
export function priceRefusalOf(t: TFunction, failed: NotDone): string {
  if ("failure" in failed) {
    const { failure } = failed;
    if (failure.kind === "invalid_input" && refusedArgument(failure.data) === "price") {
      return t(
        failure.data.reason === "not_above_zero"
          ? "profitability.channels.priceNotAboveZero"
          : "profitability.channels.priceNotANumber",
      );
    }
  }
  return failureOf(t, failed);
}

/**
 * The price of a product in its row, changed in place (`Rentabilite-canal-article`): sent as typed
 * once Return is pressed or the field is left, a refusal said beside it, which keeps what was
 * typed; emptied, it takes the product off the channel, as its banner says (Q-1105).
 */
export function PriceInPlace({
  on,
  priceShown,
  onChanged,
  onEmptied,
}: {
  readonly on: ProductOnChannel;
  readonly priceShown: string;
  readonly onChanged: () => void;
  readonly onEmptied: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [error, setError] = useState<string | undefined>(undefined);

  async function commit(typed: string): Promise<boolean> {
    if (typed.trim() === "") {
      setError(undefined);
      onEmptied();
      return true;
    }
    const changed = await sent(() =>
      answerOrError(desktopApi.changeSellingPrice(on.channelId, on.product, { price: typed })),
    );
    if ("data" in changed) {
      setError(undefined);
      onChanged();
      return true;
    }
    setError(priceRefusalOf(t, changed));
    return false;
  }

  return (
    <InlineField
      label={t("profitability.channels.priceOf", { name: on.name })}
      type={FieldType.Decimal}
      value={priceShown}
      onCommit={commit}
      onRevert={() => setError(undefined)}
      {...(error === undefined ? {} : { error })}
    />
  );
}

/**
 * The choices of a pop-up of a row, read from the core when the pointer or the focus reaches it
 * and again when it opens, so that it opens on them.
 */
function useChoices<Choice>(read: () => Promise<readonly Choice[]>) {
  const [choices, setChoices] = useState<readonly Choice[] | undefined>(undefined);
  const isReading = useRef(false);
  const latest = useRef(read);
  useEffect(() => {
    latest.current = read;
  });
  const readThem = async (): Promise<void> => {
    if (isReading.current) {
      return;
    }
    isReading.current = true;
    const answered = await sent(() => answerOrError(latest.current()));
    isReading.current = false;
    if ("data" in answered) {
      setChoices(answered.data);
    }
  };
  return { choices, read: () => void readThem() };
}

/**
 * The VAT of a product in its row, the text of its cell that opens the choices the core answers:
 * the channel's rate first, which gives the product the channel's again, then the other rates of
 * the venue, the one it has checked. A choice is sent as it is written for the core, and the one it
 * has sends nothing.
 */
export function VatChoice({
  on,
  vatRateShown,
  onChanged,
  onFailed,
}: {
  readonly on: ProductOnChannel;
  readonly vatRateShown: string;
  readonly onChanged: () => void;
  readonly onFailed: (said: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { choices, read } = useChoices<VatRateChoice>(() =>
    desktopApi.listVatRateChoices(on.channelId, on.product),
  );
  const items: MenuItem[] = (choices ?? []).map((choice, index) => ({
    value: String(index),
    label: choice.labelShown,
    isChecked: choice.isChosen,
  }));

  async function choose(value: string): Promise<void> {
    const choice = choices?.[Number(value)];
    if (choice === undefined || choice.isChosen) {
      return;
    }
    const changed = await sent(() =>
      answerOrError(
        desktopApi.changeProductVatRate(on.channelId, on.product, { vatRate: choice.vatRate }),
      ),
    );
    if ("data" in changed) {
      onChanged();
      return;
    }
    onFailed(failureOf(t, changed));
  }

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the pop-up it holds takes the keys; the choices are read as it is reached.
    <span className="channel-product-choice" {...whenPointerEnters(read)} onFocus={read}>
      <Menu
        trigger={{
          look: TriggerLook.Text,
          label: vatRateShown,
          name: t("profitability.channels.vatOf", { name: on.name, rate: vatRateShown }),
        }}
        isAlignedOnTheStart
        onOpen={read}
        items={items}
        onChoose={(value) => void choose(value)}
      />
    </span>
  );
}

/** The entry of the menu of packaging that takes every packaging off. */
const NO_PACKAGING = "none";

/**
 * The packaging of a product in its row, the name of its cell that opens the packaging the core
 * answers, each with its unit price, then "aucun", those that pack it checked. The article chosen
 * then packs it alone; the one that alone packs it sends nothing.
 */
export function PackagingChoiceOf({
  on,
  packagingNamed,
  onChanged,
  onFailed,
}: {
  readonly on: ProductOnChannel;
  readonly packagingNamed: string;
  readonly onChanged: () => void;
  readonly onFailed: (said: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { choices, read } = useChoices<PackagingChoice>(() =>
    desktopApi.listPackagingChoices(on.channelId, on.product),
  );
  const items: MenuItem[] = (choices ?? []).map((choice) => ({
    value: choice.articleId ?? NO_PACKAGING,
    label: choice.name,
    isChecked: choice.isChosen,
    ...(choice.unitPriceShown === null ? {} : { figure: choice.unitPriceShown }),
    ...(choice.articleId === null ? { isSeparated: true } : {}),
  }));

  async function choose(value: string): Promise<void> {
    const chosen = choices?.filter((choice) => choice.isChosen) ?? [];
    const isAlone = chosen.length === 1 && (chosen[0]?.articleId ?? NO_PACKAGING) === value;
    if (choices === undefined || isAlone) {
      return;
    }
    const articleId = value === NO_PACKAGING ? null : value;
    const changed = await sent(() =>
      answerOrError(desktopApi.choosePackaging(on.channelId, on.product, { articleId })),
    );
    if ("data" in changed) {
      onChanged();
      return;
    }
    onFailed(failureOf(t, changed));
  }

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the pop-up it holds takes the keys; the choices are read as it is reached.
    <span className="channel-product-choice" {...whenPointerEnters(read)} onFocus={read}>
      <Menu
        trigger={{
          look: TriggerLook.Text,
          label: packagingNamed,
          name: t("profitability.channels.packagingOf", {
            name: on.name,
            packaging: packagingNamed,
          }),
        }}
        isAlignedOnTheStart
        onOpen={read}
        items={items}
        onChoose={(value) => void choose(value)}
      />
    </span>
  );
}
