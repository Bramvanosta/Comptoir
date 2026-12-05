import type { KeyboardEvent, ReactElement, ReactNode } from "react";
import { IconButton } from "../button/button.tsx";
import { GripVerticalIcon, type Icon, Trash2Icon } from "../icons.tsx";
import { Tag, TagTone } from "../tag/tag.tsx";

/** Where a step is asked to move: one place up or one place down, as CPT-07.9 moves it. */
export const StepMove = { Up: "up", Down: "down" } as const;
export type StepMove = (typeof StepMove)[keyof typeof StepMove];

const MOVE_OF_A_KEY: Readonly<Record<string, StepMove>> = {
  ArrowUp: StepMove.Up,
  ArrowDown: StepMove.Down,
};

/** A time of a step, shown as a tag: its icon, and the time as the core writes it. */
export type StepTime = {
  readonly label: string;
  readonly icon?: Icon;
};

type Editing = {
  /** The name of the grip, which moves the step: "Déplacer l'étape 2". */
  readonly moveLabel: string;
  /** Asks the owner to move the step, when the grip has the focus and Alt and an arrow are pressed. */
  readonly onMove: (move: StepMove) => void;
  readonly deleteLabel: string;
  readonly onDelete: () => void;
  /** What a step with no time invites to: "Ajouter un temps". */
  readonly addTimeLabel: string;
};

export type StepRowProps = {
  readonly number: string;
  readonly text: ReactNode;
  readonly times?: readonly StepTime[];
  /** The step being edited, its editor in place of its times. */
  readonly isSelected?: boolean;
  /** The editor of the step: a `FieldGrid`. */
  readonly children?: ReactNode;
} & (
  | ({ readonly isReading?: false } & Editing)
  | {
      /** The step of the technical sheet: larger, without grip or trash. */ readonly isReading: true;
    }
);

/** Prune A's `StepRow`: a step of a recipe, its grip, its number, its text and its times. */
export function StepRow(props: StepRowProps): ReactElement {
  const { number, text, times = [], isSelected = false, children } = props;
  const editing = props.isReading === true ? undefined : props;

  function onKeyDown(event: KeyboardEvent<HTMLButtonElement>): void {
    const move = MOVE_OF_A_KEY[event.key];
    if (move !== undefined && editing !== undefined) {
      event.preventDefault();
      editing.onMove(move);
    }
  }

  return (
    <li
      className="ui-row ui-step"
      data-top=""
      data-selected={isSelected ? "" : undefined}
      data-reading={editing === undefined ? "" : undefined}
    >
      {editing === undefined ? null : (
        <button
          type="button"
          className="ui-step-grip"
          aria-label={editing.moveLabel}
          onKeyDown={onKeyDown}
        >
          <GripVerticalIcon />
        </button>
      )}
      <span className="ui-step-number">{number}</span>
      <div className="ui-step-body">
        <div className="ui-step-text">{text}</div>
        {children ?? <StepTimes times={times} editing={editing} />}
      </div>
      {editing === undefined ? null : (
        <IconButton icon={Trash2Icon} label={editing.deleteLabel} onClick={editing.onDelete} />
      )}
    </li>
  );
}

function StepTimes({
  times,
  editing,
}: {
  readonly times: readonly StepTime[];
  readonly editing: Editing | undefined;
}): ReactElement | null {
  if (times.length === 0) {
    return editing === undefined ? null : (
      <span className="ui-tags">
        <Tag tone={TagTone.Outline}>{editing.addTimeLabel}</Tag>
      </span>
    );
  }
  return (
    <span className="ui-tags">
      {times.map((time) => (
        <Tag key={time.label} {...(time.icon === undefined ? {} : { icon: time.icon })}>
          {time.label}
        </Tag>
      ))}
    </span>
  );
}
