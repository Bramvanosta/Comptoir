import {
  Badge,
  BadgeColour,
  BadgeSize,
  FlameIcon,
  PlusIcon,
  Popover,
  TriangleAlertIcon,
  TriggerLook,
  whenPointerMoves,
} from "@comptoir/ui";
import {
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
  useCallback,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { ShownAppliance } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { ApplianceCreationForm } from "../profitability/appliance-creation.tsx";
import "./step-appliance.css";

/**
 * What the popover of the appliance of a step shows: nothing, the popover being closed; the
 * appliances of the venue to choose one (`Recette-etape-appareil`); or the creation of the
 * appliance of a name (`Recette-etape-creer-appareil`).
 */
export type ApplianceChoice =
  | { readonly kind: "closed" }
  | { readonly kind: "choosing" }
  | { readonly kind: "creating"; readonly name: string };

export const CLOSED: ApplianceChoice = { kind: "closed" };
export const CHOOSING: ApplianceChoice = { kind: "choosing" };

/** The appliances of the venue, read each time the popover opens; none until they are read. */
function useAppliances(isOpen: boolean): readonly ShownAppliance[] {
  const [appliances, setAppliances] = useState<readonly ShownAppliance[]>([]);
  useEffect(() => {
    if (!isOpen) {
      return;
    }
    let isLatest = true;
    desktopApi.listAppliances().then(
      (listed) => {
        if (isLatest) {
          setAppliances(listed);
        }
      },
      () => undefined,
    );
    return () => {
      isLatest = false;
    };
  }, [isOpen]);
  return appliances;
}

/** A name as a search compares it: without its accents, its case or the spaces around it. */
function folded(name: string): string {
  return name.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().trim();
}

/** The key of the entry that creates the appliance of the name typed, beside the identifiers. */
const CREATE = "create";

/**
 * The appliances of the venue whose name holds what was typed, each with its power and its
 * utilisation as the core writes them, the step's marked "choisi", then "Créer l'appareil « … »"
 * when the name typed is none of theirs. The focus stays in the field while the arrows walk the
 * list (`aria-activedescendant`), the step's appliance first highlighted, else the first; Enter or
 * a press chooses it.
 */
function ApplianceSearch({
  current,
  appliances,
  field,
  onChosen,
  onCreate,
}: {
  /** The name of the step's appliance, none without one. */
  readonly current: string | null;
  readonly appliances: readonly ShownAppliance[];
  readonly field: RefObject<HTMLInputElement | null>;
  readonly onChosen: (appliance: ShownAppliance) => void;
  readonly onCreate: (name: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState("");
  const [active, setActive] = useState<string | undefined>(undefined);
  const id = useId();
  // Read from the composition's own events, never `isComposing`, which WebKit gets wrong: it sends
  // the key that ends a composition after `compositionend` (as `ProposalField` does).
  const isComposing = useRef(false);
  const searched = folded(typed);
  const listed = appliances.filter((appliance) => folded(appliance.name).includes(searched));
  const canCreate =
    searched !== "" && !appliances.some((appliance) => folded(appliance.name) === searched);
  const keys = [...listed.map((appliance) => appliance.id), ...(canCreate ? [CREATE] : [])];
  const chosen = appliances.find(
    (appliance) => current !== null && folded(appliance.name) === folded(current),
  );
  const highlighted =
    active !== undefined && keys.includes(active)
      ? active
      : chosen !== undefined && keys.includes(chosen.id) && searched === ""
        ? chosen.id
        : keys[0];
  const optionId = (key: string) => `${id}-${key}`;

  function choose(key: string): void {
    if (key === CREATE) {
      onCreate(typed.trim());
      return;
    }
    const appliance = appliances.find(({ id: one }) => one === key);
    if (appliance !== undefined) {
      onChosen(appliance);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (isComposing.current) {
      return;
    }
    const at = highlighted === undefined ? -1 : keys.indexOf(highlighted);
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      if (keys.length > 0) {
        const step = event.key === "ArrowDown" ? 1 : -1;
        setActive(keys[(at + step + keys.length) % keys.length]);
      }
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (highlighted !== undefined) {
        choose(highlighted);
      }
    }
  }

  return (
    <div className="step-appliance-search">
      <input
        ref={field}
        className="ui-input"
        type="text"
        role="combobox"
        aria-label={t("recipes.steps.search")}
        aria-expanded="true"
        aria-controls={`${id}-list`}
        aria-autocomplete="list"
        aria-activedescendant={highlighted === undefined ? undefined : optionId(highlighted)}
        placeholder={t("recipes.steps.search")}
        maxLength={LONGEST_NAME}
        autoComplete="off"
        value={typed}
        onChange={(event) => {
          setTyped(event.target.value);
          setActive(undefined);
        }}
        onKeyDown={onKeyDown}
        onCompositionStart={() => {
          isComposing.current = true;
        }}
        onCompositionEnd={() => {
          setTimeout(() => {
            isComposing.current = false;
          }, 0);
        }}
      />
      {/* A press in the list leaves the focus in the field, which holds the keys of the list. */}
      <div
        id={`${id}-list`}
        role="listbox"
        tabIndex={-1}
        className="ui-proposal-list"
        aria-label={t("recipes.steps.appliances")}
        onMouseDown={(event) => event.preventDefault()}
      >
        {listed.map((appliance) => (
          // The option is active by `aria-activedescendant`, never focused, and its keys are those
          // of the field, as the Authoring Practices' combobox has them.
          // biome-ignore lint/a11y/useFocusableInteractive: active, never focused.
          // biome-ignore lint/a11y/useKeyWithClickEvents: its keys are the field's.
          <div
            key={appliance.id}
            id={optionId(appliance.id)}
            role="option"
            className="ui-proposal"
            aria-selected={highlighted === appliance.id}
            data-highlighted={highlighted === appliance.id ? "" : undefined}
            {...whenPointerMoves(() => setActive(appliance.id))}
            onClick={() => choose(appliance.id)}
          >
            <Badge colour={BadgeColour.Signal} icon={FlameIcon} size={BadgeSize.Line} />
            <span className="ui-proposal-text">
              <strong>{appliance.name}</strong>
              <span className="ui-proposal-detail">
                {t("recipes.steps.applianceDetail", {
                  power: appliance.power,
                  utilisation: appliance.utilisation,
                })}
              </span>
            </span>
            {appliance.id === chosen?.id ? (
              <span className="ui-proposal-value">{t("recipes.steps.chosen")}</span>
            ) : null}
          </div>
        ))}
        {canCreate ? (
          // biome-ignore lint/a11y/useFocusableInteractive: active, never focused.
          // biome-ignore lint/a11y/useKeyWithClickEvents: its keys are the field's.
          <div
            id={optionId(CREATE)}
            role="option"
            className="ui-proposal"
            aria-selected={highlighted === CREATE}
            data-highlighted={highlighted === CREATE ? "" : undefined}
            {...whenPointerMoves(() => setActive(CREATE))}
            onClick={() => choose(CREATE)}
          >
            <PlusIcon aria-hidden className="ui-proposal-mark" />
            <span className="ui-proposal-text">
              <strong>{t("recipes.steps.create", { name: typed.trim() })}</strong>
              <span className="ui-proposal-detail">{t("recipes.steps.createDetail")}</span>
            </span>
          </div>
        ) : null}
      </div>
      <p className="ui-proposal-hints" aria-hidden="true">
        <span>{t("recipes.steps.chooseHint")}</span>
        <span>{t("recipes.steps.keepHint")}</span>
      </p>
      <p className="visually-hidden" aria-live="polite">
        {t("recipes.steps.found", { count: listed.length })}
      </p>
    </div>
  );
}

/**
 * The appliance of a step in its form (CPT-11.7), Prune A's `PopUpButton`: its name with the flame,
 * or a name the venue does not have in the warning with its triangle, which opens the popover
 * "Chercher ou créer un appareil": the appliances of the venue to choose one, or the creation of
 * the appliance of a name with its power and its utilisation, the energy of the step said by the
 * core as they are typed. A choice closes the popover, the focus back on the pop-up, and is given
 * to the owner, which sends it; an appliance created is given the same way.
 */
export function StepAppliance({
  number,
  name,
  isUnknown,
  minutes,
  choice,
  onChoiceChange,
  onChosen,
}: {
  readonly number: string;
  /** The name of the step's appliance, none without one. */
  readonly name: string | null;
  /** Whether that name is no appliance of the venue. */
  readonly isUnknown: boolean;
  /** The time of the appliance, in minutes as its field holds them. */
  readonly minutes: string;
  readonly choice: ApplianceChoice;
  readonly onChoiceChange: (choice: ApplianceChoice) => void;
  readonly onChosen: (applianceId: string, name: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const isOpen = choice.kind !== "closed";
  const appliances = useAppliances(isOpen);
  const search = useRef<HTMLInputElement>(null);
  const powerField = useRef<HTMLElement>(null);
  const shown = name ?? t("recipes.steps.noAppliance");
  // The creation opened from the list moves the focus to the power, the search being gone.
  const isCreating = choice.kind === "creating";
  useEffect(() => {
    if (isCreating) {
      powerField.current?.focus();
    }
  }, [isCreating]);
  const close = useCallback(() => onChoiceChange(CLOSED), [onChoiceChange]);

  return (
    <Popover
      trigger={{
        look: TriggerLook.PopUp,
        label: shown,
        name: t("recipes.steps.applianceOf", { number, name: shown }),
        icon: isUnknown ? TriangleAlertIcon : FlameIcon,
        isWarned: isUnknown,
      }}
      label={t("recipes.steps.chooser", { number })}
      open={isOpen}
      onOpenChange={(open) => onChoiceChange(open ? CHOOSING : CLOSED)}
      initialFocus={choice.kind === "creating" ? powerField : search}
    >
      {choice.kind === "creating" ? (
        <ApplianceCreationForm
          name={choice.name}
          minutes={minutes}
          powerField={powerField}
          onCreated={(created) => {
            close();
            onChosen(created.id, created.name);
          }}
          onCancel={close}
        />
      ) : (
        <ApplianceSearch
          current={isUnknown ? null : name}
          appliances={appliances}
          field={search}
          onChosen={(appliance) => {
            close();
            onChosen(appliance.id, appliance.name);
          }}
          onCreate={(created) => onChoiceChange({ kind: "creating", name: created })}
        />
      )}
    </Popover>
  );
}
