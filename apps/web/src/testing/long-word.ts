import type { Locator, Page } from "@playwright/test";

/** A name of one word, wider than any column of the window: an example. */
export const ONE_LONG_WORD =
  "Exempledunnomsansaucunespacequidepasselalargeurdetouteslescolonnesdelafenetreetmemelalargeurdelafenetreentieresurunecrandordinateurportablecommesurunecrandebureauquandbienmemelapoliceseraitbeaucoupplusetroitequecelledusystemeetquelafenetreseraitouverteaumaximumdesalargeurpossible";

/** The box of a text: its size, and whether what it holds goes past it. */
export type TextBox = {
  readonly width: number;
  readonly height: number;
  readonly overflows: boolean;
};

/** The box of the element that holds a text, as the page lays it out. */
export function textBoxOf(text: Locator): Promise<TextBox> {
  return text.evaluate((element) => {
    const { width, height } = element.getBoundingClientRect();
    return { width, height, overflows: element.scrollWidth > element.clientWidth };
  });
}

/** Whether the page is wider than the window, which a word that does not break would make it. */
export function isWiderThanTheWindow(page: Page): Promise<boolean> {
  return page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
}
