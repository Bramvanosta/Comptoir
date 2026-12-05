import { Button, ButtonSize, ButtonVariant } from "@comptoir/ui";
import { type ReactElement, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { UpdatesShown } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useUpdatesRead } from "../updates/updates-read.ts";
import {
  SettingsGroup,
  SettingsPane,
  SettingsRow,
  SettingsSection,
  useAsked,
} from "./settings-parts.tsx";

const askForUpdates = (): Promise<UpdatesShown> => desktopApi.readUpdates();

/** What the first row says of the version and the last check, by where the updates stand. */
function useVersionSaid(shown: UpdatesShown): { readonly name: string; readonly said: string } {
  const { t } = useTranslation();
  const running = t("settings.updates.running", { version: shown.running });
  const checked = shown.checked;
  const { status } = shown;
  switch (status.state) {
    case "checking":
      return { name: running, said: t("settings.updates.checking") };
    case "up_to_date":
      return checked === null
        ? { name: running, said: t("settings.updates.notChecked") }
        : { name: running, said: t("settings.updates.upToDate", { checked }) };
    case "available":
      return {
        name: t("settings.updates.available", { version: status.version }),
        said:
          checked === null
            ? t("settings.updates.notChecked")
            : t("settings.updates.youHave", { running: shown.running, checked }),
      };
    case "failed":
      return {
        name: running,
        said:
          checked === null
            ? status.reason
            : t("settings.updates.failed", { reason: status.reason, checked }),
      };
    default:
      return { name: running, said: t("settings.updates.notChecked") };
  }
}

/** The pane once read: the version and its button, the notes of an update, and the setting. */
function UpdatesRows({
  shown,
  onAnswered,
}: {
  readonly shown: UpdatesShown;
  readonly onAnswered: (shown: UpdatesShown) => void;
}): ReactElement {
  const { t } = useTranslation();
  const asked = useAsked();
  const automaticId = useId();
  const [automatic, setAutomatic] = useState(shown.automatic);
  const [isBusy, setIsBusy] = useState(false);
  const [failure, setFailure] = useState<string | undefined>(undefined);
  const { name, said } = useVersionSaid(shown);
  const { status } = shown;

  async function checkNow(): Promise<void> {
    setIsBusy(true);
    setFailure(
      await asked(async () => {
        onAnswered(await desktopApi.checkForUpdates());
      }),
    );
    setIsBusy(false);
  }

  async function install(): Promise<void> {
    setIsBusy(true);
    setFailure(await asked(desktopApi.restartToUpdate));
    setIsBusy(false);
  }

  async function toggle(): Promise<void> {
    const chosen = !automatic;
    setAutomatic(chosen);
    setFailure(await asked(() => desktopApi.chooseAutomaticUpdateCheck(chosen)));
  }

  const button =
    status.state === "available" ? (
      <Button
        size={ButtonSize.Small}
        variant={ButtonVariant.Primary}
        busy={isBusy ? t("settings.updates.installing") : undefined}
        onClick={() => void install()}
      >
        {t("settings.updates.install")}
      </Button>
    ) : (
      <Button
        size={ButtonSize.Small}
        busy={isBusy || status.state === "checking" ? t("settings.updates.checking") : undefined}
        onClick={() => void checkNow()}
      >
        {t("settings.updates.checkNow")}
      </Button>
    );

  return (
    <>
      <SettingsGroup>
        <SettingsRow name={name} said={said}>
          {button}
        </SettingsRow>
      </SettingsGroup>
      {status.state === "available" && status.notes.length > 0 ? (
        <SettingsSection label={t("settings.updates.notes")}>
          <SettingsGroup>
            {status.notes.map((note) => (
              <SettingsRow key={note} name={note} />
            ))}
          </SettingsGroup>
        </SettingsSection>
      ) : null}
      <SettingsGroup>
        <SettingsRow
          name={t("settings.updates.automatic")}
          nameId={automaticId}
          said={t("settings.updates.automaticSaid")}
        >
          <button
            type="button"
            role="switch"
            aria-checked={automatic}
            aria-labelledby={automaticId}
            className="settings-switch"
            onClick={() => void toggle()}
          />
        </SettingsRow>
      </SettingsGroup>
      {failure === undefined ? null : (
        <p role="alert" className="settings-failure">
          {failure}
        </p>
      )}
    </>
  );
}

/**
 * The pane Mises à jour: the version and the last check, said as where the updates stand, with
 * "Rechercher maintenant", or "Installer et redémarrer" and the notes of an update found; then
 * "Rechercher automatiquement". Read again each time the shell says the updates changed.
 */
export function UpdatesPane(): ReactElement {
  const { t } = useTranslation();
  const { updates, reread, answered } = useUpdatesRead(askForUpdates);
  return (
    <SettingsPane>
      {updates.isRead ? (
        <UpdatesRows shown={updates.read} onAnswered={answered} />
      ) : updates.failed ? (
        <ListingFailure message={t("settings.updates.loadFailed")} onRetry={reread} />
      ) : null}
    </SettingsPane>
  );
}
