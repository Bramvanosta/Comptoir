import {
  Button,
  ButtonSize,
  ButtonVariant,
  ChevronLeftIcon,
  ChevronRightIcon,
  IconButton,
  PlusIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type RefObject, useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";

/** How many cards of the channels a recipe is sold on show at once (CPT-43). */
export const SHOWN_AT_ONCE = 2;

/** A channel the recipe is not sold on, as its line names it. */
export type UnsoldChannel = { readonly channelId: string; readonly name: string };

/**
 * Where the carousel of the channels sold stands: the first card shown, moved one card at a time
 * so that its last page is always full, and kept inside the channels sold when there are fewer.
 * A channel revealed is brought into view once it is sold, then its card is given the focus: the
 * one a price was just given to, or the one whose sale came back.
 */
export function useChannelCarousel(
  soldIds: readonly string[],
  focusOn: (channelId: string) => void,
) {
  const [first, setFirst] = useState(0);
  const [revealed, setRevealed] = useState<string | undefined>(undefined);
  const last = Math.max(0, soldIds.length - SHOWN_AT_ONCE);
  const at = Math.min(first, last);
  const index = revealed === undefined ? -1 : soldIds.indexOf(revealed);

  // biome-ignore lint/correctness/useExhaustiveDependencies: the place of the channel revealed and where the carousel stands are what move it.
  useEffect(() => {
    if (revealed === undefined || index === -1) {
      return;
    }
    const wanted = index < at ? index : Math.max(at, index - SHOWN_AT_ONCE + 1);
    if (wanted !== at) {
      setFirst(wanted);
      return;
    }
    focusOn(revealed);
    setRevealed(undefined);
  }, [revealed, index, at]);

  return {
    at,
    hasPrevious: at > 0,
    hasNext: at < last,
    previous: (): void => setFirst(Math.max(0, at - 1)),
    next: (): void => setFirst(Math.min(last, at + 1)),
    reveal: setRevealed,
  };
}

/**
 * At the end of the title line, where the carousel stands, "1 et 2 sur 3", said politely when it
 * moves, and its arrows; at an end, its arrow is dimmed and does nothing, keeping the focus.
 */
export function ChannelsPager({
  at,
  count,
  hasPrevious,
  hasNext,
  onPrevious,
  onNext,
}: {
  readonly at: number;
  readonly count: number;
  readonly hasPrevious: boolean;
  readonly hasNext: boolean;
  readonly onPrevious: () => void;
  readonly onNext: () => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="recipe-channels-pager">
      <span className="recipe-channels-at" aria-live="polite">
        {t("recipes.page.channels.shownAt", { first: at + 1, second: at + 2, count })}
      </span>
      <IconButton
        icon={ChevronLeftIcon}
        label={t("recipes.page.channels.previous")}
        variant={ButtonVariant.Secondary}
        size={ButtonSize.Small}
        aria-disabled={!hasPrevious}
        onClick={() => {
          if (hasPrevious) {
            onPrevious();
          }
        }}
      />
      <IconButton
        icon={ChevronRightIcon}
        label={t("recipes.page.channels.next")}
        variant={ButtonVariant.Secondary}
        size={ButtonSize.Small}
        aria-disabled={!hasNext}
        onClick={() => {
          if (hasNext) {
            onNext();
          }
        }}
      />
    </div>
  );
}

/** Names joined as French joins them: "Commande", "Commande et Marché", "Commande, Marché et Événement". */
export function namesInFrench(t: TFunction, names: readonly string[]): string {
  const [head = "", ...rest] = names;
  return rest.reduce(
    (joined, name, index) =>
      index === rest.length - 1
        ? t("recipes.page.channels.namesAnd", { names: joined, last: name })
        : t("recipes.page.channels.namesComma", { names: joined, next: name }),
    head,
  );
}

/**
 * The channels the recipe is not sold on, on one line under the cards: "Pas vendue en Événement.",
 * and "Lui donner un prix" for each, which opens the sheet that sells it there. With several, each
 * button names its channel; alone, it is described by the sentence.
 */
export function UnsoldChannels({
  channels,
  onGivePrice,
  openerOf,
}: {
  readonly channels: readonly UnsoldChannel[];
  readonly onGivePrice: (channelId: string) => void;
  readonly openerOf: (channelId: string) => RefObject<HTMLElement | null>;
}): ReactElement {
  const { t } = useTranslation();
  const saidId = useId();
  const isAlone = channels.length === 1;
  return (
    <div className="recipe-channels-unsold">
      <p id={saidId}>
        {t("recipes.page.channels.unsold", {
          channels: namesInFrench(
            t,
            channels.map(({ name }) => name),
          ),
        })}
      </p>
      {channels.map(({ channelId, name }) => (
        <Button
          key={channelId}
          size={ButtonSize.Small}
          ref={openerOf(channelId)}
          aria-haspopup="dialog"
          {...(isAlone ? { "aria-describedby": saidId } : {})}
          onClick={() => onGivePrice(channelId)}
        >
          <PlusIcon />
          {isAlone
            ? t("recipes.page.channels.givePrice")
            : t("recipes.page.channels.givePriceOn", { name })}
        </Button>
      ))}
    </div>
  );
}
