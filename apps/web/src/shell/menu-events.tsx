import {
  createContext,
  type ReactElement,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import type { ScreenAction } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { ACTION_OF, CHECK_OF, MENU_ITEM_EVENT, type MenuItem } from "./menu-items.ts";

/** The id of the item an event of the menus carries, or nothing for another event. */
export function chosenItemOf(event: Event): string | undefined {
  return event instanceof CustomEvent && typeof event.detail === "string"
    ? event.detail
    : undefined;
}

/** Calls `onChosen` with the id of each item chosen in a menu, until what it returns is called. */
export function listenToTheMenus(onChosen: (id: string) => void): () => void {
  const listener = (event: Event): void => {
    const id = chosenItemOf(event);
    if (id !== undefined) {
      onChosen(id);
    }
  };
  window.addEventListener(MENU_ITEM_EVENT, listener);
  return () => window.removeEventListener(MENU_ITEM_EVENT, listener);
}

/** What a screen does for an item, kept by the frame while the screen is shown. */
type Doing = {
  readonly item: MenuItem;
  readonly run: { readonly current: (() => void) | undefined };
  /** Whether the screen shows what the item opens, which checks an item that takes a check. */
  readonly isChecked: boolean;
};

type MenuItems = {
  readonly add: (doing: Doing) => void;
  readonly remove: (doing: Doing) => void;
};

const MenuItemsOfTheScreens = createContext<MenuItems | undefined>(undefined);

/**
 * The actions applying, in the order of the core's words, each once: those of the items the
 * screens do, then those that check the items they say are checked.
 */
function applyingOf(doings: readonly Doing[]): readonly ScreenAction[] {
  const applying = new Set([
    ...doings.map(({ item }) => ACTION_OF[item]),
    ...doings.filter(({ isChecked }) => isChecked).map(({ item }) => CHECK_OF[item]),
  ]);
  return [...Object.values(ACTION_OF), ...Object.values(CHECK_OF)].filter((action) =>
    applying.has(action),
  );
}

/**
 * The menus on the window's side: an item chosen in the menu bar runs what the screen shown does
 * for it, the one mounted last when two do; an item no screen does is left alone. The shell is
 * told which items that wait for a screen apply each time that changes, and greys the others; at
 * first none applies, as the shell builds them. An item that takes a check is told again once
 * chosen, since macOS turns its mark itself on a click.
 */
export function MenuItemsProvider({ children }: { readonly children: ReactNode }): ReactElement {
  const doings = useRef<Doing[]>([]);
  const [applying, setApplying] = useState<readonly ScreenAction[]>([]);
  const told = useRef<readonly ScreenAction[]>([]);

  const settle = useCallback(() => {
    setApplying((before) => {
      const now = applyingOf(doings.current);
      return now.join() === before.join() ? before : now;
    });
  }, []);
  const items = useMemo<MenuItems>(
    () => ({
      add: (doing) => {
        doings.current = [...doings.current, doing];
        settle();
      },
      remove: (doing) => {
        doings.current = doings.current.filter((kept) => kept !== doing);
        settle();
      },
    }),
    [settle],
  );

  useEffect(() => {
    if (applying.join() === told.current.join()) {
      return;
    }
    told.current = applying;
    // A menu the shell could not change has nothing to say on the screen.
    desktopApi.enableMenuItems(applying).catch(() => undefined);
  }, [applying]);

  useEffect(
    () =>
      listenToTheMenus((id) => {
        [...doings.current]
          .reverse()
          .find(({ item }) => item === id)
          ?.run.current?.();
        if (id in CHECK_OF) {
          desktopApi.enableMenuItems(told.current).catch(() => undefined);
        }
      }),
    [],
  );

  return <MenuItemsOfTheScreens.Provider value={items}>{children}</MenuItemsOfTheScreens.Provider>;
}

/**
 * Says that the screen does an item of the menu bar while it is mounted, and what: chosen in the
 * menu or by its keys, the item runs `run`, the latest given. With `run` undefined the item does
 * not apply here, and one that waits for a screen is greyed. `isChecked` says the screen shows
 * what the item opens, which checks an item that takes a check.
 */
export function useMenuItem(
  item: MenuItem,
  run: (() => void) | undefined,
  { isChecked = false }: { readonly isChecked?: boolean } = {},
): void {
  const items = useContext(MenuItemsOfTheScreens);
  const latest = useRef(run);
  useEffect(() => {
    latest.current = run;
  });
  const isDone = run !== undefined;
  useEffect(() => {
    if (items === undefined || !isDone) {
      return;
    }
    const doing: Doing = { item, run: latest, isChecked };
    items.add(doing);
    return () => items.remove(doing);
  }, [items, item, isDone, isChecked]);
}
