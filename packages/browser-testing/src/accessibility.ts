import { AxeBuilder } from "@axe-core/playwright";
import type { Page } from "@playwright/test";

// The rules of axe a page is held to: WCAG 2.0, 2.1 and 2.2 at the levels A and AA, as axe
// tags them (it has no tag for 2.2 at the level A, which brings it no rule), and axe's best
// practices. None is disabled.
const ACCESSIBILITY_RULES = [
  "wcag2a",
  "wcag2aa",
  "wcag21a",
  "wcag21aa",
  "wcag22aa",
  "best-practice",
] as const;

/**
 * The accessibility rules the page breaks as it is: one line per rule (its id and what it asks),
 * followed by one line per element that breaks it (its selector). The one check of the journeys
 * and of the component tests, so that a screen and a component are held to the same rules.
 */
export async function brokenAccessibilityRules(page: Page): Promise<string[]> {
  const { violations } = await new AxeBuilder({ page })
    .withTags([...ACCESSIBILITY_RULES])
    .analyze();
  return violations.flatMap((violation) => [
    `${violation.id}: ${violation.help}`,
    ...violation.nodes.map((element) => `  ${element.target.flat().join(" ")}`),
  ]);
}
