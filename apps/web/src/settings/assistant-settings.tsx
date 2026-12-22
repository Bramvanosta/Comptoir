import {
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  ChevronDownIcon,
  ChevronRightIcon,
  Field,
  FieldType,
  IconButton,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  AssistantSettings,
  ErrorDto,
  JournalActor,
  ReadingsOfTheMonth,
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

/** An assistant as the journal names it: the name its client declared and the name screens say. */
type AssistantNamed = { readonly declared: string; readonly shown: string };

/**
 * Each assistant of the journal once, by the name its client declared, the latest to act first:
 * an assistant acting on two stations is one name to give.
 */
const askForAssistants = async (): Promise<readonly AssistantNamed[]> => {
  const { actors } = await desktopApi.listActors();
  const named = new Map<string, AssistantNamed>();
  for (const { actor } of actors) {
    if (isAnAssistant(actor) && !named.has(actor.name)) {
      named.set(actor.name, { declared: actor.name, shown: actor.nameShown });
    }
  }
  return [...named.values()];
};

const isAnAssistant = (
  actor: JournalActor,
): actor is Extract<JournalActor, { kind: "assistant" }> => actor.kind === "assistant";

const askForEntry = (): Promise<string> => desktopApi.readAssistantEntry();

/** The settings of the reading by AI, and its spending of the month and of the twelve months. */
type ReadingRead = {
  readonly settings: AssistantSettings;
  readonly readings: ReadingsOfTheMonth;
};

const askForSettings = async (): Promise<ReadingRead> => {
  const [settings, readings] = await Promise.all([
    desktopApi.readAssistantSettings(),
    desktopApi.readReadingsOfTheMonth(),
  ]);
  return { settings, readings };
};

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

/**
 * The name of one assistant, typed in its field and given when the field is left or Entrée is
 * pressed; an empty field gives back its name by default, which the field then shows.
 */
function AssistantNameRow({ assistant }: { readonly assistant: AssistantNamed }): ReactElement {
  const { t } = useTranslation();
  const asked = useAsked();
  const [shown, setShown] = useState(assistant.shown);
  const [typed, setTyped] = useState(assistant.shown);
  const [failure, setFailure] = useState<string | undefined>(undefined);

  async function give(): Promise<void> {
    if (typed === shown) {
      return;
    }
    const failed = await asked(() => desktopApi.nameAssistant(assistant.declared, typed));
    setFailure(failed);
    if (failed !== undefined) {
      return;
    }
    const read = await askForAssistants().catch(() => []);
    const now = read.find(({ declared }) => declared === assistant.declared)?.shown ?? typed;
    setShown(now);
    setTyped(now);
  }

  return (
    <SettingsRow
      name={shown}
      said={t("settings.assistant.declared", { declared: assistant.declared })}
    >
      <form
        className="settings-name"
        onSubmit={(event) => {
          event.preventDefault();
          void give();
        }}
      >
        <Field
          label={t("settings.assistant.nameOf", { declared: assistant.declared })}
          isLabelHidden
          value={typed}
          onValueChange={setTyped}
          onBlur={() => void give()}
          {...(failure === undefined ? {} : { error: failure })}
        />
      </form>
    </SettingsRow>
  );
}

/** The names of the assistants of the journal, none before an assistant has changed anything. */
function AssistantNames({
  assistants,
}: {
  readonly assistants: readonly AssistantNamed[];
}): ReactElement | null {
  const { t } = useTranslation();
  if (assistants.length === 0) {
    return null;
  }
  return (
    <SettingsSection label={t("settings.assistant.names")}>
      <SettingsGroup>
        {assistants.map((assistant) => (
          <AssistantNameRow key={assistant.declared} assistant={assistant} />
        ))}
      </SettingsGroup>
      <p className="settings-hint">{t("settings.assistant.namesHint")}</p>
    </SettingsSection>
  );
}

/**
 * The entry to paste into another assistant's configuration, and the button that puts it on the
 * pasteboard.
 */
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
    <div className="settings-other-entry">
      <div className="settings-section-head">
        <p role="status" className="settings-hint">
          {copied ? t("settings.assistant.copied") : t("settings.assistant.entryWhere")}
        </p>
        <Button size={ButtonSize.Small} onClick={() => void copy()}>
          {t("settings.assistant.copy")}
        </Button>
      </div>
      <pre className="settings-entry">{entry}</pre>
      {failure === undefined ? null : (
        <p role="alert" className="settings-failure">
          {failure}
        </p>
      )}
    </div>
  );
}

/**
 * Brancher un assistant: "Installer dans Claude", which hands the Desktop Extension of the local
 * MCP server to Claude, whose own screen then installs it; under "Autre assistant", closed until
 * asked, the entry another assistant is given.
 */
function ConnectAssistant({ entry }: { readonly entry: string }): ReactElement {
  const { t } = useTranslation();
  const asked = useAsked();
  const [isOpened, setIsOpened] = useState(false);
  const [hasFailed, setHasFailed] = useState(false);
  const [isOtherShown, setIsOtherShown] = useState(false);
  const otherId = useId();

  async function install(): Promise<void> {
    const failed = await asked(desktopApi.installInClaude);
    setIsOpened(failed === undefined);
    setHasFailed(failed !== undefined);
  }

  return (
    <SettingsSection
      label={t("settings.assistant.connect")}
      end={
        <Button size={ButtonSize.Small} onClick={() => void install()}>
          {t("settings.assistant.install")}
        </Button>
      }
    >
      <p role="status" className="settings-hint">
        {isOpened ? t("settings.assistant.installOpened") : t("settings.assistant.installSaid")}
      </p>
      {hasFailed ? (
        <p role="alert" className="settings-failure">
          {t("settings.assistant.installFailed")}
        </p>
      ) : null}
      <button
        type="button"
        className="settings-other"
        aria-expanded={isOtherShown}
        aria-controls={otherId}
        onClick={() => setIsOtherShown(!isOtherShown)}
      >
        {t("settings.assistant.other")}
      </button>
      <div id={otherId} hidden={!isOtherShown}>
        <AssistantEntry entry={entry} />
      </div>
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

/** The height of the bars, from the baseline, on a bar of 100 as the core draws them. */
const BAR_OF_A_HUNDRED = 100;
/** How far a bar is drawn under the baseline, out of sight, so that its foot stays square. */
const UNDER_THE_BASELINE = 10;

/** The bar of a month, drawn to the height the core gives on a bar of 100. */
function MonthBar({ drawn }: { readonly drawn: string }): ReactElement {
  const top = BAR_OF_A_HUNDRED - Number(drawn);
  return (
    <svg
      className="settings-month-drawn"
      viewBox={`0 0 18 ${BAR_OF_A_HUNDRED}`}
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <rect x={0} y={top} width={18} height={Number(drawn) + UNDER_THE_BASELINE} rx={4} ry={6.25} />
    </svg>
  );
}

/**
 * The twelve months as bars, the month of today last, in raspberry with its amount over it; each
 * other month says its amount and its readings on hover. A month without a reading keeps a stroke
 * on the baseline. Under them, their total.
 */
function SpendingMonths({ readings }: { readonly readings: ReadingsOfTheMonth }): ReactElement {
  const { t } = useTranslation();
  const last = readings.months.length - 1;
  return (
    <div className="settings-spending-months">
      <ol className="settings-months" aria-label={t("settings.assistant.months")}>
        {readings.months.map((month, index) => {
          const isToday = index === last;
          return (
            <li
              key={month.monthShown}
              className={isToday ? "settings-month is-current" : "settings-month"}
            >
              <div className="settings-month-bar" aria-hidden="true">
                {isToday && month.costShown !== null ? (
                  <span className="settings-month-cost">{month.costShown}</span>
                ) : null}
                {month.drawn === null ? (
                  <i className="settings-month-stroke" />
                ) : (
                  <MonthBar drawn={month.drawn} />
                )}
              </div>
              <span className="settings-month-name" aria-hidden="true">
                {month.nameShown}
              </span>
              <span className="visually-hidden">
                {t("settings.assistant.monthSaid", { month: month.monthShown, said: month.said })}
              </span>
              {isToday ? null : (
                <span className="settings-month-tip" aria-hidden="true">
                  <b>{month.monthShown}</b>
                  <span>{month.said}</span>
                </span>
              )}
            </li>
          );
        })}
      </ol>
      <p className="settings-hint settings-spending-total">{readings.totalSaid}</p>
    </div>
  );
}

/**
 * Dépenses de lecture par IA: the month, its amount and its readings as the core says them, and
 * the chevron that opens the twelve last months, closed each time the pane shows. Shown while the
 * reading is on; once off, only while the twelve months hold readings, which cost what they cost
 * whatever the switch says now.
 */
function SpendingRow({
  readings,
  isOn,
}: {
  readonly readings: ReadingsOfTheMonth;
  readonly isOn: boolean;
}): ReactElement | null {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const monthsId = useId();
  if (!isOn && readings.months.every((month) => month.drawn === null)) {
    return null;
  }
  return (
    <div className="settings-row is-spending">
      <div className="settings-spending-head">
        <div className="settings-said">
          <div>{t("settings.assistant.spending")}</div>
          <div className="settings-hint">{readings.said}</div>
        </div>
        <div className="settings-tools">
          <IconButton
            icon={isOpen ? ChevronDownIcon : ChevronRightIcon}
            label={isOpen ? t("settings.assistant.hideMonths") : t("settings.assistant.showMonths")}
            size={ButtonSize.Small}
            aria-expanded={isOpen}
            aria-controls={monthsId}
            onClick={() => setIsOpen(!isOpen)}
          />
        </div>
      </div>
      <div id={monthsId} hidden={!isOpen}>
        {isOpen ? <SpendingMonths readings={readings} /> : null}
      </div>
    </div>
  );
}

/**
 * The reading by AI of IA1 once its settings are read: the switch, the key kept with what replaces
 * it and what removes it, the field of a key while one is asked, the readings of the month and
 * their cost, and what leaves the Mac. Turning the switch on asks for a key; turning it off
 * removes the key kept.
 */
function ReadingByAi({ read }: { readonly read: ReadingRead }): ReactElement {
  const { t } = useTranslation();
  const { readings } = read;
  const [settings, setSettings] = useState(read.settings);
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
        <SpendingRow readings={readings} isOn={settings.on} />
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
 * The pane Assistant: the last change an assistant made, read from the journal, and the name of
 * each assistant there, which the person may change; "Installer dans Claude", with the entry to
 * paste into another assistant under "Autre assistant"; then the reading by AI of IA1, moved here
 * from the page Réglages of the main window.
 */
export function AssistantPane(): ReactElement {
  const { t } = useTranslation();
  const failure = t("settings.assistant.loadFailed");
  return (
    <SettingsPane>
      <Reading ask={askForLastChange} failure={failure}>
        {(last) => <LastAssistantChange last={last} />}
      </Reading>
      <Reading ask={askForAssistants} failure={failure}>
        {(assistants) => <AssistantNames assistants={assistants} />}
      </Reading>
      <Reading ask={askForEntry} failure={failure}>
        {(entry) => <ConnectAssistant entry={entry} />}
      </Reading>
      <Reading ask={askForSettings} failure={failure}>
        {(read) => <ReadingByAi read={read} />}
      </Reading>
    </SettingsPane>
  );
}
