import { TabList, TabPanel, Tabs } from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { AssistantSettingsTab } from "./assistant-settings.tsx";
import "./settings.css";

/** The one tab of the Réglages for now. */
const ASSISTANT_TAB = "assistant";

/**
 * The screen Réglages, the settings of this station: its tab Assistant turns the reading of a
 * photo on with a key of Anthropic, kept in the Keychain of this Mac.
 */
export function SettingsScreen(): ReactElement {
  const { t } = useTranslation();
  // Each try mounts the tab again, which asks the core again.
  const [tries, setTries] = useState(0);
  return (
    <div className="settings">
      <ScreenToolbar title={t("settings.title")} subtitle={t("settings.subtitle")} />
      <Tabs defaultValue={ASSISTANT_TAB}>
        <TabList
          label={t("settings.tabs")}
          tabs={[{ value: ASSISTANT_TAB, label: t("settings.assistant.tab") }]}
        />
        <TabPanel value={ASSISTANT_TAB}>
          <AssistantSettingsTab key={tries} onRetry={() => setTries((count) => count + 1)} />
        </TabPanel>
      </Tabs>
    </div>
  );
}
