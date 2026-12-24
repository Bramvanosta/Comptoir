import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";
import { PrinterField, type PrinterOffered, printerChosen } from "./printer-field.tsx";

// As the core lists them: the default one first, the system's other printers after it.
const PRINTERS: readonly PrinterOffered[] = [
  { name: "Imprimante du bureau", isDefault: true },
  { name: "Imprimante de la cuisine", isDefault: false },
  { name: "Imprimante du salon", isDefault: false },
];

it("CPT-26.20 AC1: the field shows the default printer chosen when nothing is chosen yet", () => {
  // The select names the body of the page as the container of its list, which it draws only open.
  vi.stubGlobal("document", { body: undefined });
  const markup = renderToStaticMarkup(
    createElement(PrinterField, {
      label: "Imprimante",
      printers: PRINTERS,
      onValueChange: () => undefined,
    }),
  );

  expect(markup).toContain(">Imprimante du bureau<");
  expect(markup).not.toContain(">Imprimante de la cuisine<");
  vi.unstubAllGlobals();
});

it("CPT-26.20 AC1: the default printer is chosen wherever the core lists it", () => {
  const defaultLast: readonly PrinterOffered[] = [
    { name: "Imprimante A", isDefault: false },
    { name: "Imprimante B", isDefault: true },
  ];

  expect(printerChosen(defaultLast, undefined)).toBe("Imprimante B");
  expect(printerChosen(defaultLast, "Imprimante A")).toBe("Imprimante A");
  // A printer the core no longer lists falls back to the default one.
  expect(printerChosen(defaultLast, "Imprimante du grenier")).toBe("Imprimante B");
  expect(printerChosen([], undefined)).toBeUndefined();
});
