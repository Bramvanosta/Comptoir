import { Section, SectionHeader, Segmented, ToolbarSeparator } from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import type { CountedParts, ProductsSoldOnChannel, ShownChannel } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ChannelCreationSheet } from "./channel-creation-sheet.tsx";
import { ChannelProducts } from "./channel-products.tsx";
import { ChannelSettings } from "./channel-settings.tsx";
import { ProfitabilityEntry, useProfitabilityInTheSidebar } from "./profitability-entries.tsx";
import { keyOfCountedParts, useStationPreferences } from "./station-preferences.tsx";

/** The products of a channel as read, with the channel and the parts counted they were read for. */
type ProductsRead = {
  readonly key: string;
  readonly sold: ProductsSoldOnChannel;
};

const keyOf = (channelId: string, countedParts: CountedParts): string =>
  `${channelId} ${keyOfCountedParts(countedParts)}`;

/**
 * The channels shown, and the one chosen: the one chosen here last, or the one the station keeps
 * (CPT-14.8), or the first; none while there is none. A channel created here is shown at once,
 * after the others, until the core lists it.
 */
function useChosenChannel(listed: readonly ShownChannel[] | undefined) {
  const station = useStationPreferences();
  const [chosenHere, setChosenHere] = useState<string | undefined>(undefined);
  const [created, setCreated] = useState<ShownChannel | undefined>(undefined);
  const channels =
    listed === undefined || created === undefined || listed.some(({ id }) => id === created.id)
      ? listed
      : [...listed, created];
  const wanted = chosenHere ?? station?.preferences?.channelId ?? undefined;
  const chosen = channels?.find((channel) => channel.id === wanted) ?? channels?.[0];
  const choose = (id: string): void => {
    setChosenHere(id);
    station?.chooseChannel(id);
  };
  const chooseCreated = (channel: ShownChannel): void => {
    setCreated(channel);
    choose(channel.id);
  };
  return { channels, chosen, choose, chooseCreated };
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
  const { channels: shown, chosen, choose, chooseCreated } = useChosenChannel(listed?.channels);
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
  // A product taken off once its banner closed: the products are read again.
  useReadAfterARemoval(products.readAgain);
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
          onCreated={(created) => {
            chooseCreated(created);
            channels.readAgain();
          }}
        />
      </ScreenToolbar>
      {body}
    </>
  );
}
