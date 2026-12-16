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
import type { CountedParts, StationPreferences } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { listenToTheMenus } from "../shell/menu-events.tsx";
import { CHANNEL_MENU_ITEM } from "../shell/menu-items.ts";

/**
 * The event the main window gets when Réglages changed the parts the figures count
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

/** The parts a station that never chose them counts: every part. */
export const EVERY_PART: CountedParts = { labour: true, energy: true, workshop: true };

/** The preferences of a station that never chose them: every part counted, no channel kept. */
const NEVER_CHOSEN: StationPreferences = { countedParts: EVERY_PART, channelId: null };

/** The parts counted as a key of what a screen asks: `labour energy` (an example). */
export const keyOfCountedParts = (counted: CountedParts): string =>
  (["labour", "energy", "workshop"] as const).filter((part) => counted[part]).join(" ");

/**
 * The preferences of the station that the costs and the margins read, for every screen of the
 * frame: read from the shell once the frame shows, and again each time Réglages changed the parts
 * the figures count; the channel changed by its pop-up and "Marge sur le canal ›" of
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
        // Not read, the screens count every part and show the first channel, as on a new station.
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
 * undefined outside it. A screen that shows a cost asks the core again with the parts counted they
 * give whenever they change.
 */
export function useStationPreferences(): StationPreferencesOfTheWindow | undefined {
  return useContext(StationPreferencesOfTheFrame);
}
