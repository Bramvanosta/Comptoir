import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { nameOfScreen, type ScreenState } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";
import type * as PdfJs from "pdfjs-dist";
import { SCREENSHOTS_FOLDER } from "./screen.ts";

const resolve = createRequire(import.meta.url).resolve;

const NO_MARGIN = { top: "0", right: "0", bottom: "0", left: "0" } as const;

/** The paper a page is printed on, without margins, as the window prints (Tauri gives WKWebView
 * none): the printed page holds its own. */
export const Paper = {
  /** A sheet of A4, which the screenshots are of. */
  A4: { format: "A4", margin: NO_MARGIN, printBackground: true },
  /**
   * The smallest page WebKit gives the window: it shrinks the paper by 1.25, so an A4 sheet is
   * about 197 by 278 mm of the page's CSS and a US Letter one 202 by 262; the narrower and the
   * shorter of both.
   */
  SmallestOfTheWindow: {
    width: "197mm",
    height: "262mm",
    margin: NO_MARGIN,
    printBackground: true,
  },
} as const;

// The scale the pages are drawn at for their screenshot: an A4 page about 900 pixels wide.
const DRAWN_SCALE = 1.5;

/**
 * The page as the browser prints it, in a PDF of A4 pages, read back with pdf.js (`pdfjs-dist`) in
 * a page of its own: the text of each page, in its order, and the pages drawn one under the other,
 * kept as `<screen>-<state>-light-a4.png` beside the screenshots of the journeys (the state names
 * another paper). The PDF is never
 * written to disk; pdf.js runs in the browser, so nothing is drawn by Node.
 */
export async function printedPages(
  page: Page,
  shown: ScreenState,
  paper: (typeof Paper)[keyof typeof Paper] = Paper.A4,
): Promise<string[]> {
  return pagesOfAPdf(page, await page.pdf(paper), shown);
}

/**
 * The pages of a PDF, read with pdf.js in a page of its own beside `page`: the text of each page,
 * in its order, and the pages drawn one under the other, kept as `<screen>-<state>-light-a4.png`
 * beside the screenshots of the journeys, as `printedPages` keeps those it prints.
 */
export async function pagesOfAPdf(page: Page, pdf: Buffer, shown: ScreenState): Promise<string[]> {
  const [library, worker] = await Promise.all([
    readFile(resolve("pdfjs-dist/build/pdf.min.mjs"), "utf8"),
    readFile(resolve("pdfjs-dist/build/pdf.worker.min.mjs"), "utf8"),
  ]);
  const reader = await page.context().newPage();
  try {
    await reader.setContent("<!doctype html><html lang='fr'><body></body></html>");
    // The module of pdf.js leaves its library on `globalThis.pdfjsLib` once it has run.
    await reader.addScriptTag({ content: library, type: "module" });
    await reader.waitForFunction(() => "pdfjsLib" in globalThis);
    const texts = await reader.evaluate(readThePdf, {
      worker,
      data: pdf.toString("base64"),
      scale: DRAWN_SCALE,
    });
    await mkdir(SCREENSHOTS_FOLDER, { recursive: true });
    await writeFile(
      join(SCREENSHOTS_FOLDER, `${nameOfScreen(shown)}-light-a4.png`),
      await reader.screenshot({ fullPage: true }),
    );
    return texts;
  } finally {
    await reader.close();
  }
}

declare global {
  /** What the module of pdf.js leaves on the page it ran in. */
  var pdfjsLib: typeof PdfJs | undefined;
}

type Reading = {
  readonly worker: string;
  readonly data: string;
  readonly scale: number;
};

/** In the page, pdf.js loaded: draws each page on a canvas and gives its text. */
async function readThePdf({ worker, data, scale }: Reading): Promise<string[]> {
  const pdfjs = globalThis.pdfjsLib;
  if (pdfjs === undefined) {
    throw new Error("pdf.js is not loaded in the page.");
  }
  pdfjs.GlobalWorkerOptions.workerSrc = URL.createObjectURL(
    new Blob([worker], { type: "text/javascript" }),
  );
  const bytes = Uint8Array.from(atob(data), (character) => character.charCodeAt(0));
  const document_ = await pdfjs.getDocument({ data: bytes }).promise;
  const texts: string[] = [];
  document.body.style.margin = "0";
  document.body.style.background = "#888888";
  for (let number = 1; number <= document_.numPages; number += 1) {
    const pdfPage = await document_.getPage(number);
    const viewport = pdfPage.getViewport({ scale });
    const canvas = document.createElement("canvas");
    canvas.width = Math.floor(viewport.width);
    canvas.height = Math.floor(viewport.height);
    canvas.style.display = "block";
    canvas.style.margin = "16px auto";
    document.body.append(canvas);
    await pdfPage.render({ canvas, viewport }).promise;
    const content = await pdfPage.getTextContent();
    texts.push(
      content.items
        .map((item) => ("str" in item ? item.str : ""))
        .join(" ")
        .replace(/\s+/gu, " ")
        .trim(),
    );
  }
  return texts;
}
