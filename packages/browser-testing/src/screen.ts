import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { Page } from "@playwright/test";
import { brokenAccessibilityRules } from "./accessibility.ts";

// The appearances of the window, the system's light then its dark (docs/decisions.md, "The redesign
// on Prune A, lot 12", P-1): every screen is checked and kept in both.
const THEMES = ["light", "dark"] as const;

/** The size of a window, in points. */
export interface WindowSize {
  readonly width: number;
  readonly height: number;
}

// The window of the Mac application at its default size; a Mac application has no phone layout
// (docs/decisions.md, "The redesign on Prune A, lot 12", P-12). The height only sets what is seen
// without scrolling: the screenshot takes the whole page.
const MAIN_WINDOW: WindowSize = { width: 1280, height: 800 };

/**
 * A screen as a test shows it: `home` and `empty` give the files `home-empty-light-*.png` and
 * `home-empty-dark-*.png`.
 */
export interface ScreenState {
  readonly screen: string;
  readonly state: string;
}

/** The name of a screen in a state, in a message and at the start of the name of its files. */
export function nameOfScreen(shown: ScreenState): string {
  return `${shown.screen}-${shown.state}`;
}

// A PNG file starts with its signature and the length and the name of its first chunk, which
// opens on the width of the image, in pixels, as four bytes.
const PLACE_OF_THE_WIDTH_IN_A_PNG = 16;

/** The width of a PNG image in pixels, read from its header. */
export function widthOfPng(image: Buffer): number {
  return image.readUInt32BE(PLACE_OF_THE_WIDTH_IN_A_PNG);
}

interface Screenshot {
  readonly file: string;
  readonly image: Buffer;
}

/**
 * Fails when the page is not as wide as asked: a screen checked or kept at another width than
 * the one its file names would prove nothing about that width.
 */
async function requireWidth(page: Page, asked: number, shown: ScreenState): Promise<void> {
  const width = await page.evaluate(() => window.innerWidth);
  if (width !== asked) {
    throw new Error(
      `The page is ${width} wide, not ${asked}, while the screen ${nameOfScreen(shown)} is checked and kept at the width ${asked}.`,
    );
  }
}

/**
 * Checks the accessibility of the page as it is and keeps it as screenshots, whole, at the width
 * of the window (the main window's unless another is given, the window Réglages'),
 * `<screen>-<state>-<theme>-<width>.png` in the folder, in the system's light then in
 * its dark (`prefers-color-scheme`), then gives the page back at the size and in the appearance it
 * had. It fails if the page does not have the asked width when the rules are checked or once the
 * screenshot is taken. A screen that breaks a rule in an appearance at a width fails with each rule
 * and each element, and leaves no screenshot. The journeys and the component tests of the screens
 * both keep their screens through this, so that none is kept unchecked and all are named the same
 * way.
 */
export async function checkAndKeepScreenIn(
  folder: string,
  page: Page,
  shown: ScreenState,
  viewport: WindowSize = MAIN_WINDOW,
): Promise<void> {
  const sizeBefore = page.viewportSize();
  const themeBefore = await page.evaluate(() =>
    window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light",
  );
  const screenshots: Screenshot[] = [];
  const failures: string[] = [];
  for (const theme of THEMES) {
    await page.emulateMedia({ colorScheme: theme });
    await page.setViewportSize(viewport);
    await requireWidth(page, viewport.width, shown);
    const broken = await brokenAccessibilityRules(page);
    if (broken.length > 0) {
      failures.push(`In ${theme}, at the width ${viewport.width}:`, ...broken);
    }
    screenshots.push({
      file: join(folder, `${nameOfScreen(shown)}-${theme}-${viewport.width}.png`),
      image: await page.screenshot({ fullPage: true }),
    });
    await requireWidth(page, viewport.width, shown);
  }
  await page.emulateMedia({ colorScheme: themeBefore });
  if (sizeBefore !== null) {
    await page.setViewportSize(sizeBefore);
  }
  if (failures.length > 0) {
    throw new Error(
      [`The screen ${nameOfScreen(shown)} breaks accessibility rules.`, ...failures].join("\n"),
    );
  }
  await mkdir(folder, { recursive: true });
  for (const screenshot of screenshots) {
    await writeFile(screenshot.file, screenshot.image);
  }
}
