import { Button, HandIcon } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { otherLabour, useStationPreferences } from "./station-preferences.tsx";

/**
 * The labour switch of the toolbars that show a cost (Q-405, Q-1006): one toggle button "Main
 * d'oeuvre", pressed while the figures count labour, which keeps the other position on the station
 * as "Avec la main d'oeuvre" (⇧⌘L) of Présentation does. Its name stays "Main d'oeuvre"; its pressed
 * state says whether labour is counted, and its tooltip says it in words. Drawn once the preferences
 * are read.
 */
export function LabourButton(): ReactElement | null {
  const { t } = useTranslation();
  const station = useStationPreferences();
  const labour = station?.preferences?.labour;
  if (station === undefined || labour === undefined) {
    return null;
  }
  const isIncluded = labour === "included";
  return (
    <Button
      aria-pressed={isIncluded}
      title={isIncluded ? t("profitability.labour.included") : t("profitability.labour.leftOut")}
      onClick={() => station.chooseLabour(otherLabour(labour))}
    >
      <HandIcon />
      {t("profitability.labour.name")}
    </Button>
  );
}
