import { Button, ButtonSize } from "@comptoir/ui";
import { type ReactElement, useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { LastExportShown } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { SettingsGroup, SettingsPane, SettingsRow, useAsked } from "./settings-parts.tsx";

/** What the pane reads: the folder of the data written, and the last export, none before the first. */
type DataRead = { readonly folder: string; readonly lastExport: LastExportShown | null };

const askForData = async (): Promise<DataRead> => {
  const [folder, lastExport] = await Promise.all([
    desktopApi.readDataFolder(),
    desktopApi.readLastExport(),
  ]);
  return { folder, lastExport };
};

/**
 * The folder and the last export, read when the pane shows and again each time the window comes
 * back to the front: once the dialogs of an export started here are closed, the export it wrote
 * shows.
 */
function useDataRead(): {
  readonly read: DataRead | undefined;
  readonly failed: boolean;
  readonly retry: () => void;
} {
  const [read, setRead] = useState<DataRead | undefined>(undefined);
  const [failed, setFailed] = useState(false);
  const retry = useCallback(() => {
    askForData().then(
      (answered) => {
        setRead(answered);
        setFailed(false);
      },
      () => setFailed(true),
    );
  }, []);
  useEffect(() => {
    retry();
    window.addEventListener("focus", retry);
    return () => window.removeEventListener("focus", retry);
  }, [retry]);
  return { read, failed, retry };
}

/** The rows of the pane once read, each button doing what the item of its name does. */
function DataRows({ read }: { readonly read: DataRead }): ReactElement {
  const { t } = useTranslation();
  const asked = useAsked();
  const [failure, setFailure] = useState<string | undefined>(undefined);
  const ask = (request: () => Promise<unknown>) => () => {
    void asked(request).then(setFailure);
  };
  const lastExport =
    read.lastExport === null
      ? t("settings.data.noExport")
      : t("settings.data.lastExportShown", {
          day: read.lastExport.dayShown,
          file: read.lastExport.fileName,
        });
  return (
    <>
      <SettingsGroup>
        <SettingsRow name={t("settings.data.folder")} said={read.folder}>
          <Button size={ButtonSize.Small} onClick={ask(desktopApi.showDataFolder)}>
            {t("settings.data.showInFinder")}
          </Button>
        </SettingsRow>
      </SettingsGroup>
      <SettingsGroup>
        <SettingsRow name={t("settings.data.lastExport")} said={lastExport}>
          <Button size={ButtonSize.Small} onClick={ask(desktopApi.startExport)}>
            {t("settings.data.export")}
          </Button>
        </SettingsRow>
        <SettingsRow name={t("settings.data.import")} said={t("settings.data.importSaid")}>
          <Button size={ButtonSize.Small} onClick={ask(desktopApi.startImport)}>
            {t("settings.data.importButton")}
          </Button>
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

/** The pane Données: the folder of the data, the last export with Exporter…, and Importer…. */
export function DataPane(): ReactElement {
  const { t } = useTranslation();
  const { read, failed, retry } = useDataRead();
  return (
    <SettingsPane>
      {failed ? <ListingFailure message={t("settings.data.loadFailed")} onRetry={retry} /> : null}
      {!failed && read !== undefined ? <DataRows read={read} /> : null}
    </SettingsPane>
  );
}
