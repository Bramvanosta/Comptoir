import type { Page } from "@playwright/test";

declare global {
  interface Window {
    /** Given to the page by its tests: takes what the page was refused by its policy. */
    comptoirReportPolicyViolation?: (violation: string) => void;
  }
}

/** What each recorded page was refused by its policy and no check has reported yet. */
const refusedByThePolicy = new WeakMap<Page, string[]>();

/**
 * Records, from now on and in every document the page opens, what the browser refuses under the
 * Content-Security-Policy of the page: the directive, then the blocked source.
 */
export async function recordPolicyViolations(page: Page): Promise<void> {
  const refused: string[] = [];
  refusedByThePolicy.set(page, refused);
  await page.exposeFunction("comptoirReportPolicyViolation", (violation: string) => {
    refused.push(violation);
  });
  // Runs in the page before its own scripts.
  await page.addInitScript(() => {
    document.addEventListener("securitypolicyviolation", (event) => {
      window.comptoirReportPolicyViolation?.(`${event.effectiveDirective}: ${event.blockedURI}`);
    });
  });
}

/** Whether the page records what its policy refuses: a page of Playwright's own `test` does not. */
export function recordsPolicyViolations(page: Page): boolean {
  return refusedByThePolicy.has(page);
}

/**
 * Fails when the page was refused something by its policy that no check has reported yet, with
 * each directive and blocked source, under a first line that names the subject: `The view
 * button-primary`, `The test`.
 */
export function failOnPolicyViolations(page: Page, subject: string): void {
  const refused = refusedByThePolicy.get(page)?.splice(0) ?? [];
  if (refused.length > 0) {
    throw new Error(
      [`${subject} breaks the Content-Security-Policy of the page.`, ...refused].join("\n"),
    );
  }
}
