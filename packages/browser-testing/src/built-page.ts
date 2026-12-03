import { test as base } from "@playwright/test";
import { preview } from "vite";
import { POLICY_OF_THE_PAGE } from "./page-policy.ts";
import { failOnPolicyViolations, recordPolicyViolations } from "./policy-violations.ts";

const LOOPBACK = "127.0.0.1";

/**
 * The `test` of the tests of one built page (the gallery of the components, the stage of the
 * screens), from the Vite configuration that built it. Each process that runs tests serves the
 * built files itself, on the loopback alone and on a free port the system picks, under the policy
 * of the page of the product, and stops serving when its tests are done. Its page records what
 * the browser refuses under that policy, and the test fails at its end on anything no check has
 * reported before. The address is given by `addressOfThePage` to the harness that opens the page,
 * which keeps it to itself: neither exported nor left in the environment, so that a test opens
 * the page through that harness and is checked.
 */
export function testOfABuiltPage(viteConfiguration: string) {
  let address: string | undefined;
  const test = base.extend<object, { readonly servedPage: undefined }>({
    servedPage: [
      // biome-ignore lint/correctness/noEmptyPattern: Playwright reads the fixtures a fixture needs from this pattern, and this one needs none.
      async ({}, use) => {
        const server = await preview({
          configFile: viteConfiguration,
          logLevel: "silent",
          preview: {
            host: LOOPBACK,
            port: 0,
            strictPort: true,
            headers: { "Content-Security-Policy": POLICY_OF_THE_PAGE },
          },
        });
        const listening = server.httpServer.address();
        if (listening !== null && typeof listening !== "string") {
          address = `http://${LOOPBACK}:${listening.port}/`;
        }
        await use(undefined);
        address = undefined;
        await server.close();
      },
      { scope: "worker", auto: true },
    ],
    page: async ({ page }, use) => {
      await recordPolicyViolations(page);
      await use(page);
      failOnPolicyViolations(page, "The test");
    },
  });
  const addressOfThePage = (): string => {
    if (address === undefined) {
      throw new Error("The page is not served: the server of this process has no port.");
    }
    return address;
  };
  return { test, addressOfThePage };
}
