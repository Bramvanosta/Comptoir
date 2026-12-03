import type { ReactElement } from "react";
import { useRadioGroup } from "../radio-group/radio-group.ts";

export type SwitchOption = {
  readonly value: string;
  readonly label: string;
};

export type TwoWaySwitchProps = {
  /** What the switch chooses, for assistive technology: the screen shows it otherwise. */
  readonly label: string;
  /** The two ways, each named, in the order they are shown. */
  readonly options: readonly [SwitchOption, SwitchOption];
  readonly value?: string;
  readonly defaultValue?: string;
  readonly onValueChange?: (value: string) => void;
};

/**
 * A choice between two named ways of showing the same thing, one always chosen: the mode of a
 * recipe, its technical sheet or its editing. It looks as the tabs do, but shows no panel: its owner
 * changes what the screen shows. The arrow keys move to the other way and choose it; assistive
 * technology hears a group of two radio buttons, the chosen one checked.
 */
export function TwoWaySwitch({ label, options, ...choice }: TwoWaySwitchProps): ReactElement {
  const { group, radioOf } = useRadioGroup({
    ...choice,
    label,
    values: options.map((option) => option.value),
  });
  return (
    <div {...group} className="ui-segmented">
      {options.map((option) => (
        <button key={option.value} {...radioOf(option.value)} className="ui-segment">
          {option.label}
        </button>
      ))}
    </div>
  );
}
