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
import { desktopApi } from "../api/desktop-client.ts";
import { Created, creationAsked } from "../creation/creation-asked.ts";
import { ScenarioChosenProvider } from "../forecast/scenario-chosen.tsx";
import { useAskedListing } from "../listing/asked-listing.ts";
import { StationPreferencesProvider } from "../profitability/station-preferences.tsx";
import { CREATES_A_RECIPE } from "../recipes/creates-a-recipe.ts";
import { PendingRemovalsBanner } from "../removal/pending-removal.tsx";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import type { ApplicationScreen } from "../routes/screens.tsx";
import { UpdateCard, useReadyUpdate } from "../updates/update-card.tsx";
import { GoTo } from "./go-to.tsx";
import { MenuItemsProvider, useMenuItem } from "./menu-events.tsx";
import { MenuItem } from "./menu-items.ts";
import { areaAt, entriesWithAScreen, isSplitAt } from "./navigation.ts";
import { ScreenHistoryProvider } from "./screen-history.tsx";
import { ReadTheSidebarAgain } from "./sidebar-read.ts";
import { GiveSubEntries, type SubEntriesOfAnArea } from "./sidebar-sub-entries.tsx";
import "./shell.css";

const CONTENT_ID = "contenu";

export type ShellProps = {
  /** The screens of the application, which say which entries show and which one is current. */
  readonly screens: readonly ApplicationScreen[];
  /** The screen to show, for a frame outside the routes: the screen of the route otherwise. */
  readonly children?: ReactNode;
};

/**
 * The items of the menu bar that apply on every screen: Nouvelle recette (the list of recipes on
 * the creation of one), Nouvel article (Articles on the creation of one), Nouvelle recette depuis
 * une photo, and the areas of Présentation. Réglages is the shell's: it opens its own window.
 */
function ItemsOfEveryScreen(): null {
  const navigate = useNavigate();
  useMenuItem(MenuItem.NewRecipe, () => void navigate(Path.Home, { state: CREATES_A_RECIPE }));
  useMenuItem(
    MenuItem.NewArticle,
    () => void navigate(Path.Purchasing, { state: creationAsked(Created.Article) }),
  );
  useMenuItem(MenuItem.RecipeFromAPhoto, () => void navigate(Path.RecipeFromAPhoto));
  useMenuItem(MenuItem.Recipes, () => void navigate(Path.Home));
  useMenuItem(MenuItem.Purchasing, () => void navigate(Path.Purchasing));
  useMenuItem(MenuItem.Profitability, () => void navigate(Path.Channels));
  useMenuItem(MenuItem.Activity, () => void navigate(Path.Activity));
  return null;
}

// What the core writes of a count of nothing: the entry then shows no pill.
const NONE = "0";

/**
 * What the frame shows of the read of the sidebar: the name of the venue, none until it is read,
 * while the venue has none, and when the read fails; and the pill of Activité, the number of the
 * requests waiting as the core writes it, none at zero. Read once the frame shows, again each time
 * the database changes, so that a name typed on Établissement and a request the assistant asks
 * follow, and at once when a screen asks (`readAgain`).
 */
function useSidebarOfTheFrame(): {
  readonly venue: string | undefined;
  readonly waiting: string | undefined;
  readonly readAgain: () => void;
} {
  const sidebar = useAskedListing(() => desktopApi.readSidebar());
  const waiting = sidebar.listed?.activity.requestsShown;
  return {
    venue: sidebar.listed?.venueName ?? undefined,
    waiting: waiting === NONE ? undefined : waiting,
    readAgain: sidebar.readAgain,
  };
}

/** Whether a right click on this element keeps WebKit's menu: in a field, to cut, copy or paste. */
function keepsTheMenuOfWebKit(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    target.closest("input, textarea, [contenteditable]:not([contenteditable='false'])") !== null
  );
}

/**
 * Keeps WebKit's own menu (Recharger, Inspecter l'élément) from a right click on the window, but
 * in a field; a card that has its own menu shows it in its place.
 */
function useNoWebKitMenu(): void {
  useEffect(() => {
    const onContextMenu = (event: globalThis.MouseEvent): void => {
      if (!keepsTheMenuOfWebKit(event.target)) {
        event.preventDefault();
      }
    };
    window.addEventListener("contextmenu", onContextMenu);
    return () => window.removeEventListener("contextmenu", onContextMenu);
  }, []);
}

/** The link of an entry of the sidebar, the router's. */
function RouterLink({ href, children, ...link }: SidebarLinkProps): ReactElement {
  return (
    <Link to={href} {...link}>
      {children}
    </Link>
  );
}

/**
 * The frame of every screen, Prune A's window: the sidebar, with the name of the product, the
 * venue's under it once it has one, and the entries of the areas that have a screen, then the screen in the one `main` of the page, its
 * toolbar on top, with the layer of what opens over it last. The sidebar comes first in the page,
 * as it does to the eye, so a link before it takes the keyboard straight to the screen. The entry
 * of the area of the screen is current, with the sub-entries its screen gives (the categories of
 * the list of recipes), the one the screen shows current in its place; Activité carries the pill
 * of the requests waiting, which a screen may read again at once. A screen is shown in a
 * `Content`, but one that lays out its own, its content beside its inspector. The banner of a removal not
 * sent yet lies over the bottom of the screen, whichever screen it was asked on. "Aller à" (⌘K)
 * opens over the content, from any screen. The sidebar is hidden while there is no entry. The
 * items of the menu bar run what the screen shown does for them, and WebKit's own menu never shows
 * on a right click but in a field. Once an update is downloaded, its card sits at the foot of the
 * sidebar. The preferences of the station that the costs read, the parts counted and the channel, are read
 * once for every screen, and changed from a screen or from Présentation; so is the scenario the
 * screens of Prévisionnel read, chosen from any of them.
 */
export function Shell({ screens, children }: ShellProps): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const current = areaAt(screens, pathname);
  const isSplit = children === undefined && isSplitAt(screens, pathname);
  const content = useRef<HTMLElement>(null);
  const ready = useReadyUpdate();
  const { venue, waiting, readAgain } = useSidebarOfTheFrame();
  const [given, setGiven] = useState<SubEntriesOfAnArea | undefined>(undefined);
  const subEntries = given !== undefined && given.area === current ? given : undefined;
  const entries: readonly SidebarEntry[] = entriesWithAScreen(screens).map((entry) => ({
    id: entry.area,
    label: t(entry.label),
    href: entry.path,
    icon: entry.icon,
    ...(entry.area === subEntries?.area ? { subEntries: subEntries.subEntries } : {}),
    ...(entry.area === Area.Activity && waiting !== undefined ? { pill: waiting } : {}),
  }));

  useNoWebKitMenu();

  function skipToContent(event: MouseEvent<HTMLAnchorElement>): void {
    event.preventDefault();
    content.current?.focus();
  }

  return (
    <MenuItemsProvider>
      <ItemsOfEveryScreen />
      <StationPreferencesProvider>
        <ScenarioChosenProvider>
          <ScreenHistoryProvider>
            <div className="shell" data-empty={entries.length === 0 ? "" : undefined}>
              <a className="shell-skip" href={`#${CONTENT_ID}`} onClick={skipToContent}>
                {t("navigation.skipToContent")}
              </a>
              <Window>
                <Sidebar
                  label={t("navigation.name")}
                  name={t("productName")}
                  {...(venue === undefined ? {} : { venue })}
                  entries={entries}
                  {...(current === undefined ? {} : { current })}
                  {...(subEntries?.current === undefined
                    ? {}
                    : { currentSubEntry: subEntries.current })}
                  link={RouterLink}
                  {...(ready === undefined ? {} : { foot: <UpdateCard ready={ready} /> })}
                />
                <Main id={CONTENT_ID} tabIndex={-1} ref={content}>
                  <OverlayLayer>
                    <PendingRemovalsBanner content={content}>
                      <GiveSubEntries.Provider value={setGiven}>
                        <ReadTheSidebarAgain.Provider value={readAgain}>
                          {isSplit ? <Outlet /> : <Content>{children ?? <Outlet />}</Content>}
                        </ReadTheSidebarAgain.Provider>
                      </GiveSubEntries.Provider>
                    </PendingRemovalsBanner>
                    <GoTo />
                  </OverlayLayer>
                </Main>
              </Window>
            </div>
          </ScreenHistoryProvider>
        </ScenarioChosenProvider>
      </StationPreferencesProvider>
    </MenuItemsProvider>
  );
}
