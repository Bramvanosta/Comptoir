import { FigureCell, RateTone, RowText, type TableRow } from "@comptoir/ui";
import type { ReactElement } from "react";
import type { FigureCell as FigureCellShown, FigureRow } from "../api/bindings.ts";

/**
 * The label of a row of a table of figures as the core writes it, its detail under it, a total in
 * its weight: L'année, Trésorerie and Sur 3 ans.
 */
export function RowLabel({
  label,
  detail,
  isTotal = false,
}: {
  readonly label: string;
  readonly detail: string | null;
  readonly isTotal?: boolean;
}): ReactElement {
  return (
    <span className="forecast-year-label" data-total={isTotal ? "" : undefined}>
      <RowText title={label} {...(detail === null ? {} : { subtitle: detail })} />
    </span>
  );
}

/** The tone of a figure of the core as a figure of a table draws it; a muted one is plain. */
function rateToneOf(cell: FigureCellShown): RateTone {
  switch (cell.tone) {
    case "good":
      return RateTone.Good;
    case "warn":
      return RateTone.Warn;
    case "bad":
      return RateTone.Bad;
    default:
      return RateTone.Plain;
  }
}

/**
 * A row of figures of the core: each column its text in its tone, a total in its weight, a row of
 * figures (`Par mois, objectif 1 800 €`) in the display face.
 */
export function figureRow(row: FigureRow, at: number): TableRow {
  const isTotal = row.total ? "" : undefined;
  return {
    id: `row-${at}`,
    cells: [
      <RowLabel key="label" label={row.label} detail={row.detail} isTotal={row.total} />,
      ...row.cells.map((cell, column) =>
        row.figure === true ? (
          // biome-ignore lint/suspicious/noArrayIndexKey: a cell is its column, and the columns do not move.
          <FigureCell key={column} figure={cell.text} tone={rateToneOf(cell)} />
        ) : (
          <span
            // biome-ignore lint/suspicious/noArrayIndexKey: a cell is its column, and the columns do not move.
            key={column}
            className="forecast-year-figure"
            data-tone={cell.tone}
            data-total={isTotal}
          >
            {cell.text}
          </span>
        ),
      ),
    ],
  };
}
