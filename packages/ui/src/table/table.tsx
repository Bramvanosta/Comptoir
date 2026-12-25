import { type KeyboardEvent, type ReactElement, type ReactNode, useRef } from "react";
import { Badge, BadgeSize } from "../badge/badge.tsx";
import { type Icon, PlusIcon } from "../icons.tsx";
import { type RowBadge, RowText } from "../list/list.tsx";
import { RateTone } from "../marks/marks.tsx";

/** Where the text of a column goes: at its start, or at its end for figures. */
export const ColumnAlign = { Start: "start", End: "end" } as const;
export type ColumnAlign = (typeof ColumnAlign)[keyof typeof ColumnAlign];

/**
 * How wide a column may grow or narrow: a column of names keeps room for about twenty characters
 * of its name beside its badge, however wide the others are; a bounded column draws a tag no wider
 * than its bound, cut with an ellipsis, so that it never takes the room of the names.
 */
export const ColumnWidth = { Name: "name", Bounded: "bounded" } as const;
export type ColumnWidth = (typeof ColumnWidth)[keyof typeof ColumnWidth];

export type TableColumn = {
  readonly label: string;
  readonly align?: ColumnAlign;
  /** Without it, the column takes the width the table gives it. */
  readonly width?: ColumnWidth;
  /**
   * A column whose head says nothing, as the labels of the rows of a table of figures: its head
   * is an empty cell rather than a header without words, its label naming it in the code alone.
   */
  readonly isHeadEmpty?: boolean;
};

export type TableRow = {
  /** What names the row for its owner: the id of the article, of the offer. */
  readonly id: string;
  readonly cells: readonly ReactNode[];
  /** A row under its target, marked on the edge of its first cell. */
  readonly isFlagged?: boolean;
};

export type TableProps = {
  /** What the table holds, its accessible name: "Offres du beurre doux". */
  readonly label: string;
  readonly columns: readonly TableColumn[];
  readonly rows: readonly TableRow[];
  /** The id of the row open in the inspector, or whose page was opened last. */
  readonly selected?: string;
  /**
   * The action of a row, chosen with the pointer or with Enter, or reached with the arrows: the
   * selected row, or else the first, is the stop of the keyboard.
   */
  readonly onSelect?: (id: string) => void;
  /**
   * What opens the page of a row, chosen with the pointer or with Enter, in place of `onSelect`:
   * the selected row, or else the first, is the stop of the keyboard, and the arrows move the focus
   * from row to row without opening any, nor selecting it.
   */
  readonly onOpen?: (id: string) => void;
  /**
   * The row under the table that adds to it; while it searches what to add, the field of its search
   * in place of its invitation (`search`), drawn as the invitation is, after its icon.
   */
  readonly add?: {
    readonly label: string;
    readonly icon?: Icon;
    readonly onAdd: () => void;
    readonly search?: ReactNode;
    /** What it adds is being written in the inspector: the row drawn as a selected row is. */
    readonly isActive?: boolean;
  };
};

const STEP_OF_A_KEY: Readonly<Record<string, number>> = { ArrowUp: -1, ArrowDown: 1 };

/**
 * Prune A's `Table`: a native table on the surface, its head sunken, a selected row. With an
 * action, Tab reaches the selected row, or else the first, and the arrows the others: with
 * `onSelect`, they move the selection and call it for the row reached; with `onOpen`, they move
 * the focus alone, and a click or Enter opens the row.
 */
export function Table({
  label,
  columns,
  rows,
  selected,
  onSelect,
  onOpen,
  add,
}: TableProps): ReactElement {
  const elements = useRef(new Map<string, HTMLTableRowElement>());
  const stop = rows.some((row) => row.id === selected) ? selected : rows[0]?.id;
  const AddIcon = add?.icon ?? PlusIcon;
  // What a click and Enter do: open the row, or else select it.
  const action = onOpen ?? onSelect;

  function onKeyDown(event: KeyboardEvent<HTMLTableRowElement>, index: number): void {
    const row = rows[index];
    // A key pressed on a control of a cell is the control's: Enter on a button presses it alone.
    const isOnTheRow = event.target === event.currentTarget;
    if (!isOnTheRow || action === undefined || row === undefined || event.altKey || event.metaKey) {
      return;
    }
    if (event.key === "Enter") {
      action(row.id);
      return;
    }
    const step = STEP_OF_A_KEY[event.key];
    if (step === undefined) {
      return;
    }
    event.preventDefault();
    const next = rows[index + step];
    if (next !== undefined) {
      elements.current.get(next.id)?.focus();
      onSelect?.(next.id);
    }
  }

  return (
    <div className="ui-table" data-searching={add?.search === undefined ? undefined : ""}>
      <table aria-label={label}>
        <thead>
          <tr>
            {columns.map((column) =>
              column.isHeadEmpty === true ? (
                <td key={column.label} data-width={column.width} />
              ) : (
                <th
                  key={column.label}
                  scope="col"
                  data-align={column.align}
                  data-width={column.width}
                >
                  {column.label}
                </th>
              ),
            )}
          </tr>
        </thead>
        <tbody>
          {rows.map((row, index) => (
            <tr
              key={row.id}
              ref={(element) => {
                if (element === null) {
                  elements.current.delete(row.id);
                } else {
                  elements.current.set(row.id, element);
                }
              }}
              aria-current={row.id === selected ? "true" : undefined}
              data-selected={row.id === selected ? "" : undefined}
              data-flagged={row.isFlagged === true ? "" : undefined}
              {...(action === undefined
                ? {}
                : {
                    tabIndex: row.id === stop ? 0 : -1,
                    onClick: () => action(row.id),
                    onKeyDown: (event: KeyboardEvent<HTMLTableRowElement>) =>
                      onKeyDown(event, index),
                  })}
            >
              {row.cells.map((cell, column) => (
                <td
                  // biome-ignore lint/suspicious/noArrayIndexKey: a cell is its column, and the columns do not move.
                  key={column}
                  data-align={columns[column]?.align}
                  data-width={columns[column]?.width}
                >
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      {add === undefined ? null : add.search === undefined ? (
        <button
          type="button"
          className="ui-row-add ui-table-add"
          data-active={add.isActive === true ? "" : undefined}
          onClick={add.onAdd}
        >
          <AddIcon />
          <span className="ui-row-add-text">{add.label}</span>
        </button>
      ) : (
        <div className="ui-row-add ui-table-add" data-search="">
          <AddIcon aria-hidden />
          <span className="ui-row-add-text">{add.search}</span>
        </div>
      )}
    </div>
  );
}

/** The name cell of a table, as a row writes it: a badge, a title, a subtitle. */
export function NameCell({
  badge,
  title,
  subtitle,
}: {
  readonly badge: RowBadge;
  readonly title: ReactNode;
  readonly subtitle?: ReactNode;
}): ReactElement {
  return (
    <span className="ui-cell-name">
      <Badge colour={badge.colour} icon={badge.icon} size={badge.size ?? BadgeSize.Medium} />
      <RowText title={title} subtitle={subtitle} />
    </span>
  );
}

/**
 * An offer in a cell, as Prune A writes it apart from the name of a row: its supplier or its pack
 * at the medium weight, and what it is worth under it, muted: "Primeur exemple".
 */
export function OfferCell({
  offer,
  detail,
}: {
  readonly offer: ReactNode;
  readonly detail?: ReactNode;
}): ReactElement {
  return (
    <span className="ui-row-text ui-cell-offer">
      <b>{offer}</b>
      {detail === undefined ? null : <small>{detail}</small>}
    </span>
  );
}

/**
 * A price in a cell: the price, its unit, and since when it holds. The unit is given alone
 * (`unit`, `kg`, written after its slash) or as its owner writes it after a price (`per`,
 * `/ kg`); a price without either is a pack's.
 */
export function PriceCell({
  price,
  unit,
  per,
  since,
}: {
  readonly price: string;
  readonly unit?: string;
  readonly per?: string;
  readonly since?: string;
}): ReactElement {
  const written = per ?? (unit === undefined ? undefined : `/ ${unit}`);
  return (
    <span className="ui-cell-price">
      <b>{price}</b>
      {written === undefined ? null : (
        <>
          {" "}
          <span>{written}</span>
        </>
      )}
      {since === undefined ? null : <small>{since}</small>}
    </span>
  );
}

/**
 * A figure of a table in the display face, a margin rate in the tone of its target: good at the
 * target or above, bad under it, warn when it is at most.
 */
export function FigureCell({
  figure,
  tone = RateTone.Plain,
}: {
  readonly figure: string;
  readonly tone?: RateTone;
}): ReactElement {
  return (
    <b className="ui-cell-figure" data-tone={tone}>
      {figure}
    </b>
  );
}

/**
 * A text in a cell, muted when it says nothing is there ("aucun") or repeats a setting, and what
 * it is worth after it, smaller and muted: "Boîte à tartelette 0,28 €". The text may be a control
 * drawn as text, the pop-up that changes it.
 */
export function TextCell({
  text,
  extra,
  isMuted = false,
}: {
  readonly text: ReactNode;
  readonly extra?: string;
  readonly isMuted?: boolean;
}): ReactElement {
  return (
    <span className="ui-cell-text" data-muted={isMuted ? "" : undefined}>
      {text}
      {extra === undefined ? null : <span className="ui-cell-extra">{extra}</span>}
    </span>
  );
}
