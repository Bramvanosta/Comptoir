import { Button, Content, Inspector, PlusIcon, Section, SectionHeader, Split } from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ApplianceRows, type NameGiven } from "./appliance-rows.tsx";
import { HowTheEnergyIsCounted, KwhPriceSummary } from "./kwh-price.tsx";
import { nameToLinkIn } from "./name-to-link.ts";
import { NamesWithoutAnAppliance } from "./names-without-an-appliance.tsx";
import { ProfitabilityEntry, useProfitabilityInTheSidebar } from "./profitability-entries.tsx";
import "./appliances.css";

/**
 * Appareils, the third entry of Rentabilité (`Appareils`, `Rentabilite-appareil-relier`): its
 * toolbar, its subtitle and "Nouvel appareil", which gives the focus to the form at the foot of the
 * list; the names the steps hold without an appliance, each linked to an appliance or created; the
 * appliances, each changed in its row; above them, the price of the kWh summed up, given in
 * Réglages (acceptance of 0.3.0-rc.2, CPT-35); beside them, how the energy of a step is counted. One read of the core answers it all, read again after each write, once the
 * database changed or the window takes the focus back; the count of the sidebar follows. Opened
 * from the cost of a recipe on a name to link, that name takes the focus once shown.
 */
export function AppliancesScreen(): ReactElement {
  const { t } = useTranslation();
  const asked = useAskedListing(() => desktopApi.readAppliancesPage());
  const page = asked.listed;
  useProfitabilityInTheSidebar(ProfitabilityEntry.Appliances, page?.subtitle ?? "");
  // An appliance deleted, or brought back by "Annuler": the screen is read again.
  useReadAfterARemoval(asked.readAgain);
  const [focusAsked, setFocusAsked] = useState(0);
  const [nameGiven, setNameGiven] = useState<NameGiven>({ name: "", times: 0 });
  const title = t("profitability.entries.appliances.title");
  const nameToLink = nameToLinkIn(useLocation().state);

  if (page === undefined) {
    return (
      <>
        <ScreenToolbar title={title} />
        <Content>
          {asked.hasFailed ? (
            <ListingFailure
              message={t("profitability.appliances.loadFailed")}
              onRetry={asked.readAgain}
            />
          ) : null}
        </Content>
      </>
    );
  }
  return (
    <>
      <ScreenToolbar title={title} subtitle={page.subtitle}>
        <Button onClick={() => setFocusAsked((times) => times + 1)}>
          <PlusIcon />
          {t("profitability.appliances.newAppliance")}
        </Button>
      </ScreenToolbar>
      <Split>
        <Content>
          <KwhPriceSummary page={page} />
          <NamesWithoutAnAppliance
            names={page.namesWithoutAnAppliance}
            countShown={page.namesCountShown}
            appliances={page.appliances}
            nameToLink={nameToLink}
            onLinked={asked.readAgain}
            onCreate={(name) => setNameGiven(({ times }) => ({ name, times: times + 1 }))}
          />
          <Section>
            <SectionHeader
              title={t("profitability.appliances.title")}
              meta={t("profitability.appliances.meta")}
            />
            <ApplianceRows
              appliances={page.appliances}
              focusAsked={focusAsked}
              nameGiven={nameGiven}
              onChanged={asked.readAgain}
            />
          </Section>
        </Content>
        <Inspector label={t("profitability.appliances.inspector")}>
          <HowTheEnergyIsCounted exampleStep={page.exampleStep} />
        </Inspector>
      </Split>
    </>
  );
}
