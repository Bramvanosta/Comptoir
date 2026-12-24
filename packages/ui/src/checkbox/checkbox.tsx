import { type ReactElement, useId } from "react";
import { CheckIcon } from "../icons.tsx";

export type CheckboxProps = {
  readonly label: string;
  /** What is said under the label, which describes the box for assistive technology. */
  readonly hint?: string;
  readonly checked: boolean;
  readonly onCheckedChange: (checked: boolean) => void;
};

/**
 * Prune A's box to check, its label beside it in bold and a hint under the label: a native
 * checkbox drawn as Prune A's square, its check over it once checked, so that the keyboard and
 * assistive technology know it. The label names it and the hint describes it.
 */
export function Checkbox({ label, hint, checked, onCheckedChange }: CheckboxProps): ReactElement {
  const id = useId();
  const hintId = `${id}hint`;
  return (
    <div className="ui-checkbox">
      <span className="ui-checkbox-box">
        <input
          id={id}
          type="checkbox"
          checked={checked}
          onChange={(event) => onCheckedChange(event.currentTarget.checked)}
          aria-describedby={hint === undefined ? undefined : hintId}
        />
        <CheckIcon />
      </span>
      <span className="ui-checkbox-text">
        <label htmlFor={id} className="ui-checkbox-label">
          {label}
        </label>
        {hint === undefined ? null : (
          <span id={hintId} className="ui-hint">
            {hint}
          </span>
        )}
      </span>
    </div>
  );
}
