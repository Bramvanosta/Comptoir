import { type ReactElement, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { Appearance, AppearanceSetting } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { Reading, SettingsGroup, SettingsPane, SettingsRow, useAsked } from "./settings-parts.tsx";

const askForAppearance = (): Promise<AppearanceSetting> => desktopApi.readAppearance();

/** The appearances, in the order of the pane. */
const APPEARANCES = ["automatic", "light", "dark"] as const satisfies readonly Appearance[];

/**
 * The window as each appearance draws it, a thumbnail: the plum sidebar, then the page and two
 * lines of it, in the light of the tokens, in their dark, or half and half for Automatique.
 */
function Thumbnail({ appearance }: { readonly appearance: Appearance }): ReactElement {
  const page =
    appearance === "automatic" ? (
      <>
        <span className="settings-look-half" data-theme="light" />
        <span className="settings-look-half" data-theme="dark" />
      </>
    ) : null;
  const theme = appearance === "dark" ? "dark" : "light";
  return (
    <span className="settings-look-shot" aria-hidden="true">
      <span className="settings-look-side" data-theme="light" />
      <span className="settings-look-page" data-theme={theme} data-appearance={appearance}>
        {page}
        <span className="settings-look-line" />
        <span className="settings-look-line" />
      </span>
    </span>
  );
}

/** Automatique, Clair and Sombre, each with its thumbnail, applied as soon as chosen. */
function AppearanceChoice({ read }: { readonly read: AppearanceSetting }): ReactElement {
  const { t } = useTranslation();
  const nameId = useId();
  const asked = useAsked();
  const [chosen, setChosen] = useState(read.chosen);
  const [failure, setFailure] = useState<string | undefined>(undefined);

  async function choose(appearance: Appearance): Promise<void> {
    setChosen(appearance);
    setFailure(await asked(() => desktopApi.chooseAppearance(appearance)));
  }

  if (!read.choosable) {
    return (
      <SettingsGroup>
        <SettingsRow
          name={t("settings.general.appearance")}
          said={t("settings.general.notChoosable")}
        />
      </SettingsGroup>
    );
  }
  return (
    <>
      <SettingsGroup>
        <SettingsRow name={t("settings.general.appearance")} nameId={nameId}>
          <div role="radiogroup" aria-labelledby={nameId} className="settings-looks">
            {APPEARANCES.map((appearance) => (
              <label key={appearance} className="settings-look">
                <input
                  type="radio"
                  name="appearance"
                  value={appearance}
                  checked={appearance === chosen}
                  className="settings-look-input"
                  onChange={() => void choose(appearance)}
                />
                <Thumbnail appearance={appearance} />
                <span className="settings-look-name">
                  {t(`settings.general.appearances.${appearance}`)}
                </span>
              </label>
            ))}
          </div>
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

/** The pane Général: the appearance of the window, where this Mac lets it be chosen. */
export function GeneralPane(): ReactElement {
  const { t } = useTranslation();
  return (
    <SettingsPane>
      <Reading ask={askForAppearance} failure={t("settings.general.loadFailed")}>
        {(read) => <AppearanceChoice read={read} />}
      </Reading>
    </SettingsPane>
  );
}
