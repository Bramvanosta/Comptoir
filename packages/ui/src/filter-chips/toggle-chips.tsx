import type { ReactElement, Ref } from "react";
import { Badge, BadgeColour, BadgeSize } from "../badge/badge.tsx";
import type { Icon } from "../icons.tsx";

export type ToggleChip = {
  readonly value: string;
  readonly label: string;
  /**
   * The icon of what the chip turns on, on a badge of its colour while it is on, grey while it is
   * off, as Prune A's `Chip` draws the allergens of an article.
   */
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon };
};

export type ToggleChipsProps = {
  /** What the chips turn on, which names the group for assistive technology. */
  readonly label: string;
  readonly chips: readonly ToggleChip[];
  /** The values of the chips that are on. */
  readonly values: readonly string[];
  readonly onValuesChange: (values: readonly string[]) => void;
  /** The texts that describe the group, a hint or a refusal, by their identifiers. */
  readonly describedBy?: string;
  /** The first chip, for a screen that brings the focus to the group it refused. */
  readonly ref?: Ref<HTMLButtonElement>;
};

/**
 * A row of chips each turned on or off on its own, any number of them on: Prune A's `Chip` as a
 * toggle, the chip that is on on the accent. Each chip is a button pressed or not for assistive
 * technology, reached in its order with Tab and turned with Space or Enter; the group is named by
 * what the chips turn on. The values that are on keep the order of the chips.
 */
export function ToggleChips({
  label,
  chips,
  values,
  onValuesChange,
  describedBy,
  ref,
}: ToggleChipsProps): ReactElement {
  const turned = (value: string): void => {
    const isOn = values.includes(value);
    onValuesChange(
      chips
        .map((chip) => chip.value)
        .filter((one) => (one === value ? !isOn : values.includes(one))),
    );
  };
  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset draws its legend apart, which Prune A's row of chips does not.
    <div role="group" aria-label={label} aria-describedby={describedBy} className="ui-chips">
      {chips.map(({ value, label: chipLabel, badge }, at) => {
        const isOn = values.includes(value);
        return (
          <button
            key={value}
            ref={at === 0 ? ref : undefined}
            type="button"
            // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
            tabIndex={0}
            className="ui-chip"
            aria-pressed={isOn}
            data-checked={isOn ? "" : undefined}
            data-unchecked={isOn ? undefined : ""}
            data-badged={badge === undefined ? undefined : ""}
            onClick={() => turned(value)}
          >
            {badge === undefined ? null : (
              <Badge
                colour={isOn ? badge.colour : BadgeColour.Grey}
                icon={badge.icon}
                size={BadgeSize.Chip}
              />
            )}
            {chipLabel}
          </button>
        );
      })}
    </div>
  );
}
