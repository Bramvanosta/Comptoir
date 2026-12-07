import {
  createContext,
  type ReactElement,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
} from "react";
import type { StationPreferences } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { listenToTheMenus } from "../shell/menu-events.tsx";
import { CHANNEL_MENU_ITEM } from "../shell/menu-items.ts";

/**
 * The event the main window gets when Réglages changed whether the figures count labour
 * (`STATION_PREFERENCES_CHANGED_EVENT` of `src-tauri/src/desktop.rs`).
 */
export const STATION_PREFERENCES_CHANGED_EVENT = "comptoir:station-preferences-changed";

/** The preferences of the station, once read, and how a screen chooses the channel. */
export type StationPreferencesOfTheWindow = {
  /** The preferences as the shell keeps them; undefined until it answered. */
  readonly preferences: StationPreferences | undefined;
  readonly chooseChannel: (channelId: string) => void;
};

const StationPreferencesOfTheFrame = createContext<StationPreferencesOfTheWindow | undefined>(
  undefined,
);

/** The preferences of a station that never chose them: labour counted, no channel kept. */
const NEVER_CHOSEN: StationPreferences = { labour: "included", channelId: null };

/**
 * The preferences of the station that the costs and the margins read, for every screen of the
 * frame: read from the shell once the frame shows, and again each time Réglages changed whether
 * the figures count labour; the channel changed by its pop-up and "Marge sur le canal ›" of
 * Présentation, each choice kept by the shell, which answers the preferences as kept. A choice the
 * shell could not keep leaves them as they were.
 */
export function StationPreferencesProvider({
  children,
}: {
  readonly children: ReactNode;
}): ReactElement {
  const [preferences, setPreferences] = useState<StationPreferences | undefined>(undefined);

  useEffect(() => {
    let isShown = true;
    const read = (): void => {
      desktopApi.readStationPreferences().then(
        (kept) => {
          if (isShown) {
            setPreferences(kept);
          }
        },
        // Not read, the screens count labour and show the first channel, as on a new station.
        () => {
          if (isShown) {
            setPreferences((shown) => shown ?? NEVER_CHOSEN);
          }
        },
      );
    };
    read();
    window.addEventListener(STATION_PREFERENCES_CHANGED_EVENT, read);
    return () => {
      isShown = false;
      window.removeEventListener(STATION_PREFERENCES_CHANGED_EVENT, read);
    };
  }, []);

  const chooseChannel = useCallback((channelId: string) => {
    desktopApi.chooseChannel(channelId).then(setPreferences, () => undefined);
  }, []);

  useEffect(
    () =>
      listenToTheMenus((id) => {
        if (id.startsWith(CHANNEL_MENU_ITEM)) {
          chooseChannel(id.slice(CHANNEL_MENU_ITEM.length));
        }
      }),
    [chooseChannel],
  );

  const given = useMemo<StationPreferencesOfTheWindow>(
    () => ({ preferences, chooseChannel }),
    [preferences, chooseChannel],
  );
  return (
    <StationPreferencesOfTheFrame.Provider value={given}>
      {children}
    </StationPreferencesOfTheFrame.Provider>
  );
}

/**
 * The preferences of the station and the choice of the channel, for a screen in the frame;
 * undefined outside it. A screen that shows a cost asks the core again with the labour they give
 * whenever it changes.
 */
export function useStationPreferences(): StationPreferencesOfTheWindow | undefined {
  return useContext(StationPreferencesOfTheFrame);
}
