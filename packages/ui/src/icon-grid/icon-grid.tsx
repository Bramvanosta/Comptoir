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

const CHOICE_OF_A_KEY: ReadonlyMap<string, IconChoice> = new Map(
  CATALOGUE.map(({ key, name, hue }) => [key, { key, name, hue }]),
);

/**
 * An icon of the catalogue by its key, kept as a text as the API answers it, with its French name
 * and its hue: none for a key it does not hold, which a newer version could have written.
 */
export function iconChoiceOf(key: string): IconChoice | undefined {
  return CHOICE_OF_A_KEY.get(key);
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
export const IconColumns = { Six: "6", Eight: "8", Nine: "9" } as const;
export type IconColumns = (typeof IconColumns)[keyof typeof IconColumns];

const COUNT_OF_COLUMNS: Readonly<Record<IconColumns, number>> = { "6": 6, "8": 8, "9": 9 };

/**
 * How the icons of a search are drawn: Prune A's tiles, each with its name and its key, or the
 * compact grid of the emoji picker of macOS, small icons in their hue, nine to a row, scrolled,
 * each named under the pointer and to assistive technology.
 */
export const IconSearchLook = { Tiles: "tiles", Compact: "compact" } as const;
export type IconSearchLook = (typeof IconSearchLook)[keyof typeof IconSearchLook];

type TileProps = {
  readonly icon: IconChoice;
  readonly id?: string;
  readonly isHighlighted?: boolean;
  /** The icon its object has: drawn as selected, as the current row of a popover is. */
  readonly isCurrent?: boolean;
  readonly onChoose?: () => void;
};

/** Prune A's `IconTile`: an icon of the catalogue in its badge, its French name and its key. */
export function IconTile({
  icon,
  id,
  isHighlighted = false,
  isCurrent = false,
  onChoose,
}: TileProps): ReactElement {
  return (
    <div
      className="ui-icon-tile"
      data-icon-holder=""
      {...(id === undefined
        ? {}
        : { id, role: "option", "aria-selected": isHighlighted, onClick: onChoose })}
      data-highlighted={isHighlighted ? "" : undefined}
      data-current={isCurrent ? "" : undefined}
      aria-current={isCurrent ? "true" : undefined}
    >
      <span aria-hidden className="ui-badge" data-colour={icon.hue} data-size={BadgeSize.Large}>
        <Drawn name={icon.key} />
      </span>
      <b>{icon.name}</b>
      <small>{icon.key}</small>
    </div>
  );
}

/** An icon of the compact grid: its badge alone, its name said under the pointer. */
function IconCell({
  icon,
  id,
  isHighlighted,
  isCurrent,
  onChoose,
}: Required<Pick<TileProps, "id" | "isHighlighted" | "isCurrent" | "onChoose">> & {
  readonly icon: IconChoice;
}): ReactElement {
  return (
    <div
      className="ui-icon-cell"
      aria-current={isCurrent ? "true" : undefined}
      title={icon.name}
      data-icon-holder=""
      data-highlighted={isHighlighted ? "" : undefined}
      data-current={isCurrent ? "" : undefined}
      {...{
        id,
        role: "option",
        "aria-selected": isHighlighted,
        "aria-label": icon.name,
        onClick: onChoose,
      }}
    >
      <span aria-hidden className="ui-badge" data-colour={icon.hue} data-size={BadgeSize.Line}>
        <Drawn name={icon.key} />
      </span>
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
  readonly look?: IconSearchLook;
  /**
   * The key of the icon its object has: drawn as selected, and the tile highlighted when the search
   * answers it; the first tile otherwise.
   */
  readonly current?: string;
  /** What is said in place of the grid when the search answers no icon: "Aucune icône ne correspond." */
  readonly nothingFound: string;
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
  columns: columnsAsked,
  look = IconSearchLook.Tiles,
  current,
  nothingFound,
}: IconSearchProps): ReactElement {
  const id = useId();
  const [typed, setTyped] = useState("");
  const [answered, setAnswered] = useState<readonly IconChoice[] | undefined>(undefined);
  const [highlighted, setHighlighted] = useState(0);

  useEffect(() => {
    let isLatest = true;
    void search(typed).then((icons) => {
      if (isLatest) {
        setAnswered(icons);
        setHighlighted(
          Math.max(
            icons.findIndex(({ key }) => key === current),
            0,
          ),
        );
      }
    });
    return () => {
      isLatest = false;
    };
  }, [search, typed, current]);

  const columns =
    columnsAsked ?? (look === IconSearchLook.Compact ? IconColumns.Nine : IconColumns.Eight);
  const optionId = (index: number): string => `${id}-${index}`;
  const shown = answered ?? [];
  const chosen = shown[highlighted];

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter") {
      if (chosen !== undefined) {
        event.preventDefault();
        onChoose(chosen.key);
      }
      return;
    }
    const step = STEP_OF_A_KEY[event.key]?.(COUNT_OF_COLUMNS[columns]);
    if (step === undefined || shown.length === 0) {
      return;
    }
    event.preventDefault();
    setHighlighted(Math.min(Math.max(highlighted + step, 0), shown.length - 1));
  }

  return (
    <div className="ui-icon-search" data-look={look}>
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
        // An answer without an icon: the sentence that says so takes the grid's place.
        hidden={answered?.length === 0}
      >
        {shown.map((icon, index) =>
          look === IconSearchLook.Compact ? (
            <IconCell
              key={icon.key}
              icon={icon}
              id={optionId(index)}
              isHighlighted={index === highlighted}
              isCurrent={icon.key === current}
              onChoose={() => onChoose(icon.key)}
            />
          ) : (
            <IconTile
              key={icon.key}
              icon={icon}
              id={optionId(index)}
              isHighlighted={index === highlighted}
              isCurrent={icon.key === current}
              onChoose={() => onChoose(icon.key)}
            />
          ),
        )}
      </div>
      {answered?.length === 0 ? <p className="ui-icon-search-none">{nothingFound}</p> : null}
    </div>
  );
}
