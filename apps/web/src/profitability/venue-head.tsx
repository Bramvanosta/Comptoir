import { Figure, Panel, Section } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useId } from "react";
import { useTranslation } from "react-i18next";
import type {
  HeldStanding,
  ShownVenue,
  ShownWorkSettings,
  ShownWorkshopHourlyCost,
} from "../api/bindings.ts";
import { ToVenueSettings } from "./to-venue-settings.tsx";

/** The settings summed up in one line, and whether one of them is left to give. */
type Summary = { readonly line: string; readonly isMissing: boolean };

/**
 * The settings of the venue in one line (`Etablissement-charges`): the target hourly rate, the
 * production hours of a month and the VAT, `20,00 € de l'heure, 115 h par mois, assujettie à la
 * TVA`; what is not given said in its place.
 */
function summaryOf(t: TFunction, venue: ShownVenue, work: ShownWorkSettings): Summary {
  const rate = work.targetHourlyRate.amount;
  const hours = work.productionHours.perMonth;
  const vat = t(
    venue.subjectToVat
      ? "profitability.venue.summary.subjectToVat"
      : "profitability.venue.summary.notSubjectToVat",
  );
  if (rate === null && hours === null) {
    const missing = t("profitability.venue.summary.bothMissing");
    return {
      line: t("profitability.venue.summary.lineMissing", { missing, vat }),
      isMissing: true,
    };
  }
  const line = t("profitability.venue.summary.line", {
    rate:
      rate === null
        ? t("profitability.venue.summary.rateMissing")
        : t("profitability.venue.summary.rate", { amount: rate }),
    hours:
      hours === null
        ? t("profitability.venue.summary.hoursMissing")
        : t("profitability.venue.summary.hours", { hours }),
    vat,
  });
  return { line, isMissing: rate === null || hours === null };
}

/** The nearest value that waits for its day, in a history that comes from the latest. */
function nearestWaiting<Value extends { readonly standing: HeldStanding }>(
  values: readonly Value[],
): Value | undefined {
  const waiting = values.filter(({ standing }) => standing === "waiting");
  return waiting[waiting.length - 1];
}

/**
 * The nearest value to come of the rate or of the hours, said in one sentence (`Le taux horaire
 * passe à 22,00 € à partir du 1er janv. 2027.`); none without one.
 */
function comingOf(t: TFunction, work: ShownWorkSettings): string | undefined {
  const rate = nearestWaiting(work.targetHourlyRate.values);
  const hours = nearestWaiting(work.productionHours.values);
  if (rate !== undefined && (hours === undefined || rate.date <= hours.date)) {
    return t("profitability.venue.summary.rateComing", { amount: rate.amount, held: rate.held });
  }
  return hours === undefined
    ? undefined
    : t("profitability.venue.summary.hoursComing", { hours: hours.label, held: hours.held });
}

/**
 * The head of Établissement (`Etablissement-charges`, `Etablissement-vide`): "Coût horaire de
 * l'atelier" on the day it holds, its figure and the core's sentence of how it is made, or the
 * core's sentence of what it misses; then the settings in one line, in the warning colour while
 * one is left to give, the nearest value to come, and "Modifier dans les Réglages".
 */
export function VenueHead({
  venue,
  work,
  workshop,
}: {
  readonly venue: ShownVenue;
  readonly work: ShownWorkSettings;
  readonly workshop: ShownWorkshopHourlyCost;
}): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const summary = summaryOf(t, venue, work);
  const coming = comingOf(t, work);
  const { perHour, explanation } = workshop;
  return (
    <Section>
      <Panel>
        <section className="venue-head" aria-labelledby={headingId}>
          <div className="venue-cost-title">
            <h2 id={headingId} className="ui-label">
              {t("profitability.venue.workshop")}
            </h2>
            <span className="venue-cost-day">
              {t("profitability.venue.workshopOn", { day: workshop.dayShown })}
            </span>
          </div>
          {perHour === null || explanation === null ? (
            <p className="venue-cost-said">{workshop.missing}</p>
          ) : (
            <>
              <Figure value={perHour} unit={t("profitability.venue.perHour")} />
              <p className="venue-cost-said" data-muted="">
                {t("profitability.venue.workshopSaid", { explanation })}
              </p>
            </>
          )}
          <div className="venue-summary">
            <div className="venue-summary-text">
              <p className="venue-summary-line" data-missing={summary.isMissing ? "" : undefined}>
                {summary.line}
              </p>
              {coming === undefined ? null : <p className="venue-summary-coming">{coming}</p>}
            </div>
            <ToVenueSettings />
          </div>
        </section>
      </Panel>
    </Section>
  );
}
