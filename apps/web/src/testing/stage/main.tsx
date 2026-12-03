import { createRoot } from "react-dom/client";
import { renderApplication } from "../../render-application.tsx";
import { APPLICATION_SCREENS } from "../../routes/screens.tsx";
import { AREA_FIXTURES, BARE_FIXTURE, fixtureAt } from "./fixtures.tsx";

declare global {
  interface Window {
    /** Given by a component test before the page loads: the screens of no area alone. */
    comptoirStageWithoutScreensOfAreas?: boolean;
  }
}

// The stage of the component tests of the screens: the application itself, with its providers and
// its routes, built apart from the product and never shipped. A test opens a screen at its path
// and answers the commands (see ../stage.ts). At the paths of its fixtures it shows a screen that
// breaks a rule on purpose, for the tests of its own checks, and its screens complete those of the
// application with a screen of each area, in the frame, and a bare screen, without it.
const fixture = fixtureAt(window.location.pathname);
if (fixture === undefined) {
  const screens = [...APPLICATION_SCREENS, ...AREA_FIXTURES, BARE_FIXTURE];
  await renderApplication(
    window.comptoirStageWithoutScreensOfAreas === true
      ? screens.filter((screen) => screen.area === undefined)
      : screens,
  );
} else {
  // A fixture screen, at a path of the stage alone (see ./fixture-paths.ts).
  const root = document.getElementById("root");
  if (root !== null) {
    createRoot(root).render(fixture);
  }
}
