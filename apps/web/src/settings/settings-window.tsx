import {
  BotIcon,
  DatabaseIcon,
  RefreshIcon,
  SettingsIcon,
  type Tab,
  TabList,
  TabLook,
  TabPanel,
  Tabs,
} from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { AssistantPane } from "./assistant-settings.tsx";
import { DataPane } from "./data-pane.tsx";
import { GeneralPane } from "./general-pane.tsx";
import { UpdatesPane } from "./updates-pane.tsx";
import "./settings.css";

/** The panes of the window, in the order of its toolbar. */
const Pane = {
  General: "general",
  Data: "data",
  Assistant: "assistant",
  Updates: "updates",
} as const;
type Pane = (typeof Pane)[keyof typeof Pane];

// What starts a drag of the window: its toolbar, on its empty parts and its title.
const DRAG_REGION = { "data-tauri-drag-region": "" } as const;

/**
 * The window Réglages, a window of its own that the shell opens on "Réglages…" (⌘,): its panes as
 * the tabs of its toolbar, the name of the one shown as the title of the window, Général first.
 * Général holds the appearance, Données the folder of the data, the export and the import,
 * Assistant the entry of the local MCP server and the reading by AI of IA1, Mises à jour the
 * version, the last check of the feed and "Rechercher automatiquement".
 */
export function SettingsWindow(): ReactElement {
  const { t } = useTranslation();
  const [shown, setShown] = useState<Pane>(Pane.General);
  const panes: readonly (Tab & { readonly value: Pane })[] = [
    { value: Pane.General, label: t("settings.general.tab"), icon: SettingsIcon },
    { value: Pane.Data, label: t("settings.data.tab"), icon: DatabaseIcon },
    { value: Pane.Assistant, label: t("settings.assistant.tab"), icon: BotIcon },
    { value: Pane.Updates, label: t("settings.updates.tab"), icon: RefreshIcon },
  ];
  const title = panes.find((pane) => pane.value === shown)?.label;
  return (
    <main className="settings-window">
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
    </main>
  );
}
