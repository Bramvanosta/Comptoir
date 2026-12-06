import { Figure, SectionHeader } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { ShownWorkshopHourlyCost } from "../api/bindings.ts";

/**
 * "Coût horaire de l'atelier" in the inspector of Établissement (`Etablissement`): the day it holds
 * on, the cost per hour and the core's sentence of how it is made, then what it is for; or, without
 * production hours that day, the core's sentence of the setting missing. Every figure and sentence
 * of it is the core's.
 */
export function WorkshopHourlyCost({
  cost,
}: {
  readonly cost: ShownWorkshopHourlyCost;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <section className="venue-inspector-section">
      <SectionHeader
        title={t("profitability.venue.workshop")}
        meta={t("profitability.venue.workshopOn", { day: cost.dayShown })}
      />
      {cost.perHour === null || cost.explanation === null ? (
        <p className="venue-inspector-text">{cost.missing}</p>
      ) : (
        <>
          <Figure value={cost.perHour} unit={t("profitability.venue.perHour")} />
          <p className="venue-inspector-text">
            {t("profitability.venue.workshopSaid", { explanation: cost.explanation })}
          </p>
        </>
      )}
    </section>
  );
}
