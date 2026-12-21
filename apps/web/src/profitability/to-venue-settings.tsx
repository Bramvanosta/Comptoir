import { Button, ButtonSize, SettingsIcon } from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { desktopApi } from "../api/desktop-client.ts";

/**
 * "Modifier dans les Réglages" (`Etablissement-charges`, `Appareils-kwh-resume`): opens Réglages on
 * its tab Établissement, where the settings of the venue are given; a window that does not open is
 * said under the button.
 */
export function ToVenueSettings(): ReactElement {
  const { t } = useTranslation();
  const [hasFailed, setHasFailed] = useState(false);

  function open(): void {
    setHasFailed(false);
    desktopApi.openSettings("venue").catch(() => setHasFailed(true));
  }

  return (
    <div className="to-venue-settings">
      <Button size={ButtonSize.Small} onClick={open}>
        <SettingsIcon />
        {t("profitability.venue.summary.toSettings")}
      </Button>
      {hasFailed ? (
        <p className="to-venue-settings-failure" role="alert">
          {t("profitability.venue.summary.notOpened")}
        </p>
      ) : null}
    </div>
  );
}
