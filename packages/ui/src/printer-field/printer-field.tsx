import type { ReactElement } from "react";
import { PrinterIcon } from "../icons.tsx";
import { Select } from "../select/select.tsx";

/** A printer the core lists: its name, and whether it is the default one of the system. */
export type PrinterOffered = {
  readonly name: string;
  readonly isDefault: boolean;
};

export type PrinterFieldProps = {
  readonly label: string;
  /** The printers as the core lists them, the default one first. */
  readonly printers: readonly PrinterOffered[];
  /** The printer chosen, by its name; the default one while none is. */
  readonly value?: string;
  readonly onValueChange: (printer: string) => void;
  /** Why the printer is refused, the core's sentence: a printer the system no longer lists. */
  readonly error?: string;
  readonly disabled?: boolean;
};

/**
 * The printer chosen: the one named while the core lists it, else the default one, else the
 * first; none when the core lists no printer.
 */
export function printerChosen(
  printers: readonly PrinterOffered[],
  value: string | undefined,
): string | undefined {
  const named = printers.find((printer) => printer.name === value);
  const chosen = named ?? printers.find((printer) => printer.isDefault) ?? printers[0];
  return chosen?.name;
}

/**
 * The field "Imprimante" of the sheet "Imprimer": a `PopUpButton` of the printers with the printer
 * icon, as wide as the printer it shows, the default one chosen when the sheet opens
 * (`AL-imprimer-*`). Without a printer it has nothing to open and is disabled.
 */
export function PrinterField({
  label,
  printers,
  value,
  onValueChange,
  error,
  disabled = false,
}: PrinterFieldProps): ReactElement {
  const chosen = printerChosen(printers, value);
  return (
    <Select
      label={label}
      options={printers.map(({ name }) => ({ value: name, label: name }))}
      icon={PrinterIcon}
      isFitted
      disabled={disabled}
      onValueChange={onValueChange}
      {...(chosen === undefined ? {} : { value: chosen })}
      {...(error === undefined ? {} : { error })}
    />
  );
}
