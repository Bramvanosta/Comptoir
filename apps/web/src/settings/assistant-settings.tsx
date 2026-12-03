import {
  Button,
  ButtonType,
  ButtonVariant,
  CheckIcon,
  Field,
  FieldType,
  Panel,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { AssistantSettings, ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { ListingStatus, useListing } from "../listing/listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";

/** The settings as the core answered them, asked once per mounting. */
const askForSettings = (): Promise<AssistantSettings> => desktopApi.readAssistantSettings();

/** The page where a key of Anthropic is made, which the field's hint links to. */
const KEYS_PAGE = "https://console.anthropic.com/settings/keys";

/** Why a key typed was not kept, in the screen's words: the kind the core answered, read. */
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

/** The switch of the reading of a photo, named by the line it sits on. */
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
    <div className="settings-row">
      <div className="settings-said">
        <strong id={nameId}>{t("settings.assistant.reading")}</strong>
        <span className="settings-kind">
          {isOn ? t("settings.assistant.onSaid") : t("settings.assistant.offSaid")}
        </span>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={isOn}
        aria-labelledby={nameId}
        aria-busy={isBusy}
        className="settings-switch"
        onClick={isBusy ? undefined : onToggle}
      >
        <span className="settings-switch-knob" aria-hidden="true" />
        <span aria-hidden="true">
          {isOn ? t("settings.assistant.on") : t("settings.assistant.off")}
        </span>
      </button>
    </div>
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
    setError("failure" in answer ? refusalOf(answer.failure) : t("settings.assistant.notAnswered"));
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
      <p className="settings-foot">
        {t("settings.assistant.keptWhere")}{" "}
        <a href={KEYS_PAGE} target="_blank" rel="noreferrer">
          {t("settings.assistant.makeAKey")}
        </a>
      </p>
    </form>
  );
}

/** The key kept, said by its ending, with what replaces it and what removes it. */
function KeptKey({
  ending,
  onReplace,
  onRemove,
  isRemoving,
}: {
  readonly ending: string;
  readonly onReplace: () => void;
  readonly onRemove: () => void;
  readonly isRemoving: boolean;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="settings-row">
      <div className="settings-said">
        <span className="settings-kept">
          <CheckIcon />
          {t("settings.assistant.kept")}
        </span>
        <span className="settings-kind">{t("settings.assistant.keptEnding", { ending })}</span>
      </div>
      <span className="settings-tools">
        <Button variant={ButtonVariant.Secondary} onClick={onReplace}>
          {t("settings.assistant.replace")}
        </Button>
        <Button
          variant={ButtonVariant.Danger}
          busy={isRemoving ? t("settings.assistant.removing") : undefined}
          onClick={onRemove}
        >
          {t("settings.assistant.remove")}
        </Button>
      </span>
    </div>
  );
}

/** The tab Assistant once the settings are read. */
function AssistantOfSettings({ read }: { readonly read: AssistantSettings }): ReactElement {
  const { t } = useTranslation();
  const [settings, setSettings] = useState(read);
  const [isAsking, setIsAsking] = useState(false);
  const [isRemoving, setIsRemoving] = useState(false);
  const [failure, setFailure] = useState<string | undefined>(undefined);
  const isOn = settings.on || isAsking;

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
    setFailure("failure" in answer ? answer.failure.message : t("settings.assistant.notAnswered"));
  }

  function toggle(): void {
    if (settings.on) {
      void remove();
    } else {
      setIsAsking(!isAsking);
    }
  }

  return (
    <Panel title={t("settings.assistant.panel")}>
      <div className="settings-body">
        <ReadingSwitch isOn={isOn} isBusy={isRemoving} onToggle={toggle} />
        {settings.keyEnding === null ? null : (
          <KeptKey
            ending={settings.keyEnding}
            onReplace={() => setIsAsking(true)}
            onRemove={() => void remove()}
            isRemoving={isRemoving}
          />
        )}
        {isAsking ? (
          <KeyField
            onSaved={(saved) => {
              setSettings(saved);
              setIsAsking(false);
            }}
          />
        ) : null}
        {failure === undefined ? null : <p role="alert">{failure}</p>}
        <p className="settings-leaves">
          <strong>{t("settings.assistant.leavesTitle")}</strong>
          {t("settings.assistant.leaves")}
        </p>
      </div>
    </Panel>
  );
}

/** The tab Assistant of the Réglages: the reading of a photo, turned on with a key of Anthropic. */
export function AssistantSettingsTab({ onRetry }: { readonly onRetry: () => void }): ReactElement {
  const { t } = useTranslation();
  const settings = useListing(askForSettings);
  if (settings.status === ListingStatus.Listed) {
    return <AssistantOfSettings read={settings.listed} />;
  }
  return settings.status === ListingStatus.Failed ? (
    <ListingFailure message={t("settings.assistant.loadFailed")} onRetry={onRetry} />
  ) : (
    <></>
  );
}
