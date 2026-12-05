import {
  createContext,
  type ReactElement,
  type ReactNode,
  useContext,
  useEffect,
  useState,
} from "react";
import { NavigationType, useLocation, useNavigate, useNavigationType } from "react-router";

/** Where the window is in the history of the router: whether back and forward lead somewhere. */
export type ScreenHistory = {
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly back: () => void;
  readonly forward: () => void;
};

const History = createContext<ScreenHistory | undefined>(undefined);

/** The index of the entry the window shows, which the router keeps in the state of the history. */
function indexOfTheEntry(): number {
  const state: unknown = window.history.state;
  if (typeof state === "object" && state !== null && "idx" in state) {
    return typeof state.idx === "number" ? state.idx : 0;
  }
  return 0;
}

/**
 * Follows the history of the router, as the Finder's back and forward do: back leads to the entry
 * before, forward to the one after while the window went back from it. Going somewhere new drops
 * the entries after the current one, so forward leads nowhere then.
 */
export function ScreenHistoryProvider({
  children,
}: {
  readonly children: ReactNode;
}): ReactElement {
  const location = useLocation();
  const type = useNavigationType();
  const navigate = useNavigate();
  const [at, setAt] = useState({ index: 0, furthest: 0 });

  // biome-ignore lint/correctness/useExhaustiveDependencies: each new location is a step in the history
  useEffect(() => {
    const index = indexOfTheEntry();
    setAt((before) => ({
      index,
      furthest: type === NavigationType.Pop ? Math.max(before.furthest, index) : index,
    }));
  }, [location, type]);

  const history: ScreenHistory = {
    canGoBack: at.index > 0,
    canGoForward: at.index < at.furthest,
    back: () => void navigate(-1),
    forward: () => void navigate(1),
  };
  return <History.Provider value={history}>{children}</History.Provider>;
}

/** The history of the window, as the shell follows it. */
export function useScreenHistory(): ScreenHistory | undefined {
  return useContext(History);
}
