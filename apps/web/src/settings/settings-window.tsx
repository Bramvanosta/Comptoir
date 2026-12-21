import {
  BotIcon,
  DatabaseIcon,
  OverlayLayer,
  RefreshIcon,
  SettingsIcon,
  StoreIcon,
  type Tab,
  TabList,
  TabLook,
  TabPanel,
  Tabs,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { AssistantPane } from "./assistant-settings.tsx";
import { DataPane } from "./data-pane.tsx";
import { GeneralPane } from "./general-pane.tsx";
import { UpdatesPane } from "./updates-pane.tsx";
import { VenuePane } from "./venue-pane.tsx";
import "./settings.css";

/** The panes of the window, in the order of its toolbar. */
const Pane = {
  General: "general",
  Venue: "venue",
  Data: "data",
  Assistant: "assistant",
  Updates: "updates",
} as const;
type Pane = (typeof Pane)[keyof typeof Pane];

const isPane = (value: unknown): value is Pane =>
  Object.values(Pane).some((pane) => pane === value);

/**
 * The parameter of the address that names the pane the window opens on (`SETTINGS_PANE_PARAMETER`
 * of `src-tauri/src/desktop.rs`): `?onglet=venue`.
 */
const PANE_PARAMETER = "onglet";

/**
 * The event the window gets when the main window asks it, open, to show a pane
 * (`SETTINGS_PANE_EVENT` of `src-tauri/src/desktop.rs`): its `detail` is the pane.
 */
export const SETTINGS_PANE_EVENT = "comptoir:settings-pane";

/** The pane the address names, else Général. */
function paneOfTheAddress(): Pane {
  const asked = new URLSearchParams(window.location.search).get(PANE_PARAMETER);
  return isPane(asked) ? asked : Pane.General;
}

/** The pane shown: the one the address names, then each one the main window asks for. */
function usePaneShown(): [Pane, (pane: Pane) => void] {
  const [shown, setShown] = useState<Pane>(paneOfTheAddress);
  useEffect(() => {
    const show = (event: Event): void => {
      if (event instanceof CustomEvent && isPane(event.detail)) {
        setShown(event.detail);
      }
    };
    window.addEventListener(SETTINGS_PANE_EVENT, show);
    return () => window.removeEventListener(SETTINGS_PANE_EVENT, show);
  }, []);
  return [shown, setShown];
}

// What starts a drag of the window: its toolbar, on its empty parts and its title.
const DRAG_REGION = { "data-tauri-drag-region": "" } as const;

/**
 * The window Réglages, a window of its own that the shell opens on "Réglages" (⌘,): its panes as
 * the tabs of its toolbar, the name of the one shown as the title of the window, Général first,
 * or the one the main window asked for. Général holds the appearance, Établissement the settings of
 * the venue (acceptance of 0.3.0-rc.2, CPT-35), Données the folder of the data, the export and the import,
 * Assistant the entry of the local MCP server and the reading by AI of IA1, Mises à jour the
 * version, the last check of the feed and "Rechercher automatiquement".
 */
export function SettingsWindow(): ReactElement {
  const { t } = useTranslation();
  const [shown, setShown] = usePaneShown();
  const panes: readonly (Tab & { readonly value: Pane })[] = [
    { value: Pane.General, label: t("settings.general.tab"), icon: SettingsIcon },
    { value: Pane.Venue, label: t("settings.venue.tab"), icon: StoreIcon },
    { value: Pane.Data, label: t("settings.data.tab"), icon: DatabaseIcon },
    { value: Pane.Assistant, label: t("settings.assistant.tab"), icon: BotIcon },
    { value: Pane.Updates, label: t("settings.updates.tab"), icon: RefreshIcon },
  ];
  const title = panes.find((pane) => pane.value === shown)?.label;
  return (
    <main className="settings-window">
      <OverlayLayer>
        <Tabs
          value={shown}
          onValueChange={(value) => {
            const chosen = panes.find((pane) => pane.value === value);
            if (chosen !== undefined) {
              setShown(chosen.value);
            }
          }}
        >
          <header className="settings-toolbar" {...DRAG_REGION}>
            <h1 className="settings-title" {...DRAG_REGION}>
              {title}
            </h1>
            <TabList label={t("settings.panes")} tabs={panes} look={TabLook.Toolbar} />
          </header>
          <TabPanel value={Pane.General}>
            <GeneralPane />
          </TabPanel>
          <TabPanel value={Pane.Venue}>
            <VenuePane />
          </TabPanel>
          <TabPanel value={Pane.Data}>
            <DataPane />
          </TabPanel>
          <TabPanel value={Pane.Assistant}>
            <AssistantPane />
          </TabPanel>
          <TabPanel value={Pane.Updates}>
            <UpdatesPane />
          </TabPanel>
        </Tabs>
      </OverlayLayer>
    </main>
  );
}
