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
import type { Labour, StationPreferences } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { listenToTheMenus } from "../shell/menu-events.tsx";
import { CHANNEL_MENU_ITEM, MenuItem } from "../shell/menu-items.ts";

/** The preferences of the station, once read, and how a screen changes them. */
export type StationPreferencesOfTheWindow = {
  /** The preferences as the shell keeps them; undefined until it answered. */
  readonly preferences: StationPreferences | undefined;
  readonly chooseLabour: (labour: Labour) => void;
  readonly chooseChannel: (channelId: string) => void;
};

const StationPreferencesOfTheFrame = createContext<StationPreferencesOfTheWindow | undefined>(
  undefined,
);

/** The preferences of a station that never chose them: labour counted, no channel kept. */
const NEVER_CHOSEN: StationPreferences = { labour: "included", channelId: null };

/** The other position of the labour switch. */
export function otherLabour(labour: Labour): Labour {
  return labour === "included" ? "left_out" : "included";
}

/**
 * The preferences of the station that the costs and the margins read, for every screen of the
 * frame: read from the shell once the frame shows, then changed by the button "Main d'oeuvre", the
 * pop-up of the channel and their items of Présentation ("Avec la main d'oeuvre" ⇧⌘L, "Marge sur
 * le canal ›"), each choice kept by the shell, which answers the preferences as kept. A choice the
 * shell could not keep leaves them as they were.
 */
export function StationPreferencesProvider({
  children,
}: {
  readonly children: ReactNode;
}): ReactElement {
  const [preferences, setPreferences] = useState<StationPreferences | undefined>(undefined);
  const latest = useRef(preferences);
  useEffect(() => {
    latest.current = preferences;
  });

  useEffect(() => {
    let isShown = true;
    desktopApi.readStationPreferences().then(
      (read) => {
        if (isShown) {
          setPreferences(read);
        }
      },
      // Not read, the screens count labour and show the first channel, as on a new station.
      () => {
        if (isShown) {
          setPreferences(NEVER_CHOSEN);
        }
      },
    );
    return () => {
      isShown = false;
    };
  }, []);

  const chooseLabour = useCallback((labour: Labour) => {
    desktopApi.chooseLabour(labour).then(setPreferences, () => undefined);
  }, []);
  const chooseChannel = useCallback((channelId: string) => {
    desktopApi.chooseChannel(channelId).then(setPreferences, () => undefined);
  }, []);

  useEffect(
    () =>
      listenToTheMenus((id) => {
        if (id === MenuItem.Labour) {
          chooseLabour(otherLabour(latest.current?.labour ?? "included"));
        } else if (id.startsWith(CHANNEL_MENU_ITEM)) {
          chooseChannel(id.slice(CHANNEL_MENU_ITEM.length));
        }
      }),
    [chooseLabour, chooseChannel],
  );

  const given = useMemo<StationPreferencesOfTheWindow>(
    () => ({ preferences, chooseLabour, chooseChannel }),
    [preferences, chooseLabour, chooseChannel],
  );
  return (
    <StationPreferencesOfTheFrame.Provider value={given}>
      {children}
    </StationPreferencesOfTheFrame.Provider>
  );
}

/**
 * The preferences of the station and their choices, for a screen in the frame; undefined outside
 * it. A screen that shows a cost asks the core again with the labour they give whenever it changes.
 */
export function useStationPreferences(): StationPreferencesOfTheWindow | undefined {
  return useContext(StationPreferencesOfTheFrame);
}
