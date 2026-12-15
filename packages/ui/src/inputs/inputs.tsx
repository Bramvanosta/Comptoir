import { type KeyboardEvent, type ReactElement, type ReactNode, type Ref, useId } from "react";
import { Button, ButtonSize, ButtonVariant } from "../button/button.tsx";
import { MinusIcon, PlusIcon, SearchIcon } from "../icons.tsx";
import { Kbd } from "../marks/marks.tsx";

/**
 * How wide a search field is: 220 points, as most toolbars draw it, 232 as the toolbar of Recettes
 * draws it in M2, or 160 beside a segmented control, as the toolbar of Activité draws it in M3.
 */
export const SearchFieldWidth = { Medium: "medium", Wide: "wide", Narrow: "narrow" } as const;
export type SearchFieldWidth = (typeof SearchFieldWidth)[keyof typeof SearchFieldWidth];

export type SearchFieldProps = {
  /** What is searched, its accessible name and its placeholder: "Chercher une recette". */
  readonly label: string;
  readonly value?: string;
  readonly defaultValue?: string;
  readonly onValueChange?: (value: string) => void;
  /** The keys that reach the field, as the Mac writes them: "⌘F". */
  readonly shortcut?: string;
  /** The field, for a screen that brings the focus to it, as its keys do. */
  readonly ref?: Ref<HTMLInputElement>;
  /** How wide the field is: 220 points by default, 232 or 160 where a screen's mockup says so. */
  readonly width?: SearchFieldWidth;
  /**
   * The list the field drives while it keeps the focus (the pattern of a combobox): its id, the id
   * of its highlighted option, and the keys that move and choose it.
   */
  readonly listbox?: {
    readonly id: string;
    readonly activeOption: string | undefined;
    readonly onKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
  };
};

/** Prune A's `SearchField`: a field that searches, its glass before it and its shortcut after it. */
export function SearchField({
  label,
  value,
  defaultValue,
  onValueChange,
  shortcut,
  ref,
  listbox,
  width = SearchFieldWidth.Medium,
}: SearchFieldProps): ReactElement {
  return (
    <span
      className="ui-search"
      data-shortcut={shortcut === undefined ? undefined : ""}
      data-width={width === SearchFieldWidth.Medium ? undefined : width}
    >
      <SearchIcon />
      <input
        ref={ref}
        type="search"
        className="ui-search-input"
        aria-label={label}
        placeholder={label}
        autoComplete="off"
        spellCheck={false}
        {...(value === undefined ? {} : { value })}
        {...(defaultValue === undefined ? {} : { defaultValue })}
        onChange={(event) => onValueChange?.(event.target.value)}
        {...(listbox === undefined
          ? {}
          : {
              role: "combobox",
              "aria-expanded": true,
              "aria-autocomplete": "list" as const,
              "aria-controls": listbox.id,
              "aria-activedescendant": listbox.activeOption,
              onKeyDown: listbox.onKeyDown,
            })}
      />
      {shortcut === undefined ? null : <Kbd>{shortcut}</Kbd>}
    </span>
  );
}

/** How the fields of a grid share its width: one column, two equal ones, or a field and its action. */
export const FieldGridColumns = {
  One: "one",
  Two: "two",
  Three: "three",
  /** A name, wider, then three settings: the settings of a channel. */
  NameAndThree: "name-and-three",
  /** A name, wider, then two settings. */
  NameAndTwo: "name-and-two",
  WithAction: "action",
} as const;
export type FieldGridColumns = (typeof FieldGridColumns)[keyof typeof FieldGridColumns];

export type FieldGridProps = {
  readonly columns?: FieldGridColumns;
  readonly children: ReactNode;
};

/** Prune A's `FieldGrid`: fields side by side, a gap apart, their controls on one line. */
export function FieldGrid({
  columns = FieldGridColumns.One,
  children,
}: FieldGridProps): ReactElement {
  return (
    <div className="ui-field-grid" data-columns={columns}>
      {children}
    </div>
  );
}

/** Which way a stepper is asked to move. */
export const StepDirection = { Down: "down", Up: "up" } as const;
export type StepDirection = (typeof StepDirection)[keyof typeof StepDirection];

export type StepperProps = {
  /** What the stepper changes, for assistive technology: "Quantité de beurre doux". */
  readonly label: string;
  /** The quantity as the core wrote it, or the field it is typed in. */
  readonly value: ReactNode;
  /** What minus and plus do, for assistive technology: "Retirer 10 g", "Ajouter 10 g". */
  readonly downLabel: string;
  readonly upLabel: string;
  /**
   * Asks for a step, the finest one when the Option key is held: the screen asks the core, which
   * writes the new quantity. The stepper never computes one: it shows the value it is given.
   */
  readonly onStep: (direction: StepDirection, isFine: boolean) => void;
  readonly isDownDisabled?: boolean;
  readonly isUpDisabled?: boolean;
};

/** Prune A's `Stepper`: a quantity between minus and plus, in a pill. */
export function Stepper({
  label,
  value,
  downLabel,
  upLabel,
  onStep,
  isDownDisabled = false,
  isUpDisabled = false,
}: StepperProps): ReactElement {
  const valueId = useId();
  const step =
    (direction: StepDirection) =>
    ({ altKey }: { readonly altKey: boolean }) =>
      onStep(direction, altKey);
  return (
    // A group of its own rather than a fieldset, which Safari 13.1 does not lay out as a flex box.
    // biome-ignore lint/a11y/useSemanticElements: a fieldset is no flex container in Safari 13.1
    <span role="group" aria-label={label} className="ui-stepper">
      <Button
        variant={ButtonVariant.Plain}
        size={ButtonSize.Small}
        isSquare
        aria-label={downLabel}
        aria-describedby={valueId}
        disabled={isDownDisabled}
        onClick={step(StepDirection.Down)}
      >
        <MinusIcon />
      </Button>
      <span id={valueId} className="ui-stepper-value" aria-live="polite">
        {value}
      </span>
      <Button
        variant={ButtonVariant.Plain}
        size={ButtonSize.Small}
        isSquare
        aria-label={upLabel}
        aria-describedby={valueId}
        disabled={isUpDisabled}
        onClick={step(StepDirection.Up)}
      >
        <PlusIcon />
      </Button>
    </span>
  );
}
