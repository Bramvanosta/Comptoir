import {
  Badge,
  BadgeColour,
  BadgeSize,
  Callout,
  CalloutTone,
  Panel,
  Section,
  SectionHeader,
  Text,
  TextSize,
  TextTone,
  ZapIcon,
} from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { AppliancesOnTheirPage } from "../api/bindings.ts";
import { ToVenueSettings } from "./to-venue-settings.tsx";

/**
 * The price of the kWh in the head of Appareils (`Appareils-kwh-resume`, acceptance of
 * 0.3.0-rc.2, CPT-35): the price of today and the day it counts from, given in Réglages, or, in
 * the warning colour, that it is left to give there; and "Modifier dans les Réglages".
 */
export function KwhPriceSummary({ page }: { readonly page: AppliancesOnTheirPage }): ReactElement {
  const { t } = useTranslation();
  const price = page.kwhPrice;
  return (
    <Section>
      <Panel>
        <div className="kwh-summary">
          <Badge colour={BadgeColour.Signal} icon={ZapIcon} size={BadgeSize.Medium} />
          <div className="kwh-summary-text">
            <p className="kwh-summary-line" data-missing={price === null ? "" : undefined}>
              {price === null
                ? t("profitability.appliances.kwhMissing")
                : t("profitability.appliances.kwhPrice", { amount: price.amount })}
            </p>
            <p className="kwh-summary-held">
              {price === null
                ? t("profitability.appliances.kwhMissingSaid")
                : t("profitability.appliances.kwhHeld", { held: price.held })}
            </p>
          </div>
          <ToVenueSettings />
        </div>
      </Panel>
    </Section>
  );
}

/**
 * "Comment se compte l'énergie d'une étape", the inspector of Appareils (`Appareils`): the product,
 * the computation of the step of the venue whose energy is highest as the core writes it, when
 * there is one, and what the utilisation is.
 */
export function HowTheEnergyIsCounted({
  exampleStep,
}: {
  readonly exampleStep: string | null;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <section className="appliances-inspector-section">
      <SectionHeader title={t("profitability.appliances.howCounted")} />
      <Text>{t("profitability.appliances.formula")}</Text>
      {exampleStep === null ? null : (
        <div className="appliances-example">
          <Callout tone={CalloutTone.Info} isCompact>
            <p>{exampleStep}</p>
          </Callout>
        </div>
      )}
      <Text tone={TextTone.Muted} size={TextSize.Small}>
        {t("profitability.appliances.utilisationSaid")}
      </Text>
    </section>
  );
}
