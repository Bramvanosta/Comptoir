import {
  createContext,
  type ReactElement,
  type ReactNode,
  useContext,
  useMemo,
  useState,
} from "react";

/** The scenario the screens of Prévisionnel read, `null` for the base, and how one is chosen. */
export type ScenarioChosen = {
  readonly scenario: string | null;
  readonly choose: (scenario: string | null) => void;
};

const ScenarioOfTheSession = createContext<ScenarioChosen | undefined>(undefined);

/**
 * The scenario "Scénario" chose in the toolbar of Prévisionnel (CPT-27.10), kept by the frame for
 * the session: every screen of the area reads it, whichever chose it. The base until one is
 * chosen, and again when the window opens.
 */
export function ScenarioChosenProvider({
  children,
}: {
  readonly children: ReactNode;
}): ReactElement {
  const [scenario, setScenario] = useState<string | null>(null);
  const chosen = useMemo(() => ({ scenario, choose: setScenario }), [scenario]);
  return <ScenarioOfTheSession.Provider value={chosen}>{children}</ScenarioOfTheSession.Provider>;
}

// Outside the frame, a screen reads the base and its choice is kept by nobody.
const THE_BASE: ScenarioChosen = { scenario: null, choose: () => undefined };

/** The scenario chosen for the session, the base outside the frame. */
export function useScenarioChosen(): ScenarioChosen {
  return useContext(ScenarioOfTheSession) ?? THE_BASE;
}

/**
 * The scenario a screen reads: the one chosen while the forecast still has it, else the base, as a
 * scenario deleted since leaves nothing to read.
 */
export function scenarioToRead(
  chosen: string | null,
  scenarios: readonly { readonly id: string }[],
): string | null {
  return chosen !== null && scenarios.some(({ id }) => id === chosen) ? chosen : null;
}
