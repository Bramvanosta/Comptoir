import {
  BadgeColour,
  CoffeeIcon,
  Section,
  SectionHeader,
  Segmented,
  ShoppingBagIcon,
  StoreIcon,
  ToolbarSeparator,
} from "@comptoir/ui";
import { type ReactElement, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { CountedParts, ProductsSoldOnChannel, ShownChannel } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { EmptyList } from "../listing/empty-list.tsx";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { usePendingRemovals, useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ChannelCreationSheet } from "./channel-creation-sheet.tsx";
import { ChannelMenu } from "./channel-menu.tsx";
import { ChannelProducts } from "./channel-products.tsx";
import { ChannelSettings } from "./channel-settings.tsx";
import { ProfitabilityEntry, useProfitabilityInTheSidebar } from "./profitability-entries.tsx";
import { keyOfCountedParts, useStationPreferences } from "./station-preferences.tsx";

/** The products of a channel as read, with the channel and the parts counted they were read for. */
type ProductsRead = {
  readonly key: string;
  readonly sold: ProductsSoldOnChannel;
};

/** The badges of a station without a channel: where a tea room sells, in place, to take away, out. */
const MARKS_OF_THE_CHANNELS = [
  { colour: BadgeColour.Rose, icon: CoffeeIcon },
  { colour: BadgeColour.Lavender, icon: ShoppingBagIcon },
  { colour: BadgeColour.Gold, icon: StoreIcon },
];

const keyOf = (channelId: string, countedParts: CountedParts): string =>
  `${channelId} ${keyOfCountedParts(countedParts)}`;

/**
 * The channels shown, and the one chosen: the one chosen here last, or the one the station keeps
 * (CPT-14.8), or the first; none while there is none. A channel created here, or brought back by
 * the undo of its deletion, is shown at once, after the others, until the core lists it; a channel
 * deleted leaves at once and, when it is still the one shown, the one before it is chosen, or the
 * one after it when it was the first: a channel chosen while the deletion was under way stays.
 */
function useChosenChannel(listed: readonly ShownChannel[] | undefined) {
  const station = useStationPreferences();
  const { isHidden } = usePendingRemovals();
  const [chosenHere, setChosenHere] = useState<string | undefined>(undefined);
  const [shownAtOnce, setShownAtOnce] = useState<ShownChannel | undefined>(undefined);
  const channels = (
    listed === undefined ||
    shownAtOnce === undefined ||
    listed.some(({ id }) => id === shownAtOnce.id)
      ? listed
      : [...listed, shownAtOnce]
  )?.filter(({ id }) => !isHidden(id));
  const wanted = chosenHere ?? station?.preferences?.channelId ?? undefined;
  const chosen = channels?.find((channel) => channel.id === wanted) ?? channels?.[0];
  const choose = (id: string): void => {
    setChosenHere(id);
    station?.chooseChannel(id);
  };
  const chooseAtOnce = (channel: ShownChannel): void => {
    setShownAtOnce(channel);
    choose(channel.id);
  };
  const chooseBeside = (deleted: ShownChannel): void => {
    if (shownAtOnce?.id === deleted.id) {
      setShownAtOnce(undefined);
    }
    if (chosen?.id !== deleted.id) {
      return;
    }
    const at = channels?.findIndex(({ id }) => id === deleted.id) ?? -1;
    const beside = at < 0 ? undefined : (channels?.[at - 1] ?? channels?.[at + 1]);
    if (beside !== undefined) {
      choose(beside.id);
    }
  };
  return { channels, chosen, choose, chooseAtOnce, chooseBeside };
}

/**
 * Canaux, the first entry of Rentabilité (`Canaux`, `Rentabilite-canal-nouveau`,
 * `Rentabilite-canal-vide`, `Rentabilite-canaux-sans-tva`): its toolbar, the count of the channels,
 * the channels in a segmented control and "Nouveau canal"; the settings of the channel chosen, each
 * changed in place; and its products, with the parts counted the station keeps, chosen in Réglages
 * (Q-1006).
 * Every word and figure of a cost or a margin is the core's; the products are read again once a
 * setting changed, the parts counted changed in Réglages, a product changed or was taken off, or the database
 * changed. The frame puts it in a `Content`.
 */
export function ChannelsScreen(): ReactElement {
  const { t } = useTranslation();
  const station = useStationPreferences();
  const channels = useAskedListing(() => desktopApi.listChannels());
  const listed = channels.listed;
  useProfitabilityInTheSidebar(ProfitabilityEntry.Channels, listed?.countShown ?? "");
  const {
    channels: shown,
    chosen,
    choose,
    chooseAtOnce,
    chooseBeside,
  } = useChosenChannel(listed?.channels);
  const nameField = useRef<HTMLElement>(null);
  const [isCreating, setIsCreating] = useState(false);
  // What is said of a deletion that did not go through, on the channel and the products it was
  // said with: another channel chosen, or the products read again after a write, take it away.
  const [failure, setFailure] = useState<
    { readonly said: string; readonly on: string; readonly with: unknown } | undefined
  >(undefined);
  const countedParts = station?.preferences?.countedParts;
  const key =
    chosen === undefined || countedParts === undefined ? "" : keyOf(chosen.id, countedParts);
  const products = useAskedListing<ProductsRead>(
    async () => {
      if (chosen === undefined || countedParts === undefined) {
        return undefined;
      }
      const sold = await desktopApi.readProductsSoldOnChannel(chosen.id, countedParts);
      return { key, sold };
    },
    { atOnce: key, skip: key === "" },
  );
  // A product taken off, a channel deleted or brought back: the channels and the products are
  // read again.
  useReadAfterARemoval(() => {
    channels.readAgain();
    products.readAgain();
  });
  const title = t("profitability.entries.channels.title");

  if (listed === undefined) {
    return (
      <>
        <ScreenToolbar title={title} />
        {channels.hasFailed ? (
          <ListingFailure
            message={t("profitability.channels.loadFailed")}
            onRetry={channels.readAgain}
          />
        ) : null}
      </>
    );
  }
  const sold = products.listed?.key === key ? products.listed.sold : undefined;
  const said =
    failure !== undefined && failure.on === chosen?.id && failure.with === sold
      ? failure.said
      : undefined;
  const changed = (): void => {
    channels.readAgain();
    products.readAgain();
  };
  let body: ReactElement | null = null;
  if (chosen !== undefined && sold !== undefined && countedParts !== undefined) {
    body = (
      <>
        <Section>
          <SectionHeader title={t("profitability.channels.settings", { name: chosen.name })} />
          <ChannelSettings
            key={chosen.id}
            channel={chosen}
            nameField={nameField}
            subjectToVat={sold.subjectToVat}
            onChanged={changed}
          />
        </Section>
        <ChannelProducts
          key={chosen.id}
          channel={chosen}
          sold={sold}
          countedParts={countedParts}
          onChanged={products.readAgain}
        />
      </>
    );
  } else if (shown?.length === 0) {
    body = (
      <EmptyList
        marks={MARKS_OF_THE_CHANNELS}
        title={t("profitability.channels.empty.title")}
        text={t("profitability.channels.empty.text")}
        action={{ label: t("profitability.channels.newChannel"), onAct: () => setIsCreating(true) }}
      />
    );
  } else if (products.hasFailed) {
    body = (
      <ListingFailure
        message={t("profitability.channels.productsLoadFailed")}
        onRetry={products.readAgain}
      />
    );
  }
  return (
    <>
      <ScreenToolbar title={title} subtitle={listed.countShown}>
        {chosen === undefined ? null : (
          <Segmented
            label={t("profitability.channels.channel")}
            options={(shown ?? []).map((channel) => ({ value: channel.id, label: channel.name }))}
            value={chosen.id}
            onValueChange={choose}
          />
        )}
        {chosen === undefined ? null : <ToolbarSeparator />}
        <ChannelCreationSheet
          isOpen={isCreating}
          onOpenChange={setIsCreating}
          onCreated={(created) => {
            chooseAtOnce(created);
            channels.readAgain();
          }}
        />
        <ChannelMenu
          channel={chosen}
          nameField={nameField}
          onDeleted={(deleted) => {
            chooseBeside(deleted);
            channels.readAgain();
          }}
          onBack={chooseAtOnce}
          onSaid={(text) =>
            setFailure(
              text === undefined || chosen === undefined
                ? undefined
                : { said: text, on: chosen.id, with: sold },
            )
          }
        />
      </ScreenToolbar>
      {said === undefined ? null : (
        <p className="channel-deletion-failure" role="alert">
          {said}
        </p>
      )}
      {body}
    </>
  );
}
