import { type MouseEvent, type ReactElement, type ReactNode, type Ref, useId } from "react";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import { Button, ButtonSize, ButtonVariant } from "../button/button.tsx";
import { ArrowRightIcon, type Icon, PlusIcon, TriangleAlertIcon } from "../icons.tsx";
import { Kbd, type Swatch } from "../marks/marks.tsx";

/**
 * The tone of a text of a row or a line: as the rest, missing (`warn`), missed (`bad`), met
 * (`good`), or of the past (`muted`), as the days a rate held before the one of today.
 */
export const RowTone = {
  Plain: "plain",
  Warn: "warn",
  Bad: "bad",
  Good: "good",
  Muted: "muted",
} as const;
export type RowTone = (typeof RowTone)[keyof typeof RowTone];

/** The badge of a row: the hue and the icon of what it shows. */
export type RowBadge = {
  readonly colour: BadgeColour;
  readonly icon: Icon;
  readonly size?: BadgeSize;
  /** What the badge means, for one that says what the text of the row does not: "Assistant". */
  readonly label?: string;
};

/** The badge of a row, at its size, named when it says something of its own. */
function RowBadgeShown({ badge }: { readonly badge: RowBadge }): ReactElement {
  return (
    <Badge
      colour={badge.colour}
      icon={badge.icon}
      size={badge.size ?? BadgeSize.Medium}
      {...(badge.label === undefined ? {} : { label: badge.label })}
    />
  );
}

const toneOf = (tone: RowTone): string | undefined => (tone === RowTone.Plain ? undefined : tone);

export type ListProps = {
  /** What the list holds, for assistive technology: "Ingrédients". */
  readonly label?: string;
  /** A list of what waits on the person, drawn with a raspberry border: a request to validate. */
  readonly isAccent?: boolean;
  readonly children: ReactNode;
};

/** Prune A's `List`: rows on the surface, a hairline around and between them. */
export function List({ label, isAccent = false, children }: ListProps): ReactElement {
  return (
    <ul className="ui-list" aria-label={label} data-accent={isAccent ? "" : undefined}>
      {children}
    </ul>
  );
}

export type ListRowProps = {
  readonly title: ReactNode;
  readonly subtitle?: ReactNode;
  readonly subtitleTone?: RowTone;
  /** The badge of what the row shows, or the number of a step in its place. */
  readonly badge?: RowBadge;
  readonly number?: string;
  /** An icon alone in the place of the badge, in the colour of the text: what is ready, or not. */
  readonly icon?: Icon;
  /** The value at the end, in tabular figures: "1,20 €". */
  readonly value?: ReactNode;
  readonly valueTone?: RowTone;
  /** The value drawn as a figure, a quantity to weigh on a technical sheet. */
  readonly isFigure?: boolean;
  /** The object open in the inspector. */
  readonly isSelected?: boolean;
  /** A row under its target, marked on its left edge. */
  readonly isFlagged?: boolean;
  /** Aligned to the top, for a row whose text wraps. */
  readonly isTop?: boolean;
  /**
   * A title and a subtitle that wrap rather than end in an ellipsis: a long word breaks inside the
   * row, and a line break typed in a note is kept.
   */
  readonly isWrapped?: boolean;
  /**
   * The controls beside the subtitle rather than beside the title, which then takes the whole width
   * of the row: for a title the controls would cut short.
   */
  readonly isEndUnderTitle?: boolean;
  /**
   * The controls after the title while the row holds both on one line, else under the title at
   * the end of the row: a title that keeps the width it needs beside a value that may be long, a
   * change of a write (acceptance of 0.3.0-rc.2, CPT-34). Not with `isEndUnderTitle`.
   */
  readonly isEndWrapping?: boolean;
  /**
   * What chooses the object of the row, to open it in the inspector: the whole row is then a
   * button, `aria-current` on the one selected, and holds no control of its own.
   */
  readonly onSelect?: () => void;
  /** The button of a row that selects, for a screen that brings the focus to it. */
  readonly selectRef?: Ref<HTMLButtonElement>;
  /** Controls before the value: a tag, a small button; a mark alone in a row that selects. */
  readonly children?: ReactNode;
  /**
   * The row, for an owner that gives it the focus once its object changed: the row is then a
   * target of the focus that the keyboard does not stop on.
   */
  readonly ref?: Ref<HTMLLIElement>;
  /** A right click on the row, which opens its menu: the menu of the system shows otherwise. */
  readonly onContextMenu?: (event: MouseEvent) => void;
};

/**
 * Prune A's `ListRow`: a badge, a title and its subtitle, controls, and a value at the end. A row
 * that selects is a button as wide as the row.
 */
export function ListRow({
  title,
  subtitle,
  subtitleTone = RowTone.Plain,
  badge,
  number,
  icon: RowIcon,
  value,
  valueTone = RowTone.Plain,
  isFigure = false,
  isSelected = false,
  isFlagged = false,
  isTop = false,
  isWrapped = false,
  isEndUnderTitle = false,
  isEndWrapping = false,
  onSelect,
  selectRef,
  children,
  ref,
  onContextMenu,
}: ListRowProps): ReactElement {
  const end = children === undefined ? null : <span className="ui-row-end">{children}</span>;
  const parts = (
    <>
      {number === undefined ? null : <span className="ui-row-number">{number}</span>}
      {badge === undefined ? null : <RowBadgeShown badge={badge} />}
      {RowIcon === undefined ? null : (
        <span className="ui-row-icon">
          <RowIcon />
        </span>
      )}
      <TextAndEnd
        text={
          <RowText
            title={title}
            subtitle={subtitle}
            subtitleTone={subtitleTone}
            isWrapped={isWrapped}
            {...(isEndUnderTitle ? { end } : {})}
          />
        }
        end={isEndUnderTitle ? null : end}
        isWrapping={isEndWrapping}
      />
      {value === undefined ? null : (
        <span className={isFigure ? "ui-row-figure" : "ui-row-value"} data-tone={toneOf(valueTone)}>
          {value}
        </span>
      )}
    </>
  );
  return (
    <li
      ref={ref}
      tabIndex={ref === undefined ? undefined : -1}
      className="ui-row"
      data-selected={isSelected ? "" : undefined}
      data-flagged={isFlagged ? "" : undefined}
      data-top={isTop ? "" : undefined}
      data-selects={onSelect === undefined ? undefined : ""}
      onContextMenu={onContextMenu}
    >
      {onSelect === undefined ? (
        parts
      ) : (
        <button
          type="button"
          className="ui-row-select"
          // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
          tabIndex={0}
          data-icon-holder=""
          aria-current={isSelected ? "true" : undefined}
          onClick={onSelect}
          ref={selectRef}
        >
          {parts}
        </button>
      )}
    </li>
  );
}

/**
 * The text of a row and its controls after it, side by side; or, wrapping, in a box where the
 * controls go under the text at the end of the row once both no longer hold on one line.
 */
function TextAndEnd({
  text,
  end,
  isWrapping,
}: {
  readonly text: ReactElement;
  readonly end: ReactNode;
  readonly isWrapping: boolean;
}): ReactElement {
  return isWrapping ? (
    <span className="ui-row-wrapping">
      {text}
      {end}
    </span>
  ) : (
    <>
      {text}
      {end}
    </>
  );
}

/** The title of a row and its subtitle, as a row and a cell of a table write them. */
export function RowText({
  title,
  subtitle,
  subtitleTone = RowTone.Plain,
  isWrapped = false,
  end,
}: {
  readonly title: ReactNode;
  readonly subtitle?: ReactNode;
  readonly subtitleTone?: RowTone;
  readonly isWrapped?: boolean;
  /** The controls of the row, beside the subtitle, under a title as wide as the row. */
  readonly end?: ReactNode;
}): ReactElement {
  const under =
    subtitle === undefined ? null : <small data-tone={toneOf(subtitleTone)}>{subtitle}</small>;
  return (
    <span className="ui-row-text" data-wrapped={isWrapped ? "" : undefined}>
      <b>{title}</b>
      {end === undefined ? (
        under
      ) : (
        <span className="ui-row-under">
          {under}
          {end}
        </span>
      )}
    </span>
  );
}

export type ListAddRowProps = {
  /** The invitation: "Ajouter un ingrédient". */
  readonly children: string;
  readonly onAdd: () => void;
  /** The icon before the invitation: the plus, or the glass when it searches what to add. */
  readonly icon?: Icon;
  readonly shortcut?: string;
  /** While it searches what to add, the field of its search in place of its invitation. */
  readonly search?: ReactNode;
};

/**
 * Prune A's `ListAddRow`: the last row of a list, which adds to it. While it searches, its field
 * stands in place of its invitation, drawn as the invitation is, after its icon.
 */
export function ListAddRow({
  children,
  onAdd,
  icon: AddIcon = PlusIcon,
  shortcut,
  search,
}: ListAddRowProps): ReactElement {
  if (search !== undefined) {
    return (
      <li className="ui-row" data-add="">
        <div className="ui-row-add" data-search="">
          <AddIcon aria-hidden />
          <span className="ui-row-add-text">{search}</span>
        </div>
      </li>
    );
  }
  return (
    <li className="ui-row" data-add="">
      <button type="button" className="ui-row-add" data-icon-holder="" onClick={onAdd}>
        <AddIcon />
        <span className="ui-row-add-text">{children}</span>
        {shortcut === undefined ? null : <Kbd>{shortcut}</Kbd>}
      </button>
    </li>
  );
}

/** Prune A's `ListFormRow`: the last row of a list, which adds with a small form inline. */
export function ListFormRow({ children }: { readonly children: ReactNode }): ReactElement {
  return (
    <li className="ui-row" data-sunken="">
      {children}
    </li>
  );
}

export type EventRowProps = {
  readonly badge: RowBadge;
  /** Who did it, what they did and to what: "Le fournisseur" "a changé le prix de" "Beurre doux". */
  readonly actor: string;
  readonly verb: string;
  readonly object: string;
  readonly detail?: ReactNode;
  /** When, as the core writes it: "14:02". */
  readonly time: string;
  /** The moment itself, machine-readable, which the time is written from: "2026-12-04T14:02:00Z". */
  readonly dateTime?: string;
  readonly isSelected?: boolean;
  /** A sentence and a detail that wrap rather than end in an ellipsis: a long word breaks. */
  readonly isWrapped?: boolean;
  /**
   * The id of a row the screen may bring the focus to, the first of those it adds: the row then
   * takes the focus from a script, never from Tab.
   */
  readonly id?: string;
  /**
   * What opens what the line is about in the inspector: the whole row is then a button,
   * `aria-current` on the one selected, as a `ListRow` that selects.
   */
  readonly onSelect?: () => void;
  readonly children?: ReactNode;
};

/** Prune A's `EventRow`: a line of the activity, who did what, its detail and its time. */
export function EventRow({
  badge,
  actor,
  verb,
  object,
  detail,
  time,
  dateTime,
  isSelected = false,
  isWrapped = false,
  id,
  onSelect,
  children,
}: EventRowProps): ReactElement {
  const parts = (
    <>
      <RowBadgeShown badge={badge} />
      <RowText
        title={
          <>
            {actor}
            <em> {verb} </em>
            {object}
          </>
        }
        subtitle={detail}
        isWrapped={isWrapped}
      />
      {children}
      {dateTime === undefined ? (
        <span className="ui-row-time">{time}</span>
      ) : (
        <time className="ui-row-time" dateTime={dateTime}>
          {time}
        </time>
      )}
    </>
  );
  return (
    <li
      className="ui-row"
      data-selected={isSelected ? "" : undefined}
      data-selects={onSelect === undefined ? undefined : ""}
      {...(id === undefined ? {} : { id, tabIndex: -1 })}
    >
      {onSelect === undefined ? (
        parts
      ) : (
        <button
          type="button"
          className="ui-row-select"
          // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
          tabIndex={0}
          data-icon-holder=""
          aria-current={isSelected ? "true" : undefined}
          onClick={onSelect}
        >
          {parts}
        </button>
      )}
    </li>
  );
}

/** An answer to a request: its words, what it does, and what it says while it is under way. */
export type RequestAnswer = {
  readonly label: string;
  readonly onPress: () => void;
  /** What the answer is doing while the core decides, as "Validation en cours": it is then busy. */
  readonly busy?: string | undefined;
  readonly isDisabled?: boolean;
};

export type RequestRowProps = {
  /** The identifier of the row, by which a screen finds its answers to give them the focus. */
  readonly id?: string;
  readonly badge: RowBadge;
  /** Who asks, what and about what: "Assistant exemple" "demande de supprimer la recette" "Tarte". */
  readonly actor: string;
  readonly verb: string;
  readonly object: string;
  /** What it holds and when it was asked, on as many lines as it needs. */
  readonly detail: ReactNode;
  /**
   * Why its last answer was refused, said under the detail and announced. An alert is announced
   * when its text changes: the same refusal given again ends on a no-break space every other time.
   */
  readonly refusal?: string | undefined;
  /** Its two answers, the refusal first, each described by the sentence of the request. */
  readonly refuse: RequestAnswer;
  readonly accept: RequestAnswer;
  /** The request open in the inspector. */
  readonly isSelected?: boolean;
  /**
   * What opens the request in the inspector: its sentence is then a button, `aria-current` on
   * the one selected, and a click on the row outside its answers opens it too.
   */
  readonly onSelect?: () => void;
};

/** One answer of a request, a small button described by the sentence of its request. */
function RequestAnswerButton({
  answer,
  variant,
  describedBy,
}: {
  readonly answer: RequestAnswer;
  readonly variant: ButtonVariant;
  readonly describedBy: string;
}): ReactElement {
  return (
    <Button
      variant={variant}
      size={ButtonSize.Small}
      busy={answer.busy}
      disabled={answer.isDisabled === true}
      onClick={answer.onPress}
      aria-describedby={describedBy}
    >
      {answer.label}
    </Button>
  );
}

/**
 * Prune A's `RequestRow`: a request that waits on the person, the badge of who asks it, "who asks
 * what", its whole detail on as many lines as it needs, then its two answers, the refusal first.
 * Put it in a `List` with `isAccent`. A refusal of an answer is said under the detail. A row that
 * selects opens its request by its sentence, a button, or by a click outside its answers.
 */
export function RequestRow({
  id,
  badge,
  actor,
  verb,
  object,
  detail,
  refusal,
  refuse,
  accept,
  isSelected = false,
  onSelect,
}: RequestRowProps): ReactElement {
  const sentence = useId();
  const said = (
    <>
      {actor}
      <em> {verb} </em>
      {object}
    </>
  );
  return (
    // The button of the sentence is what the keyboard and assistive technology use; a click on the
    // rest of the row, a larger target, does the same.
    // biome-ignore lint/a11y/useKeyWithClickEvents: the sentence, a button, opens it from the keyboard.
    <li
      id={id}
      className="ui-row"
      data-top=""
      data-request=""
      data-selected={isSelected ? "" : undefined}
      onClick={
        onSelect === undefined
          ? undefined
          : (event) => {
              if (!(event.target instanceof Element && event.target.closest("button") !== null)) {
                onSelect();
              }
            }
      }
    >
      <RowBadgeShown badge={badge} />
      <span className="ui-row-text" data-wrapped="">
        <b id={sentence}>
          {onSelect === undefined ? (
            said
          ) : (
            <button
              type="button"
              className="ui-row-open"
              // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
              tabIndex={0}
              aria-current={isSelected ? "true" : undefined}
              onClick={onSelect}
            >
              {said}
            </button>
          )}
        </b>
        <small>{detail}</small>
        {refusal === undefined ? null : (
          <span className="ui-row-refusal" role="alert">
            {refusal}
          </span>
        )}
        <span className="ui-row-answers">
          <RequestAnswerButton
            answer={refuse}
            variant={ButtonVariant.Secondary}
            describedBy={sentence}
          />
          <RequestAnswerButton
            answer={accept}
            variant={ButtonVariant.Primary}
            describedBy={sentence}
          />
        </span>
      </span>
    </li>
  );
}

export const TextTone = { Plain: "plain", Muted: "muted" } as const;
export type TextTone = (typeof TextTone)[keyof typeof TextTone];
export const TextSize = { Body: "body", Small: "small" } as const;
export type TextSize = (typeof TextSize)[keyof typeof TextSize];

export type TextProps = {
  readonly tone?: TextTone;
  readonly size?: TextSize;
  readonly children: ReactNode;
};

/** Prune A's `Text`: a paragraph of the interface, an explanation under a figure or a form. */
export function Text({
  tone = TextTone.Plain,
  size = TextSize.Body,
  children,
}: TextProps): ReactElement {
  return (
    <p
      className="ui-text"
      data-tone={tone === TextTone.Plain ? undefined : tone}
      data-size={size === TextSize.Body ? undefined : size}
    >
      {children}
    </p>
  );
}

/** Prune A's `Lines`: figures one under the other, a total under a hairline. */
export function Lines({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className="ui-lines">{children}</div>;
}

export type LineProps = {
  readonly label: ReactNode;
  readonly detail?: ReactNode;
  readonly detailTone?: RowTone;
  readonly value?: ReactNode;
  readonly valueTone?: RowTone;
  /** The value before it changed, struck through before an arrow and the new value. */
  readonly before?: ReactNode;
  /** The total, bold, under a hairline. */
  readonly isTotal?: boolean;
  /** Inside a card, a size smaller. */
  readonly isTight?: boolean;
  /** The square of the colour of what it counts, before its label: a part of a full cost. */
  readonly swatch?: Swatch;
  /** What the total does not count, its label and its value struck through and muted. */
  readonly isStruck?: boolean;
  /** What goes before the value: a small button. */
  readonly children?: ReactNode;
};

/** Prune A's `Line`: one figure of `Lines`, its label at the start and its value at the end. */
export function Line({
  label,
  detail,
  detailTone = RowTone.Plain,
  value,
  valueTone = RowTone.Plain,
  before,
  isTotal = false,
  isTight = false,
  swatch,
  isStruck = false,
  children,
}: LineProps): ReactElement {
  return (
    <div
      className="ui-line"
      data-total={isTotal ? "" : undefined}
      data-tight={isTight ? "" : undefined}
      data-struck={isStruck ? "" : undefined}
    >
      {swatch === undefined ? null : <span className="ui-line-swatch" data-swatch={swatch} />}
      <span className="ui-line-label">
        {label}
        {detail === undefined ? null : <small data-tone={toneOf(detailTone)}>{detail}</small>}
      </span>
      {children}
      {before === undefined ? null : (
        <>
          <s className="ui-line-before">{before}</s>
          <ArrowRightIcon />
        </>
      )}
      {value === undefined ? null : before === undefined ? (
        <span className="ui-line-value" data-tone={toneOf(valueTone)}>
          {value}
        </span>
      ) : (
        <b className="ui-line-value" data-tone={toneOf(valueTone)}>
          {value}
        </b>
      )}
    </div>
  );
}

/**
 * What a callout says: something blocks a figure (`warn`), a quiet explanation (`info`), or a
 * figure of trouble (`bad`), the account under zero.
 */
export const CalloutTone = { Warn: "warn", Info: "info", Bad: "bad" } as const;
export type CalloutTone = (typeof CalloutTone)[keyof typeof CalloutTone];

export type CalloutProps = {
  readonly tone?: CalloutTone;
  /** What it says first, bold after its icon: a text, or a figure the screen writes. */
  readonly title?: ReactNode;
  readonly icon?: Icon;
  readonly isCompact?: boolean;
  /** Paragraphs, or a row of actions. */
  readonly children: ReactNode;
};

/** Prune A's `Callout`: a message inside the content, a title with its icon, then what to do. */
export function Callout({
  tone = CalloutTone.Warn,
  title,
  icon: TitleIcon = TriangleAlertIcon,
  isCompact = false,
  children,
}: CalloutProps): ReactElement {
  return (
    <div
      className="ui-callout"
      role={tone === CalloutTone.Info ? "note" : "status"}
      data-tone={tone}
      data-compact={isCompact ? "" : undefined}
    >
      {title === undefined ? null : (
        <div className="ui-callout-title">
          <TitleIcon />
          {title}
        </div>
      )}
      <div className="ui-callout-body">{children}</div>
    </div>
  );
}
