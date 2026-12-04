import {
  Content,
  Main,
  OverlayLayer,
  Sidebar,
  type SidebarEntry,
  type SidebarLinkProps,
  Window,
} from "@comptoir/ui";
import {
  type MouseEvent,
  type ReactElement,
  type ReactNode,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { Link, Outlet, useLocation, useNavigate } from "react-router";
import { CREATES_A_RECIPE } from "../recipes/creates-a-recipe.ts";
import { PendingRemovalsBanner } from "../removal/pending-removal.tsx";
import { Path } from "../routes/paths.ts";
import type { ApplicationScreen } from "../routes/screens.tsx";
import { GoTo } from "./go-to.tsx";
import { areaAt, entriesWithAScreen, isSplitAt } from "./navigation.ts";
import { ScreenHistoryProvider } from "./screen-history.tsx";
import { GiveSubEntries, type SubEntriesOfAnArea } from "./sidebar-sub-entries.tsx";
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

export type ShellProps = {
  /** The screens of the application, which say which entries show and which one is current. */
  readonly screens: readonly ApplicationScreen[];
  /** The screen to show, for a frame outside the routes: the screen of the route otherwise. */
  readonly children?: ReactNode;
};

/** The link of an entry of the sidebar, the router's. */
function RouterLink({ href, children, ...link }: SidebarLinkProps): ReactElement {
  return (
    <Link to={href} {...link}>
      {children}
    </Link>
  );
}

/**
 * The frame of every screen, Prune A's window: the sidebar, with the name of the product and the
 * entries of the areas that have a screen, then the screen in the one `main` of the page, its
 * toolbar on top, with the layer of what opens over it last. The sidebar comes first in the page,
 * as it does to the eye, so a link before it takes the keyboard straight to the screen. The entry
 * of the area of the screen is current, with the sub-entries its screen gives (the categories of
 * the list of recipes), the one the screen shows current in its place. A screen is shown in a
 * `Content`, but one that lays out its own, its content beside its inspector. The banner of a removal not
 * sent yet lies over the bottom of the screen, whichever screen it was asked on. ⌘K opens "Aller
 * à…" over the content, from any screen. The sidebar is hidden while there is no entry.
 */
export function Shell({ screens, children }: ShellProps): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const current = areaAt(screens, pathname);
  const isSplit = children === undefined && isSplitAt(screens, pathname);
  const content = useRef<HTMLElement>(null);
  const [given, setGiven] = useState<SubEntriesOfAnArea | undefined>(undefined);
  const subEntries = given !== undefined && given.area === current ? given : undefined;
  const entries: readonly SidebarEntry[] = entriesWithAScreen(screens).map((entry) => ({
    id: entry.area,
    label: t(entry.label),
    href: entry.path,
    icon: entry.icon,
    ...(entry.isAtFoot ? { isAtFoot: true } : {}),
    ...(entry.area === subEntries?.area ? { subEntries: subEntries.subEntries } : {}),
  }));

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

  function skipToContent(event: MouseEvent<HTMLAnchorElement>): void {
    event.preventDefault();
    content.current?.focus();
  }

  return (
    <ScreenHistoryProvider>
      <div className="shell" data-empty={entries.length === 0 ? "" : undefined}>
        <a className="shell-skip" href={`#${CONTENT_ID}`} onClick={skipToContent}>
          {t("navigation.skipToContent")}
        </a>
        <Window>
          <Sidebar
            label={t("navigation.name")}
            name={t("productName")}
            entries={entries}
            {...(current === undefined ? {} : { current })}
            {...(subEntries?.current === undefined ? {} : { currentSubEntry: subEntries.current })}
            link={RouterLink}
          />
          <Main id={CONTENT_ID} tabIndex={-1} ref={content}>
            <OverlayLayer>
              <PendingRemovalsBanner content={content}>
                <GiveSubEntries.Provider value={setGiven}>
                  {isSplit ? <Outlet /> : <Content>{children ?? <Outlet />}</Content>}
                </GiveSubEntries.Provider>
              </PendingRemovalsBanner>
              <GoTo />
            </OverlayLayer>
          </Main>
        </Window>
      </div>
    </ScreenHistoryProvider>
  );
}
