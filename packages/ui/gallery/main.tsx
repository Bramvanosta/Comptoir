import type { ReactElement } from "react";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { OverlayLayer, showFocusRingsFromKeys } from "../src/index.ts";
import { nameOfView, THEME_PARAMETER, Theme, VIEW_ATTRIBUTE, VIEW_PARAMETER } from "./view.ts";
import { VIEWS, type View } from "./views.tsx";
import "../src/fonts.css";
import "../src/tokens.css";
import "../src/components.css";
import "./gallery.css";

const ROOT_ID = "root";

/** One view alone on the page, under its name; its element holds the view and nothing else. */
function ShownView({ view }: { readonly view: View }): ReactElement {
  const name = nameOfView(view);
  return (
    <main>
      <OverlayLayer>
        <h1>{name}</h1>
        <div {...{ [VIEW_ATTRIBUTE]: name }}>{view.render()}</div>
      </OverlayLayer>
    </main>
  );
}

/** The index of the gallery: a link to each view. */
function Index(): ReactElement {
  return (
    <main>
      <h1>Galerie des composants</h1>
      <ul>
        {VIEWS.map(nameOfView).map((name) => (
          <li key={name}>
            <a href={`?${VIEW_PARAMETER}=${name}`}>{name}</a>
          </li>
        ))}
      </ul>
    </main>
  );
}

function Gallery(): ReactElement {
  const parameters = new URLSearchParams(window.location.search);
  if (parameters.get(THEME_PARAMETER) === Theme.Dark) {
    document.documentElement.dataset["theme"] = Theme.Dark;
  }
  const asked = parameters.get(VIEW_PARAMETER);
  if (asked === null) {
    return <Index />;
  }
  const view = VIEWS.find((declared) => nameOfView(declared) === asked);
  if (view === undefined) {
    throw new Error(`The gallery has no view ${asked}.`);
  }
  return <ShownView view={view} />;
}

const root = document.getElementById(ROOT_ID);
if (root === null) {
  throw new Error(`The page has no element with the id ${ROOT_ID}.`);
}
/**
 * The faces the stylesheets declare, loaded before anything is drawn: a view first drawn in the
 * fallback font and redrawn when its font arrives does not always end with the same pixels (a
 * text in a box drawn apart from the page keeps what was beside its letters), and a reference is
 * compared exactly.
 */
async function fontsLoaded(): Promise<void> {
  await Promise.all([...document.fonts].map((face) => face.load()));
}

await fontsLoaded();
showFocusRingsFromKeys(document);
createRoot(root).render(
  <StrictMode>
    <Gallery />
  </StrictMode>,
);
