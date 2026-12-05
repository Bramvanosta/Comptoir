import { RefreshIcon } from "@comptoir/ui";
import { type ReactElement, useId } from "react";
import { useTranslation } from "react-i18next";
import type { ReadyUpdate } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useUpdatesRead } from "./updates-read.ts";
import "./updates.css";

const askForTheUpdateReady = (): Promise<ReadyUpdate | null> => desktopApi.readUpdateReady();

/**
 * The update downloaded, which installs when the application quits, read when the window shows and
 * each time the shell says the updates changed: `undefined` while there is none.
 */
export function useReadyUpdate(): ReadyUpdate | undefined {
  const { updates } = useUpdatesRead(askForTheUpdateReady);
  return updates.isRead && updates.read !== null ? updates.read : undefined;
}

/**
 * The card at the foot of the sidebar once an update is downloaded: its version ready, that it
 * installs when the application quits, "Redémarrer", which installs it now and starts it again,
 * and "Nouveautés", which opens the window of its notes. A failure of the install is said by the
 * shell, in the dialog of CPT-18.8.
 */
export function UpdateCard({ ready }: { readonly ready: ReadyUpdate }): ReactElement {
  const { t } = useTranslation();
  const titleId = useId();
  return (
    <section className="update-card" aria-labelledby={titleId}>
      <h2 className="update-card-title" id={titleId}>
        <RefreshIcon />
        <span>{t("updates.ready", { version: ready.version })}</span>
      </h2>
      <p className="update-card-said">{t("updates.readySaid")}</p>
      <div className="update-card-buttons">
        <button
          type="button"
          className="update-card-button"
          data-default=""
          onClick={() => void desktopApi.restartToUpdate().catch(() => undefined)}
        >
          {t("updates.restart")}
        </button>
        <button
          type="button"
          className="update-card-button"
          onClick={() => void desktopApi.openUpdateNotes().catch(() => undefined)}
        >
          {t("updates.news")}
        </button>
      </div>
    </section>
  );
}
