import type { ReactElement } from "react";
import type { Icon } from "../icons.tsx";
import { useRadioGroup } from "../radio-group/radio-group.ts";

export type SwitchOption = {
  readonly value: string;
  readonly label: string;
  /** An icon before the label. */
  readonly icon?: Icon;
};

/** The height of a segmented control: a control of a toolbar, or a small one in a panel. */
export const SegmentedSize = { Medium: "medium", Small: "small" } as const;
export type SegmentedSize = (typeof SegmentedSize)[keyof typeof SegmentedSize];

export type SegmentedProps = {
  /** What the control chooses, for assistive technology: the screen shows it otherwise. */
  readonly label: string;
  /** The ways, each named, in the order they are shown. */
  readonly options: readonly SwitchOption[];
  readonly size?: SegmentedSize;
  readonly value?: string;
  readonly defaultValue?: string;
  readonly onValueChange?: (value: string) => void;
};

/**
 * Prune A's `Segmented`: a choice between a few named ways of showing the same thing, one always
 * chosen. It shows no panel: its owner changes what the screen shows. The arrow keys move to
 * another way and choose it; assistive technology hears a group of radio buttons, the chosen one
 * checked. The tabs (`Tabs`) look the same and keep their own role.
 */
export function Segmented({
  label,
  options,
  size = SegmentedSize.Medium,
  ...choice
}: SegmentedProps): ReactElement {
  const { group, radioOf } = useRadioGroup({
    ...choice,
    label,
    values: options.map((option) => option.value),
  });
  return (
    <div {...group} className="ui-segmented" data-size={size}>
      {options.map(({ value, label: optionLabel, icon: OptionIcon }) => (
        <button key={value} {...radioOf(value)} className="ui-segment">
          {OptionIcon === undefined ? null : <OptionIcon />}
          {optionLabel}
        </button>
      ))}
    </div>
  );
}

export type TwoWaySwitchProps = Omit<SegmentedProps, "options"> & {
  /** The two ways, each named, in the order they are shown. */
  readonly options: readonly [SwitchOption, SwitchOption];
};

/** A segmented control of two ways: the mode of a recipe, its technical sheet or its editing. */
export function TwoWaySwitch(props: TwoWaySwitchProps): ReactElement {
  return <Segmented {...props} />;
}
