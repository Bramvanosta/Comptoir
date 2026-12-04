import { OverlayLayer } from "@comptoir/ui";
import {
  type MouseEvent,
  type ReactElement,
  type ReactNode,
  useEffect,
  useLayoutEffect,
  useRef,
} from "react";
import { useTranslation } from "react-i18next";
import { Link, Outlet, useLocation, useNavigate } from "react-router";
import { PendingRemovalsBanner } from "../removal/pending-removal.tsx";
import { CREATES_A_RECIPE } from "../recipes/creates-a-recipe.ts";
import { Path } from "../routes/paths.ts";
import type { ApplicationScreen } from "../routes/screens.tsx";
import { areaAt, type Entry, entriesWithAScreen } from "./navigation.ts";
import "./shell.css";

const CONTENT_ID = "contenu";

/**
 * The event the desktop shell sends the window when "Réglages…" (⌘,) is chosen in the menu of the
 * application, `OPEN_SETTINGS_EVENT` of `src-tauri/src/menu.rs`: the shell opens the Réglages.
 */
export const OPEN_SETTINGS_EVENT = "comptoir:open-settings";

/**
 * The event the desktop shell sends when "Nouvelle recette" (⌘N) is chosen in Fichier,
 * `NEW_RECIPE_EVENT` of `src-tauri/src/menu.rs`: the list of recipes opens on the creation of one.
 */
export const NEW_RECIPE_EVENT = "comptoir:new-recipe";

/**
 * The event the desktop shell sends when "Nouvelle recette depuis une photo…" (⇧⌘N) is chosen in
 * Fichier, `RECIPE_FROM_A_PHOTO_EVENT` of `src-tauri/src/menu.rs`: the screen of the photo opens.
 */
export const RECIPE_FROM_A_PHOTO_EVENT = "comptoir:recipe-from-a-photo";

/**
 * The class of the root element while the shell shows: on a phone, the root keeps clear the
 * height of the bar of the navigation (shell.css), where `revealInWindow` reads it.
 */
const SHELL_ROOT_CLASS = "shell-root";

export type ShellProps = {
  /** The screens of the application, which say which entries show and which one is current. */
  readonly screens: readonly ApplicationScreen[];
  /** The screen to show, for a frame outside the routes: the screen of the route otherwise. */
  readonly children?: ReactNode;
};

/**
 * The frame of every screen: the navigation, with the name of the product and the entries of the
 * areas that have a screen, then the screen in
 * the one `main` of the page, with the layer of what opens over it last. The navigation comes
 * first in the page, as it does to the eye on a computer, so a link before it takes the keyboard
 * straight to the screen. The entry of the area of the screen is current. The banner of a removal
 * not sent yet lies over the bottom of the screen, whichever screen it was asked on. While it
 * shows, the root element holds its class, and the bar is hidden while there is no entry.
 */
export function Shell({ screens, children }: ShellProps): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const current = areaAt(screens, pathname);
  const content = useRef<HTMLElement>(null);
  const entries = entriesWithAScreen(screens);

  const navigate = useNavigate();
  useEffect(() => {
    const opened: readonly (readonly [string, () => void])[] = [
      [OPEN_SETTINGS_EVENT, () => void navigate(Path.Settings)],
      [NEW_RECIPE_EVENT, () => void navigate(Path.Home, { state: CREATES_A_RECIPE })],
      [RECIPE_FROM_A_PHOTO_EVENT, () => void navigate(Path.RecipeFromAPhoto)],
    ];
    for (const [event, open] of opened) {
      window.addEventListener(event, open);
    }
    return () => {
      for (const [event, open] of opened) {
        window.removeEventListener(event, open);
      }
    };
  }, [navigate]);

  useLayoutEffect(() => {
    const root = document.documentElement;
    root.classList.add(SHELL_ROOT_CLASS);
    return () => root.classList.remove(SHELL_ROOT_CLASS);
  }, []);

  function skipToContent(event: MouseEvent<HTMLAnchorElement>): void {
    event.preventDefault();
    content.current?.focus();
  }

  return (
    <div className="shell">
      <a className="shell-skip" href={`#${CONTENT_ID}`} onClick={skipToContent}>
        {t("navigation.skipToContent")}
      </a>
      <nav
        className="shell-navigation"
        aria-label={t("navigation.name")}
        data-empty={entries.length === 0 ? "" : undefined}
      >
        <span className="shell-product">{t("productName")}</span>
        <ul className="shell-entries">
          {entries.map((entry) => (
            <ShellEntry key={entry.area} entry={entry} isCurrent={entry.area === current} />
          ))}
        </ul>
      </nav>
      <main className="shell-content" id={CONTENT_ID} tabIndex={-1} ref={content}>
        <OverlayLayer>
          <PendingRemovalsBanner content={content}>{children ?? <Outlet />}</PendingRemovalsBanner>
        </OverlayLayer>
      </main>
    </div>
  );
}

function ShellEntry({
  entry,
  isCurrent,
}: {
  readonly entry: Entry;
  readonly isCurrent: boolean;
}): ReactElement {
  const { t } = useTranslation();
  const Icon = entry.icon;
  return (
    <li className="shell-entry" data-area={entry.area}>
      <Link to={entry.path} aria-current={isCurrent ? "page" : undefined}>
        <Icon />
        {t(entry.label)}
      </Link>
    </li>
  );
}
