import { CATALOGUE, Icon as Drawn, type IconName } from "@comptoir/icons";
import {
  type KeyboardEvent,
  type ReactElement,
  type ReactNode,
  useEffect,
  useId,
  useState,
} from "react";
import { type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import { SearchField } from "../inputs/inputs.tsx";

/** An icon of the catalogue as a tile shows it: its key, its French name and its hue. */
export type IconChoice = {
  readonly key: IconName;
  readonly name: string;
  readonly hue: BadgeColour;
};

/**
 * The icons of a group of the catalogue (`Pâtisseries et viennoiseries`), in its order, each with
 * its French name and its hue: none for a group it does not hold.
 */
export function iconsOfTheGroup(group: string): readonly IconChoice[] {
  return CATALOGUE.filter((entry) => entry.group === group).map(({ key, name, hue }) => ({
    key,
    name,
    hue,
  }));
}

const HUE_OF_A_KEY: ReadonlyMap<string, BadgeColour> = new Map(
  CATALOGUE.map(({ key, hue }) => [key, hue]),
);

/**
 * The hue the catalogue gives an icon by its key, kept as a text as the API answers it: `otherwise`
 * for a key it does not hold, which a newer version could have written.
 */
export function hueOfIcon(key: string, otherwise: BadgeColour): BadgeColour {
  return HUE_OF_A_KEY.get(key) ?? otherwise;
}

/** How many tiles a row of the grid holds. */
export const IconColumns = { Six: "6", Eight: "8" } as const;
export type IconColumns = (typeof IconColumns)[keyof typeof IconColumns];

const COUNT_OF_COLUMNS: Readonly<Record<IconColumns, number>> = { "6": 6, "8": 8 };

type TileProps = {
  readonly icon: IconChoice;
  readonly id?: string;
  readonly isHighlighted?: boolean;
  readonly onChoose?: () => void;
};

/** Prune A's `IconTile`: an icon of the catalogue in its badge, its French name and its key. */
export function IconTile({ icon, id, isHighlighted = false, onChoose }: TileProps): ReactElement {
  return (
    <div
      className="ui-icon-tile"
      data-icon-holder=""
      {...(id === undefined
        ? {}
        : { id, role: "option", "aria-selected": isHighlighted, onClick: onChoose })}
      data-highlighted={isHighlighted ? "" : undefined}
    >
      <span aria-hidden className="ui-badge" data-colour={icon.hue} data-size={BadgeSize.Large}>
        <Drawn name={icon.key} />
      </span>
      <b>{icon.name}</b>
      <small>{icon.key}</small>
    </div>
  );
}

export type IconGridProps = {
  readonly columns?: IconColumns;
  readonly children: ReactNode;
};

/** Prune A's `IconGrid`: tiles eight to a row, 8 points apart. */
export function IconGrid({ columns = IconColumns.Eight, children }: IconGridProps): ReactElement {
  return (
    <div className="ui-icon-grid" data-columns={columns}>
      {children}
    </div>
  );
}

export type IconSearchProps = {
  /** What is searched, the name of the field: "Chercher une icône". */
  readonly label: string;
  /** What the grid of the answers is: "Icônes". */
  readonly gridLabel: string;
  /** The search the grid is given, which answers the icons of what is typed: the core's. */
  readonly search: (typed: string) => Promise<readonly IconChoice[]>;
  readonly onChoose: (key: IconName) => void;
  readonly columns?: IconColumns;
};

const STEP_OF_A_KEY: Readonly<Record<string, (columns: number) => number>> = {
  ArrowLeft: () => -1,
  ArrowRight: () => 1,
  ArrowUp: (columns) => -columns,
  ArrowDown: (columns) => columns,
};

/**
 * A grid of icons searched from a field: what is typed is given to the search, the grid shows what
 * it answers, the arrows move the highlighted tile and Return chooses it. The field keeps the
 * focus: the grid is its list (the pattern of a combobox).
 */
export function IconSearch({
  label,
  gridLabel,
  search,
  onChoose,
  columns = IconColumns.Eight,
}: IconSearchProps): ReactElement {
  const id = useId();
  const [typed, setTyped] = useState("");
  const [answered, setAnswered] = useState<readonly IconChoice[]>([]);
  const [highlighted, setHighlighted] = useState(0);

  useEffect(() => {
    let isCurrent = true;
    void search(typed).then((icons) => {
      if (isCurrent) {
        setAnswered(icons);
        setHighlighted(0);
      }
    });
    return () => {
      isCurrent = false;
    };
  }, [search, typed]);

  const optionId = (index: number): string => `${id}-${index}`;
  const chosen = answered[highlighted];

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter") {
      if (chosen !== undefined) {
        event.preventDefault();
        onChoose(chosen.key);
      }
      return;
    }
    const step = STEP_OF_A_KEY[event.key]?.(COUNT_OF_COLUMNS[columns]);
    if (step === undefined || answered.length === 0) {
      return;
    }
    event.preventDefault();
    setHighlighted(Math.min(Math.max(highlighted + step, 0), answered.length - 1));
  }

  return (
    <div className="ui-icon-search">
      <SearchField
        label={label}
        value={typed}
        onValueChange={setTyped}
        listbox={{
          id: `${id}-grid`,
          activeOption: chosen === undefined ? undefined : optionId(highlighted),
          onKeyDown,
        }}
      />
      <div
        className="ui-icon-grid"
        id={`${id}-grid`}
        role="listbox"
        aria-label={gridLabel}
        data-columns={columns}
      >
        {answered.map((icon, index) => (
          <IconTile
            key={icon.key}
            icon={icon}
            id={optionId(index)}
            isHighlighted={index === highlighted}
            onChoose={() => onChoose(icon.key)}
          />
        ))}
      </div>
    </div>
  );
}
