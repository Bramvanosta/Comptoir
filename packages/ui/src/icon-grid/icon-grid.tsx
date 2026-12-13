import { CATALOGUE, Icon as Drawn, type IconName } from "@comptoir/icons";
import {
  type KeyboardEvent,
  type ReactElement,
  type ReactNode,
  useEffect,
  useId,
  useMemo,
  useRef,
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

/**
 * Each icon of the catalogue by its key. An icon in two places is one icon, as the core reads the
 * catalogue: six also stand for an allergen, under another name and in its hue, and keep the name
 * and the hue of their first place (the milk blue, not the amber of the allergens).
 */
const CHOICE_OF_A_KEY: ReadonlyMap<string, IconChoice> = new Map(
  CATALOGUE.filter(
    (entry, place) => CATALOGUE.findIndex(({ key }) => key === entry.key) === place,
  ).map(({ key, name, hue }) => [key, { key, name, hue }]),
);

/**
 * An icon of the catalogue by its key, kept as a text as the API answers it, with its French name
 * and its hue: none for a key it does not hold, which a newer version could have written.
 */
export function iconChoiceOf(key: string): IconChoice | undefined {
  return CHOICE_OF_A_KEY.get(key);
}

const HUE_OF_A_KEY: ReadonlyMap<string, BadgeColour> = new Map(
  [...CHOICE_OF_A_KEY].map(([key, { hue }]) => [key, hue]),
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

/** An icon of the compact grid: its badge alone, its name in a bubble under the pointer. */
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
      data-name={icon.name}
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
  /** Chooses an icon: its key, and the icon as the grid shows it, with its name. */
  readonly onChoose: (key: IconName, icon: IconChoice) => void;
  readonly columns?: IconColumns;
  readonly look?: IconSearchLook;
  /**
   * The key of the icon its object has: drawn as selected, and the tile highlighted when the search
   * answers it; the first tile otherwise.
   */
  readonly current?: string;
  /** What is said in place of the grid when the search answers no icon: "Aucune icône ne correspond." */
  readonly nothingFound: string;
  /**
   * While nothing is typed, the whole catalogue by its groups, each under its name pinned at the top
   * while it is in view, and the bar of the groups under the grid, as the emoji picker of macOS
   * shows its own; the search is asked only once something is typed. Compact grid alone.
   */
  readonly byGroups?: boolean;
  /** What the bar of the groups is: "Groupes d'icônes". */
  readonly groupsLabel?: string;
};

/** The icons of a part of the grid: a group of the catalogue under its name, or the answers. */
type Section = { readonly group?: string; readonly icons: readonly IconChoice[] };

/** The catalogue by its groups, in its order, an icon in two groups shown in both. */
const SECTIONS_OF_THE_CATALOGUE: readonly Section[] = [
  ...new Set(CATALOGUE.map(({ group }) => group)),
].map((group) => ({ group, icons: iconsOfTheGroup(group) }));

const STEP_ALONG_A_ROW: Readonly<Record<string, number>> = { ArrowLeft: -1, ArrowRight: 1 };
const STEP_ACROSS_ROWS: Readonly<Record<string, number>> = { ArrowUp: -1, ArrowDown: 1 };

/**
 * The rows of the grid, each the places of its icons in the whole list: a section starts a row of
 * its own, so that up and down keep the column within it, as the emoji picker does.
 */
function rowsOf(sections: readonly Section[], columns: number): readonly (readonly number[])[] {
  const rows: number[][] = [];
  let place = 0;
  for (const { icons } of sections) {
    for (let start = 0; start < icons.length; start += columns) {
      const row: number[] = [];
      for (let column = start; column < Math.min(start + columns, icons.length); column += 1) {
        row.push(place + column);
      }
      rows.push(row);
    }
    place += icons.length;
  }
  return rows;
}

/** The place an arrow moves the highlight to, from `from`: the same column of the row it reaches. */
function placeAfter(
  key: string,
  from: number,
  rows: readonly (readonly number[])[],
  count: number,
): number | undefined {
  const along = STEP_ALONG_A_ROW[key];
  if (along !== undefined) {
    return Math.min(Math.max(from + along, 0), count - 1);
  }
  const across = STEP_ACROSS_ROWS[key];
  if (across === undefined) {
    return undefined;
  }
  const row = rows.findIndex((places) => places.includes(from));
  const reached = rows[row + across];
  if (row === -1 || reached === undefined) {
    return from;
  }
  const column = rows[row]?.indexOf(from) ?? 0;
  return reached[Math.min(column, reached.length - 1)];
}

/**
 * Scrolls the grid, and the grid alone, so that the icon `cell` shows whole under the name of its
 * group pinned at the top: `scrollIntoView` would scroll the window too.
 */
function keptInView(grid: HTMLElement, cell: HTMLElement): void {
  const pinned = cell.parentElement?.querySelector<HTMLElement>(".ui-icon-group-name");
  const above = pinned?.offsetHeight ?? 0;
  const top = cell.offsetTop;
  const bottom = top + cell.offsetHeight;
  if (top - above < grid.scrollTop) {
    grid.scrollTop = Math.max(top - above, 0);
  } else if (bottom > grid.scrollTop + grid.clientHeight) {
    grid.scrollTop = bottom - grid.clientHeight;
  }
}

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
  byGroups = false,
  groupsLabel,
}: IconSearchProps): ReactElement {
  const id = useId();
  const gridRef = useRef<HTMLDivElement>(null);
  const [typed, setTyped] = useState("");
  const [answered, setAnswered] = useState<readonly Section[] | undefined>(undefined);
  const [highlighted, setHighlighted] = useState(0);
  const [groupInView, setGroupInView] = useState(0);
  // The group a press of the bar went to, and where it left the grid: the last groups cannot reach
  // the top of a grid scrolled to its end, and stay pressed while the grid is left there.
  const goneTo = useRef<{ readonly index: number; readonly top: number } | undefined>(undefined);
  const isByGroups = byGroups && look === IconSearchLook.Compact && typed.trim() === "";

  useEffect(() => {
    let isLatest = true;
    const shown = (sections: readonly Section[]): void => {
      setAnswered(sections);
      setHighlighted(
        Math.max(
          sections.flatMap(({ icons }) => icons).findIndex(({ key }) => key === current),
          0,
        ),
      );
    };
    if (isByGroups) {
      shown(SECTIONS_OF_THE_CATALOGUE);
    } else {
      void search(typed).then((icons) => {
        if (isLatest) {
          shown([{ icons }]);
        }
      });
    }
    return () => {
      isLatest = false;
    };
  }, [search, typed, current, isByGroups]);

  const columns =
    columnsAsked ?? (look === IconSearchLook.Compact ? IconColumns.Nine : IconColumns.Eight);
  const optionId = (index: number): string => `${id}-${index}`;
  const sections = answered ?? [];
  const shown = sections.flatMap(({ icons }) => icons);
  const chosen = shown[highlighted];
  // An icon may be in two groups, as the egg in the pantry and in the allergens: the first is its.
  const currentIndex = shown.findIndex(({ key }) => key === current);
  const rows = useMemo(() => rowsOf(sections, COUNT_OF_COLUMNS[columns]), [sections, columns]);

  // The icon highlighted kept in view, the object's own when the grid opens; only when the
  // highlight or the icons change, so that the grid scrolled by the wheel stays where it is put.
  useEffect(() => {
    const grid = gridRef.current;
    if (answered === undefined) {
      return;
    }
    const cell = grid?.querySelector<HTMLElement>(`[id="${id}-${highlighted}"]`);
    if (grid !== null && grid !== undefined && cell !== null && cell !== undefined) {
      keptInView(grid, cell);
    }
  }, [id, highlighted, answered]);

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter") {
      if (chosen !== undefined) {
        event.preventDefault();
        onChoose(chosen.key, chosen);
      }
      return;
    }
    if (shown.length === 0) {
      return;
    }
    const reached = placeAfter(event.key, highlighted, rows, shown.length);
    if (reached === undefined) {
      return;
    }
    event.preventDefault();
    setHighlighted(reached);
  }

  /** The group whose name is pinned at the top of the grid: the last one that starts above it. */
  function followTheGroups(): void {
    const grid = gridRef.current;
    if (grid === null) {
      return;
    }
    if (goneTo.current !== undefined && Math.abs(goneTo.current.top - grid.scrollTop) < 1) {
      setGroupInView(goneTo.current.index);
      return;
    }
    goneTo.current = undefined;
    const starts = [...grid.querySelectorAll<HTMLElement>(".ui-icon-group")].map(
      (group) => group.offsetTop,
    );
    const above = starts.filter((start) => start <= grid.scrollTop + 1).length;
    setGroupInView(Math.max(above - 1, 0));
  }

  function goToTheGroup(index: number): void {
    const grid = gridRef.current;
    const group = grid?.querySelectorAll<HTMLElement>(".ui-icon-group")[index];
    if (grid !== null && grid !== undefined && group !== undefined) {
      grid.scrollTop = group.offsetTop;
      goneTo.current = { index, top: grid.scrollTop };
      setGroupInView(index);
    }
  }

  let place = 0;
  const cellsOf = (icons: readonly IconChoice[]): ReactElement[] =>
    icons.map((icon) => {
      const index = place;
      place += 1;
      return look === IconSearchLook.Compact ? (
        <IconCell
          key={index}
          icon={icon}
          id={optionId(index)}
          isHighlighted={index === highlighted}
          isCurrent={index === currentIndex}
          onChoose={() => onChoose(icon.key, icon)}
        />
      ) : (
        <IconTile
          key={index}
          icon={icon}
          id={optionId(index)}
          isHighlighted={index === highlighted}
          isCurrent={index === currentIndex}
          onChoose={() => onChoose(icon.key, icon)}
        />
      );
    });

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
        ref={gridRef}
        className="ui-icon-grid"
        id={`${id}-grid`}
        role="listbox"
        aria-label={gridLabel}
        data-columns={columns}
        data-groups={isByGroups ? "" : undefined}
        onScroll={isByGroups ? followTheGroups : undefined}
        // An answer without an icon: the sentence that says so takes the grid's place.
        hidden={answered !== undefined && shown.length === 0}
      >
        {sections.map(({ group, icons }, sectionIndex) =>
          group === undefined ? (
            cellsOf(icons)
          ) : (
            // biome-ignore lint/a11y/useSemanticElements: a listbox holds groups of options, not fieldsets.
            <div
              key={group}
              className="ui-icon-group"
              role="group"
              aria-labelledby={`${id}-group-${sectionIndex}`}
            >
              <p className="ui-icon-group-name" id={`${id}-group-${sectionIndex}`}>
                {group}
              </p>
              {cellsOf(icons)}
            </div>
          ),
        )}
      </div>
      {answered !== undefined && shown.length === 0 ? (
        <p className="ui-icon-search-none">{nothingFound}</p>
      ) : null}
      {isByGroups ? (
        <div className="ui-icon-groups" role="toolbar" aria-label={groupsLabel}>
          {SECTIONS_OF_THE_CATALOGUE.map(({ group, icons }, index) => {
            const first = icons[0];
            return first === undefined ? null : (
              <button
                key={group}
                type="button"
                className="ui-icon-groups-button"
                aria-label={group}
                data-name={group}
                aria-pressed={index === groupInView}
                tabIndex={-1}
                // The field keeps the focus, and the keys their place in the grid.
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => goToTheGroup(index)}
              >
                <Drawn name={first.key} />
              </button>
            );
          })}
        </div>
      ) : null}
    </div>
  );
}
