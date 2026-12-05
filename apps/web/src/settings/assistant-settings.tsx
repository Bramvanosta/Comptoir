import { Button, ButtonSize, ButtonType, ButtonVariant, Field, FieldType } from "@comptoir/ui";
import { type ReactElement, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { AssistantSettings, ErrorDto } from "../api/bindings.ts";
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

/** The page where a key of Anthropic is made, which the field's hint links to. */
const KEYS_PAGE = "https://console.anthropic.com/settings/keys";

/** The last change an assistant made, as the journal writes it: its name, its day and its time. */
type LastChange = { readonly name: string; readonly day: string; readonly time: string };

/**
 * The assistant that acted last, the first of the actors of the journal, the latest to act first,
 * that is an assistant, and its latest change, the first of its page; none before an assistant
 * has changed anything.
 */
const askForLastChange = async (): Promise<LastChange | null> => {
  const { actors } = await desktopApi.listActors();
  const assistant = actors.find(({ actor }) => actor.kind === "assistant")?.actor;
  if (assistant?.kind !== "assistant") {
    return null;
  }
  const page = await desktopApi.listChanges({ actor: assistant.key });
  const day = page.days[0];
  const change = day?.changes[0];
  return day === undefined || change === undefined
    ? null
    : { name: assistant.nameShown, day: day.headingShown, time: change.time };
};

const askForEntry = (): Promise<string> => desktopApi.readAssistantEntry();

const askForSettings = (): Promise<AssistantSettings> => desktopApi.readAssistantSettings();

/** Why a key typed was not kept, in the pane's words: the kind the core answered, read. */
function useRefusalOf(): (error: ErrorDto) => string {
  const { t } = useTranslation();
  return (error) => {
    switch (error.kind) {
      case "invalid_input":
        if (error.data.reason === "empty") {
          return t("settings.assistant.keyEmpty");
        }
        return error.data.reason === "too_long"
          ? t("settings.assistant.keyTooLong")
          : t("settings.assistant.keyNotOneWord");
      case "key_refused":
        return t("settings.assistant.keyRefused");
      case "provider_unreachable":
        return t("settings.assistant.providerUnreachable");
      default:
        return error.message;
    }
  };
}

/** The assistant that acted last and when, or that none has changed anything yet. */
function LastAssistantChange({ last }: { readonly last: LastChange | null }): ReactElement {
  const { t } = useTranslation();
  return (
    <SettingsGroup>
      {last === null ? (
        <SettingsRow
          name={t("settings.assistant.noAssistant")}
          said={t("settings.assistant.noChange")}
        />
      ) : (
        <SettingsRow
          name={last.name}
          said={t("settings.assistant.lastChange", { day: last.day, time: last.time })}
        />
      )}
    </SettingsGroup>
  );
}

/** The entry to paste into an assistant, and the button that puts it on the pasteboard. */
function AssistantEntry({ entry }: { readonly entry: string }): ReactElement {
  const { t } = useTranslation();
  const asked = useAsked();
  const [copied, setCopied] = useState(false);
  const [failure, setFailure] = useState<string | undefined>(undefined);

  async function copy(): Promise<void> {
    const failed = await asked(desktopApi.copyAssistantEntry);
    setCopied(failed === undefined);
    setFailure(failed);
  }

  return (
    <SettingsSection
      label={t("settings.assistant.connect")}
      end={
        <Button size={ButtonSize.Small} onClick={() => void copy()}>
          {t("settings.assistant.copy")}
        </Button>
      }
    >
      <pre className="settings-entry">{entry}</pre>
      <p role="status" className="settings-hint">
        {copied ? t("settings.assistant.copied") : t("settings.assistant.entryWhere")}
      </p>
      {failure === undefined ? null : (
        <p role="alert" className="settings-failure">
          {failure}
        </p>
      )}
    </SettingsSection>
  );
}

/** The switch of the reading by AI, named by the row it sits on. */
function ReadingSwitch({
  isOn,
  isBusy,
  onToggle,
}: {
  readonly isOn: boolean;
  readonly isBusy: boolean;
  readonly onToggle: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const nameId = useId();
  return (
    <SettingsRow name={t("settings.assistant.reading")} nameId={nameId}>
      <button
        type="button"
        role="switch"
        aria-checked={isOn}
        aria-labelledby={nameId}
        aria-busy={isBusy}
        className="settings-switch"
        onClick={isBusy ? undefined : onToggle}
      />
    </SettingsRow>
  );
}

/** The field of the key and its button, the focus brought to the field when it shows. */
function KeyField({
  onSaved,
}: {
  readonly onSaved: (settings: AssistantSettings) => void;
}): ReactElement {
  const { t } = useTranslation();
  const refusalOf = useRefusalOf();
  const field = useRef<HTMLElement>(null);
  const [typed, setTyped] = useState("");
  const [error, setError] = useState<string | undefined>(undefined);
  const [isSaving, setIsSaving] = useState(false);
  useEffect(() => field.current?.focus(), []);

  async function save(): Promise<void> {
    setIsSaving(true);
    const answer = await sent(() => answerOrError(desktopApi.saveAssistantKey(typed)));
    setIsSaving(false);
    if ("data" in answer) {
      onSaved(answer.data);
      return;
    }
    setError("failure" in answer ? refusalOf(answer.failure) : t("settings.notAnswered"));
    field.current?.focus();
  }

  return (
    <form
      className="settings-key"
      onSubmit={(event) => {
        event.preventDefault();
        void save();
      }}
    >
      <div className="settings-key-row">
        <Field
          ref={field}
          label={t("settings.assistant.key")}
          type={FieldType.Password}
          autoComplete="off"
          value={typed}
          onValueChange={(value) => {
            setTyped(value);
            setError(undefined);
          }}
          required
          {...(error === undefined ? {} : { error })}
        />
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSaving ? t("settings.assistant.checking") : undefined}
        >
          {t("settings.assistant.save")}
        </Button>
      </div>
      <p className="settings-hint">
        {t("settings.assistant.keptWhere")}{" "}
        <a href={KEYS_PAGE} target="_blank" rel="noreferrer">
          {t("settings.assistant.makeAKey")}
        </a>
      </p>
    </form>
  );
}

/**
 * The reading by AI of IA1 once its settings are read: the switch, the key kept with what replaces
 * it and what removes it, the field of a key while one is asked, and what leaves the Mac. Turning
 * the switch on asks for a key; turning it off removes the key kept.
 */
function ReadingByAi({ read }: { readonly read: AssistantSettings }): ReactElement {
  const { t } = useTranslation();
  const [settings, setSettings] = useState(read);
  const [isAsking, setIsAsking] = useState(false);
  const [isRemoving, setIsRemoving] = useState(false);
  const [failure, setFailure] = useState<string | undefined>(undefined);

  async function remove(): Promise<void> {
    setIsRemoving(true);
    setFailure(undefined);
    const answer = await sent(() => answerOrError(desktopApi.removeAssistantKey()));
    setIsRemoving(false);
    if ("data" in answer) {
      setSettings(answer.data);
      setIsAsking(false);
      return;
    }
    setFailure("failure" in answer ? answer.failure.message : t("settings.notAnswered"));
  }

  function toggle(): void {
    if (settings.on) {
      void remove();
    } else {
      setIsAsking(!isAsking);
    }
  }

  return (
    <SettingsSection label={t("settings.assistant.inComptoir")}>
      <SettingsGroup>
        <ReadingSwitch isOn={settings.on || isAsking} isBusy={isRemoving} onToggle={toggle} />
        {settings.keyEnding === null ? null : (
          <SettingsRow
            name={t("settings.assistant.key")}
            said={t("settings.assistant.keptEnding", { ending: settings.keyEnding })}
          >
            <Button size={ButtonSize.Small} onClick={() => setIsAsking(true)}>
              {t("settings.assistant.replace")}
            </Button>
            <Button
              size={ButtonSize.Small}
              busy={isRemoving ? t("settings.assistant.removing") : undefined}
              onClick={() => void remove()}
            >
              {t("settings.assistant.remove")}
            </Button>
          </SettingsRow>
        )}
        {isAsking ? (
          <div className="settings-row">
            <KeyField
              onSaved={(saved) => {
                setSettings(saved);
                setIsAsking(false);
              }}
            />
          </div>
        ) : null}
      </SettingsGroup>
      {failure === undefined ? null : (
        <p role="alert" className="settings-failure">
          {failure}
        </p>
      )}
      <p className="settings-hint">{t("settings.assistant.leaves")}</p>
    </SettingsSection>
  );
}

/**
 * The pane Assistant: the last change an assistant made, read from the journal; the entry to
 * paste into an assistant, with Copier; then the reading by AI of IA1, moved here from the page
 * Réglages of the main window.
 */
export function AssistantPane(): ReactElement {
  const { t } = useTranslation();
  const failure = t("settings.assistant.loadFailed");
  return (
    <SettingsPane>
      <Reading ask={askForLastChange} failure={failure}>
        {(last) => <LastAssistantChange last={last} />}
      </Reading>
      <Reading ask={askForEntry} failure={failure}>
        {(entry) => <AssistantEntry entry={entry} />}
      </Reading>
      <Reading ask={askForSettings} failure={failure}>
        {(read) => <ReadingByAi read={read} />}
      </Reading>
    </SettingsPane>
  );
}
