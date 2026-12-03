import { type HTMLAttributes, useId, useState } from "react";
import { stopOf, valueAfterKey, Walk } from "../roving/roving.ts";

export type RadioGroupChoice = {
  /** What the group chooses, for assistive technology: the screen shows it otherwise. */
  readonly label: string;
  /** The value of each choice, in the order they are shown. */
  readonly values: readonly string[];
  readonly value?: string | undefined;
  readonly defaultValue?: string | undefined;
  readonly onValueChange?: ((value: string) => void) | undefined;
};

type RadioAttributes = Pick<
  HTMLAttributes<HTMLButtonElement>,
  "role" | "id" | "aria-checked" | "tabIndex" | "onClick" | "onKeyDown"
> & {
  readonly type: "button";
  readonly "data-checked": "" | undefined;
  readonly "data-unchecked": "" | undefined;
};

export type RadioGroup = {
  /** The attributes of the element that holds the choices. */
  readonly group: { readonly role: "radiogroup"; readonly "aria-label": string };
  /** The attributes of the button of one choice. */
  readonly radioOf: (value: string) => RadioAttributes;
};

/**
 * A group of buttons of which one is checked, as the Authoring Practices' radio group: one stop
 * of the keyboard, on the checked choice; the arrows move the focus and check the choice they
 * reach, round from one end to the other; Space and a click check the choice they are on. The
 * owner draws each choice with the attributes given, the checked one marked `data-checked`, the
 * others `data-unchecked`.
 */
export function useRadioGroup({
  label,
  values,
  value,
  defaultValue,
  onValueChange,
}: RadioGroupChoice): RadioGroup {
  const [own, setOwn] = useState(defaultValue);
  const prefix = useId();
  const checked = value ?? own;
  const stop = stopOf(values, checked);
  const idOf = (of: string): string => `${prefix}radio-${of}`;
  const check = (next: string): void => {
    setOwn(next);
    if (next !== checked) {
      onValueChange?.(next);
    }
  };
  return {
    group: { role: "radiogroup", "aria-label": label },
    radioOf: (of) => {
      const isChecked = of === checked;
      return {
        type: "button",
        role: "radio",
        id: idOf(of),
        "aria-checked": isChecked,
        tabIndex: of === stop ? 0 : -1,
        "data-checked": isChecked ? "" : undefined,
        "data-unchecked": isChecked ? undefined : "",
        onClick: () => check(of),
        onKeyDown: (event) => {
          const next = valueAfterKey(event, Walk.Radios, values, of);
          if (next !== undefined) {
            document.getElementById(idOf(next))?.focus();
            check(next);
          }
        },
      };
    },
  };
}
