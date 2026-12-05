import {
  createContext,
  type ReactElement,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useId,
  useState,
} from "react";
import type { Icon } from "../icons.tsx";
import { stopOf, valueAfterKey, Walk } from "../roving/roving.ts";

export type Tab = {
  readonly value: string;
  readonly label: string;
  /** The icon above the label, drawn by the tabs of a toolbar alone. */
  readonly icon?: Icon;
};

/**
 * How the tabs draw: segments on a track (Achats), or the panes of a toolbar of macOS, an icon
 * above each label, the chosen one on the selected ground (the window Réglages).
 */
export const TabLook = { Segmented: "segmented", Toolbar: "toolbar" } as const;
export type TabLook = (typeof TabLook)[keyof typeof TabLook];

export type TabsProps = {
  readonly value?: string;
  readonly defaultValue?: string;
  readonly onValueChange?: (value: string) => void;
  /** The list of the tabs and their panels, wherever the screen lays them out. */
  readonly children: ReactNode;
};

export type TabListProps = {
  /** What the tabs divide, for assistive technology: the screen shows it otherwise. */
  readonly label: string;
  readonly tabs: readonly Tab[];
  readonly look?: TabLook;
};

export type TabPanelProps = {
  /** The value of the tab that shows this panel. */
  readonly value: string;
  readonly children: ReactNode;
};

type Choice = {
  readonly chosen: string | undefined;
  readonly choose: (value: string) => void;
  /** The identifier of the tab of a value, and of its panel. */
  readonly tabOf: (value: string) => string;
  readonly panelOf: (value: string) => string;
  /**
   * How many panels of each value are rendered: a tab controls its panel only where there is one.
   * Counted, so that one of two panels of a value that goes leaves the other held.
   */
  readonly panels: ReadonlyMap<string, number>;
  /** Says that the panel of a value is rendered, until the function given back is called. */
  readonly holdPanel: (value: string) => () => void;
};

const TabsChoice = createContext<Choice | undefined>(undefined);

function useChoice(): Choice {
  const choice = useContext(TabsChoice);
  if (choice === undefined) {
    throw new Error("A TabList and a TabPanel sit inside a Tabs.");
  }
  return choice;
}

/**
 * Parts of one screen of which one is shown, chosen by its tab. The list and the panels sit
 * anywhere inside, so that a screen puts its tabs in its head and the panel under it. The arrow
 * keys move between the tabs and show the panel of each as they move, Home and End reach the
 * first and the last; assistive technology hears a list of tabs, the chosen one selected, and
 * each panel named by its tab (the Authoring Practices' tabs with automatic activation).
 */
export function Tabs({ value, defaultValue, onValueChange, children }: TabsProps): ReactElement {
  const [own, setOwn] = useState(defaultValue);
  const [panels, setPanels] = useState<ReadonlyMap<string, number>>(new Map());
  const prefix = useId();
  const chosen = value ?? own;
  const holdPanel = useCallback((of: string) => {
    const count = (by: number) => (before: ReadonlyMap<string, number>) => {
      const counted = new Map(before);
      const now = (before.get(of) ?? 0) + by;
      if (now > 0) {
        counted.set(of, now);
      } else {
        counted.delete(of);
      }
      return counted;
    };
    setPanels(count(1));
    return () => setPanels(count(-1));
  }, []);
  const choice: Choice = {
    chosen,
    choose: (next) => {
      setOwn(next);
      if (next !== chosen) {
        onValueChange?.(next);
      }
    },
    tabOf: (of) => `${prefix}tab-${of}`,
    panelOf: (of) => `${prefix}panel-${of}`,
    panels,
    holdPanel,
  };
  return <TabsChoice.Provider value={choice}>{children}</TabsChoice.Provider>;
}

/** The tabs of a `Tabs`, in the order given: one stop of the keyboard, on the chosen tab. */
export function TabList({ label, tabs, look = TabLook.Segmented }: TabListProps): ReactElement {
  const { chosen, choose, tabOf, panelOf, panels } = useChoice();
  const values = tabs.map((tab) => tab.value);
  const stop = stopOf(values, chosen);
  return (
    <div
      role="tablist"
      aria-label={label}
      className={look === TabLook.Toolbar ? "ui-toolbar-tabs" : "ui-segmented"}
    >
      {tabs.map((tab) => {
        const isChosen = tab.value === chosen;
        return (
          <button
            key={tab.value}
            type="button"
            role="tab"
            id={tabOf(tab.value)}
            aria-selected={isChosen}
            aria-controls={panels.has(tab.value) ? panelOf(tab.value) : undefined}
            tabIndex={tab.value === stop ? 0 : -1}
            className={look === TabLook.Toolbar ? "ui-toolbar-tab" : "ui-segment"}
            data-active={isChosen ? "" : undefined}
            onClick={() => choose(tab.value)}
            onKeyDown={(event) => {
              const next = valueAfterKey(event, Walk.Tabs, values, tab.value);
              if (next !== undefined) {
                document.getElementById(tabOf(next))?.focus();
                choose(next);
              }
            }}
          >
            {look === TabLook.Toolbar && tab.icon !== undefined ? <tab.icon /> : null}
            {look === TabLook.Toolbar ? <span>{tab.label}</span> : tab.label}
          </button>
        );
      })}
    </div>
  );
}

/**
 * What a `Tabs` shows while the tab of its value is chosen. The panel of another tab is there,
 * hidden and empty, so that its tab controls it: what it shows is rendered only once chosen.
 */
export function TabPanel({ value, children }: TabPanelProps): ReactElement {
  const { chosen, tabOf, panelOf, holdPanel } = useChoice();
  const isShown = value === chosen;
  useEffect(() => holdPanel(value), [holdPanel, value]);
  return (
    <div
      role="tabpanel"
      id={panelOf(value)}
      aria-labelledby={tabOf(value)}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: the Authoring Practices' tab panel is a stop of the keyboard after its tab.
      tabIndex={0}
      hidden={!isShown}
      className="ui-tab-panel"
    >
      {isShown ? children : null}
    </div>
  );
}
