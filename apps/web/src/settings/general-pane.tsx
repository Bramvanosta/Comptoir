import { Field, FieldType } from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  Appearance,
  AppearanceSetting,
  CountedParts,
  OldPriceSetting,
  StationPreferences,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import {
  Reading,
  SettingsGroup,
  SettingsPane,
  SettingsRow,
  SettingsSection,
  useAsked,
} from "./settings-parts.tsx";

const askForAppearance = (): Promise<AppearanceSetting> => desktopApi.readAppearance();
const askForOldPrice = (): Promise<OldPriceSetting> => desktopApi.readOldPriceSetting();
const askForPreferences = (): Promise<StationPreferences> => desktopApi.readStationPreferences();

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

/**
 * The number of days after which a price is old (mockup Prix-ancien-reglage), typed and kept once
 * the field is left or Return is pressed; a number the core refuses is said beside the field.
 */
function OldPriceDays({ read }: { readonly read: OldPriceSetting }): ReactElement {
  const { t } = useTranslation();
  const [kept, setKept] = useState(String(read.days));
  const [typed, setTyped] = useState(kept);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const isSending = useRef(false);

  async function keep(): Promise<void> {
    if (typed === kept || isSending.current) {
      return;
    }
    isSending.current = true;
    const answer = await sent(() => answerOrError(desktopApi.setOldPriceAfter(typed)));
    isSending.current = false;
    if ("data" in answer) {
      const days = String(answer.data.days);
      setKept(days);
      setTyped(days);
      setRefusal(undefined);
    } else {
      setRefusal(
        "failure" in answer && answer.failure.kind === "invalid_input"
          ? t("settings.general.oldPriceRefused")
          : t("settings.notAnswered"),
      );
    }
  }

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    void keep();
  }

  return (
    <SettingsGroup>
      <SettingsRow name={t("settings.general.oldPrice")} said={t("settings.general.oldPriceHint")}>
        <form className="settings-days" noValidate onSubmit={submit}>
          <Field
            label={t("settings.general.oldPriceDays")}
            isLabelHidden
            type={FieldType.Decimal}
            value={typed}
            onValueChange={setTyped}
            onBlur={() => void keep()}
            after={t("settings.general.oldPriceAfter")}
            {...(refusal === undefined ? {} : { error: refusal })}
          />
        </form>
      </SettingsRow>
    </SettingsGroup>
  );
}

/** The parts a cost may leave out, in the order of the breakdown of a cost. */
const PARTS = ["labour", "energy", "workshop"] as const satisfies readonly (keyof CountedParts)[];

/** A part a cost may leave out. */
type Part = (typeof PARTS)[number];

/** One part counted or not, a switch whose name labels it. */
function PartSwitch({
  part,
  isCounted,
  onToggle,
}: {
  readonly part: Part;
  readonly isCounted: boolean;
  readonly onToggle: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const nameId = useId();
  return (
    <SettingsRow
      name={t(`settings.general.counted.${part}`)}
      nameId={nameId}
      said={t(`settings.general.counted.${part}Said`)}
    >
      <button
        type="button"
        role="switch"
        aria-checked={isCounted}
        aria-labelledby={nameId}
        className="settings-switch"
        onClick={onToggle}
      />
    </SettingsRow>
  );
}

/**
 * What the costs, the margins and their rates count beside the material, always counted (Q-405,
 * Q-1006, decided on 2026-12-16): the labour, the energy and the share of the workshop, each a
 * switch, kept for the station and applied at once to the main window, which the shell tells. A
 * choice the shell could not keep puts its switch back and says why.
 */
function CountedPartsChoice({ read }: { readonly read: StationPreferences }): ReactElement {
  const { t } = useTranslation();
  const asked = useAsked();
  const [counted, setCounted] = useState<CountedParts>(read.countedParts);
  const [failure, setFailure] = useState<string | undefined>(undefined);

  async function toggle(part: Part): Promise<void> {
    const chosen = { ...counted, [part]: !counted[part] };
    setCounted(chosen);
    const refused = await asked(() => desktopApi.chooseCountedParts(chosen));
    if (refused !== undefined) {
      setCounted((shown) => ({ ...shown, [part]: counted[part] }));
    }
    setFailure(refused);
  }

  return (
    <SettingsSection label={t("settings.general.counted.title")}>
      <SettingsGroup>
        <SettingsRow
          name={t("settings.general.counted.material")}
          said={t("settings.general.counted.materialSaid")}
        />
        {PARTS.map((part) => (
          <PartSwitch
            key={part}
            part={part}
            isCounted={counted[part]}
            onToggle={() => void toggle(part)}
          />
        ))}
      </SettingsGroup>
      {failure === undefined ? null : (
        <p role="alert" className="settings-failure">
          {failure}
        </p>
      )}
    </SettingsSection>
  );
}

/**
 * The pane Général: the appearance of the window, where this Mac lets it be chosen, the number of
 * days after which a price is old, then the parts the costs count.
 */
export function GeneralPane(): ReactElement {
  const { t } = useTranslation();
  return (
    <SettingsPane>
      <Reading ask={askForAppearance} failure={t("settings.general.loadFailed")}>
        {(read) => <AppearanceChoice read={read} />}
      </Reading>
      <Reading ask={askForOldPrice} failure={t("settings.general.oldPriceLoadFailed")}>
        {(read) => <OldPriceDays read={read} />}
      </Reading>
      <Reading ask={askForPreferences} failure={t("settings.general.counted.loadFailed")}>
        {(read) => <CountedPartsChoice read={read} />}
      </Reading>
    </SettingsPane>
  );
}
