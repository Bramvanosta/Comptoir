import { showFocusRingsFromKeys } from "@comptoir/ui";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { BrowserRouter } from "react-router";
import { App } from "./app.tsx";
import { APPLICATION_SCREENS, type ApplicationScreen } from "./routes/screens.tsx";
import { loadTexts } from "./texts/texts.ts";
import "@comptoir/ui/fonts.css";
import "@comptoir/ui/tokens.css";
import "@comptoir/ui/components.css";
import "./page.css";

const ROOT_ID = "root";

/**
 * Renders the application in its page: its texts, its routes and the focus rings shown from the
 * keys. The page of the product gives it its screens; the stage of the component tests is the
 * same application with its screens completed with fixtures.
 */
export async function renderApplication(
  screens: readonly ApplicationScreen[] = APPLICATION_SCREENS,
): Promise<void> {
  const root = document.getElementById(ROOT_ID);
  if (root === null) {
    throw new Error(`The page has no element with the id ${ROOT_ID}.`);
  }
  showFocusRingsFromKeys(document);
  await loadTexts();
  createRoot(root).render(
    <StrictMode>
      <BrowserRouter>
        <App screens={screens} />
      </BrowserRouter>
    </StrictMode>,
  );
}
