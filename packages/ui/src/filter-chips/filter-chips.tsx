import type { ReactElement } from "react";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import type { Icon } from "../icons.tsx";
import { type RadioGroup, useRadioGroup } from "../radio-group/radio-group.ts";

export type FilterChip = {
  readonly value: string;
  readonly label: string;
  /**
   * How many things the chip keeps, said after its label in the muted colour: as the core writes
   * it (`1 234`).
   */
  readonly count?: string;
  /** The colour and the icon of the category or the type the chip keeps. */
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon };
};

export type FilterChipsProps = {
  /** What the chips filter, for assistive technology: the screen shows it otherwise. */
  readonly label: string;
  readonly chips: readonly FilterChip[];
  readonly value?: string;
  readonly defaultValue?: string;
  readonly onValueChange?: (value: string) => void;
};

type ChipProps = FilterChip & { readonly radioOf: RadioGroup["radioOf"] };

function Chip({ value, label, count, badge, radioOf }: ChipProps): ReactElement {
  return (
    <button
      {...radioOf(value)}
      className="ui-chip"
      data-badged={badge === undefined ? undefined : ""}
    >
      {badge === undefined ? null : (
        <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Small} />
      )}
      {label}
      {count === undefined ? null : <small className="ui-chip-count">{count}</small>}
    </button>
  );
}

/**
 * A row of filters of which one is chosen, which a screen keeps what it lists by. The arrow keys
 * move between them and choose as they move; assistive technology hears them as a group of
 * radio buttons, the chosen one checked.
 */
export function FilterChips({ label, chips, ...choice }: FilterChipsProps): ReactElement {
  const { group, radioOf } = useRadioGroup({
    ...choice,
    label,
    values: chips.map((chip) => chip.value),
  });
  return (
    <div {...group} className="ui-chips">
      {chips.map((chip) => (
        <Chip key={chip.value} {...chip} radioOf={radioOf} />
      ))}
    </div>
  );
}
