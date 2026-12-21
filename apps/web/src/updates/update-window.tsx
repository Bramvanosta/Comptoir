import { type ReactElement, type RefObject, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { UpdatesShown } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { sizeTheWindow } from "../api/window-size.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useUpdatesRead } from "./updates-read.ts";
import "./updates.css";

const askForUpdates = (): Promise<UpdatesShown> => desktopApi.readUpdates();

// What starts a drag of the window: its top, under the lights.
const DRAG_REGION = { "data-tauri-drag-region": "" } as const;

/**
 * Keeps the window as high as what it says, as an alert of macOS is (acceptance of 0.3.0-rc.2,
 * CPT-18): its height is the foot of `said`, set at once and again each time what it holds changes,
 * its width kept. A size the shell could not set leaves the window as it was. What it holds is
 * watched by a `MutationObserver`, not a `ResizeObserver`, which the Safari of High Sierra lacks.
 */
function useWindowFitted(said: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const shown = said.current;
    if (shown === null) {
      return undefined;
    }
    const fit = (): void =>
      void sizeTheWindow(window.innerWidth, Math.ceil(shown.getBoundingClientRect().bottom)).catch(
        () => undefined,
      );
    fit();
    const observer = new MutationObserver(fit);
    observer.observe(shown, {
      childList: true,
      subtree: true,
      characterData: true,
      attributes: true,
    });
    return () => observer.disconnect();
  }, [said]);
}

/** The icon of the application, the receipt on the prune square, as Prune A draws it. */
function ApplicationIcon(): ReactElement {
  return (
    <span className="update-icon" data-theme="light" aria-hidden="true">
      <span className="update-icon-receipt">
        <span className="update-icon-line" />
        <span className="update-icon-line" />
        <span className="update-icon-line" />
        <span className="update-icon-line" />
      </span>
    </span>
  );
}

/** A button of the window as macOS draws it: a capsule, the default one in the system's accent. */
function WindowButton({
  label,
  isDefault = false,
  busy,
  onPress,
}: {
  readonly label: string;
  readonly isDefault?: boolean;
  readonly busy?: string | undefined;
  readonly onPress: () => void;
}): ReactElement {
  return (
    <button
      type="button"
      className="update-window-button"
      data-default={isDefault ? "" : undefined}
      aria-busy={busy === undefined ? undefined : true}
      onClick={busy === undefined ? onPress : undefined}
    >
      {busy ?? label}
    </button>
  );
}

/** What the window says once read, by where the updates stand, and its buttons. */
function UpdateSaid({ shown }: { readonly shown: UpdatesShown }): ReactElement {
  const { t } = useTranslation();
  const notesId = useId();
  const [installing, setInstalling] = useState(false);
  const close = (): void => void desktopApi.closeUpdateNotes().catch(() => undefined);
  const install = (): void => {
    setInstalling(true);
    desktopApi.restartToUpdate().then(
      () => setInstalling(false),
      () => setInstalling(false),
    );
  };
  const { status } = shown;
  const ok = <WindowButton label={t("updates.ok")} isDefault onPress={close} />;
  switch (status.state) {
    case "available":
      return (
        <>
          <div>
            <h1 className="update-window-title">
              {t("updates.available", { version: status.version })}
            </h1>
            <p className="update-window-hint">{t("updates.youHave", { running: shown.running })}</p>
          </div>
          {status.notes.length === 0 ? null : (
            <section className="update-window-notes" aria-labelledby={notesId}>
              <h2 className="update-window-label" id={notesId}>
                {t("updates.news")}
              </h2>
              <ul className="update-window-list">
                {status.notes.map((note) => (
                  <li key={note}>{note}</li>
                ))}
              </ul>
            </section>
          )}
          <div className="update-window-buttons">
            <WindowButton label={t("updates.later")} onPress={close} />
            <WindowButton
              label={t("updates.install")}
              isDefault
              busy={installing ? t("updates.installing") : undefined}
              onPress={install}
            />
          </div>
        </>
      );
    case "up_to_date":
      return (
        <>
          <div>
            <h1 className="update-window-title">{t("updates.upToDate")}</h1>
            <p className="update-window-hint">
              {t("updates.upToDateSaid", { running: shown.running })}
            </p>
          </div>
          <div className="update-window-buttons">{ok}</div>
        </>
      );
    case "failed":
      return (
        <>
          <div>
            <h1 className="update-window-title">{t("updates.failed")}</h1>
            <p className="update-window-hint">
              {t("updates.failedSaid", { reason: status.reason })}
            </p>
          </div>
          <div className="update-window-buttons">{ok}</div>
        </>
      );
    default:
      return (
        <div>
          <h1 className="update-window-title" aria-busy="true">
            {t("updates.checking")}
          </h1>
          <p className="update-window-hint">
            {t("updates.checkingSaid", { running: shown.running })}
          </p>
        </div>
      );
  }
}

/**
 * The window of the notes of an update, a window of its own that the shell opens on "Nouveautés"
 * and on "Rechercher les mises à jour": the icon of the application, then, by where the updates
 * stand, the check under way, that the application is up to date, why the update failed, or the version
 * found, the one that runs, its notes from the feed, "Plus tard" and "Installer et redémarrer".
 * Read again each time the shell says the updates changed.
 */
export function UpdateWindow(): ReactElement {
  const { t } = useTranslation();
  const { updates, reread } = useUpdatesRead(askForUpdates);
  const body = useRef<HTMLDivElement>(null);
  useWindowFitted(body);
  return (
    <main className="update-window">
      <div className="update-window-bar" {...DRAG_REGION} />
      <div className="update-window-body" ref={body}>
        <ApplicationIcon />
        <div className="update-window-said">
          {updates.isRead ? (
            <UpdateSaid shown={updates.read} />
          ) : updates.failed ? (
            <ListingFailure message={t("updates.loadFailed")} onRetry={reread} />
          ) : null}
        </div>
      </div>
    </main>
  );
}
