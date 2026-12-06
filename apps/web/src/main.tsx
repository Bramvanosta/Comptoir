import { renderApplication } from "./render-application.tsx";

/**
 * Starts the application. Built for the journeys (`vite build --mode journeys`), the page sends
 * its commands to the journeys' shell that serves it; any other build leaves this out, the
 * comparison written with the literal so that Vite's replacement of the mode removes it. A
 * function rather than a top-level await, which Safari 13.1 does not have.
 */
async function start(): Promise<void> {
  if (import.meta.env.MODE === "journeys") {
    const { installJourneysRuntime } = await import("./runtime/journeys-runtime.ts");
    installJourneysRuntime(window);
  }
  await renderApplication();
}

// Read by the check of the start (public/startup-check.js), which says it when the window stays
// blank.
document.documentElement.setAttribute("data-application-ran", "");
void start();
