import type { ReactElement } from "react";
import type { Icon } from "../icons.tsx";
import { Menu, type MenuItem } from "../menu/menu.tsx";
import { useRadioGroup } from "../radio-group/radio-group.ts";
import { TriggerLook } from "../trigger/trigger.tsx";

/**
 * The menu a way opens, rather than being chosen at once: the months of the first way of
 * "Période", which names the month chosen. Choosing an entry is its owner's: it chooses the way.
 */
export type SegmentMenu = {
  /** What the segment opens, for assistive technology, with the way shown: "Mois : Novembre". */
  readonly name: string;
  readonly items: readonly MenuItem[];
  readonly onChoose: (value: string) => void;
};

export type SwitchOption = {
  readonly value: string;
  readonly label: string;
  /** An icon before the label. */
  readonly icon?: Icon;
  /** A way chosen from a menu its segment opens, its icon left out. */
  readonly menu?: SegmentMenu;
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
 * checked. The tabs (`Tabs`) look the same and keep their own role. A way chosen from a menu
 * (`SwitchOption.menu`) is a segment that opens it, raised while its way is the one chosen.
 */
export function Segmented({
  label,
  options,
  size = SegmentedSize.Medium,
  ...choice
}: SegmentedProps): ReactElement {
  const radios = options.filter((option) => option.menu === undefined);
  const { group, radioOf } = useRadioGroup({
    ...choice,
    label,
    values: radios.map((option) => option.value),
  });
  const drawn = radios.map(({ value, label: optionLabel, icon: OptionIcon }) => (
    <button key={value} {...radioOf(value)} className="ui-segment">
      {OptionIcon === undefined ? null : <OptionIcon />}
      {optionLabel}
    </button>
  ));
  if (radios.length === options.length) {
    return (
      <div {...group} className="ui-segmented" data-size={size}>
        {drawn}
      </div>
    );
  }
  // A way chosen from a menu is a menu button, which a group of radios may not hold: the control
  // is a group named by its label, the menus first, then the radios of the other ways, a group left
  // unnamed so that the label is heard once. The segment of the way chosen is announced current.
  const chosen = choice.value ?? choice.defaultValue;
  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset is no flex container in Safari 13.1.
    <div role="group" aria-label={label} className="ui-segmented" data-size={size}>
      {options.map(({ value, label: optionLabel, menu }) =>
        menu === undefined ? null : (
          <Menu
            key={value}
            trigger={{
              look: TriggerLook.Segment,
              label: optionLabel,
              name: menu.name,
              isChecked: value === chosen,
            }}
            items={menu.items}
            onChoose={menu.onChoose}
            isAlignedOnTheStart
          />
        ),
      )}
      <span role={group.role} className="ui-segmented-radios">
        {drawn}
      </span>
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
