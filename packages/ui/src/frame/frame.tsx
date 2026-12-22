import {
  type ComponentType,
  createContext,
  isValidElement,
  type ReactElement,
  type ReactNode,
  type Ref,
  useContext,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import { IconButton } from "../button/button.tsx";
import { ChevronLeftIcon, ChevronRightIcon, type Icon } from "../icons.tsx";

// The attribute by which the desktop shell moves the window: a press on an element that carries it
// drags the window, as on a title bar. It acts on the element that carries it alone, never on what
// it holds, so it goes on the empty parts of the bars and never on a control.
const DRAG_REGION = { "data-tauri-drag-region": "" } as const;

export type WindowProps = {
  /** A `Sidebar`, then a `Main`. */
  readonly children: ReactNode;
};

/**
 * Prune A's `Window`: the sidebar column against the left edge and the main column beside it, as
 * high as the window. The system draws the window's corners, its shadow and its traffic lights,
 * which sit over the top of the sidebar.
 */
export function Window({ children }: WindowProps): ReactElement {
  return <div className="ui-window">{children}</div>;
}

/** What the sidebar gives the link of an entry: the application draws it with its router. */
export type SidebarLinkProps = {
  readonly href: string;
  readonly className: string;
  readonly "aria-current"?: "page";
  readonly children: ReactNode;
};

/** A link drawn as a plain anchor, for a sidebar outside a router. */
function Anchor({ href, children, ...link }: SidebarLinkProps): ReactElement {
  return (
    <a href={href} {...link}>
      {children}
    </a>
  );
}

/** A sub-entry of an area: a category of recipes, the articles. */
export type SidebarSubEntry = {
  readonly id: string;
  readonly label: string;
  readonly href: string;
  /** How many it holds, written: "4". */
  readonly count?: string;
  /** The hue of a category, drawn as a dot before its label. */
  readonly hue?: BadgeColour;
};

/** An area of the application: Recettes, Achats, Activité. */
export type SidebarEntry = {
  readonly id: string;
  readonly label: string;
  readonly href: string;
  readonly icon: Icon;
  /** What waits in the area, written: a count in a pill. */
  readonly pill?: string;
  /** The sub-entries of the area, shown while it is the current one. */
  readonly subEntries?: readonly SidebarSubEntry[];
  /** That the entry sits at the foot of the sidebar, apart from the areas. */
  readonly isAtFoot?: boolean;
};

export type SidebarProps = {
  /** The name of the navigation, for assistive technology. */
  readonly label: string;
  /** The name of the application, at the top under the traffic lights. */
  readonly name: string;
  /** The name of the venue, under the name of the application; none until it has one. */
  readonly venue?: string;
  readonly entries: readonly SidebarEntry[];
  /** The id of the current area: it carries the pill unless one of its sub-entries does. */
  readonly current?: string;
  /** The id of the current sub-entry of the current area. */
  readonly currentSubEntry?: string;
  /** The link of an entry, the router's: a plain anchor without one. */
  readonly link?: ComponentType<SidebarLinkProps>;
  /**
   * What the application says at the foot of the sidebar, under the entries: the card of an update
   * ready, with its buttons.
   */
  readonly foot?: ReactNode;
};

/**
 * Prune A's `Sidebar`: the plum column under the traffic lights, the name of the application and
 * the venue's under it, the areas and, under the current one, its sub-entries with their hue and their count; the current
 * entry is a pill and `aria-current`. It navigates only: no action sits among its entries; what
 * the application says at its foot comes under them. The room of the traffic lights and the name
 * are where the window is dragged from.
 */
export function Sidebar({
  label,
  name,
  venue,
  entries,
  current,
  currentSubEntry,
  link: Link = Anchor,
  foot,
}: SidebarProps): ReactElement {
  return (
    <nav className="ui-sidebar" aria-label={label}>
      <div className="ui-sidebar-lights" {...DRAG_REGION} />
      <p
        className="ui-sidebar-name"
        data-venue={venue === undefined ? undefined : ""}
        {...DRAG_REGION}
      >
        {name}
      </p>
      {venue === undefined ? null : (
        <p className="ui-sidebar-venue" {...DRAG_REGION}>
          {venue}
        </p>
      )}
      <ul className="ui-sidebar-entries">
        {entries.map((entry) => {
          const isCurrent = entry.id === current;
          const isPill = isCurrent && currentSubEntry === undefined;
          const EntryIcon = entry.icon;
          return (
            <li
              key={entry.id}
              className="ui-sidebar-entry"
              data-foot={entry.isAtFoot === true ? "" : undefined}
            >
              <Link
                href={entry.href}
                className="ui-sidebar-link"
                {...(isPill ? { "aria-current": "page" as const } : {})}
              >
                <EntryIcon />
                <span className="ui-sidebar-label">{entry.label}</span>
                {entry.pill === undefined ? null : (
                  <span className="ui-sidebar-pill">{entry.pill}</span>
                )}
              </Link>
              {isCurrent && entry.subEntries !== undefined && entry.subEntries.length > 0 ? (
                <ul className="ui-sidebar-sub-entries">
                  {entry.subEntries.map((sub) => (
                    <li key={sub.id}>
                      <Link
                        href={sub.href}
                        className="ui-sidebar-link"
                        {...(sub.id === currentSubEntry ? { "aria-current": "page" as const } : {})}
                      >
                        {sub.hue === undefined ? null : (
                          <span className="ui-sidebar-dot" data-colour={sub.hue} />
                        )}
                        <span className="ui-sidebar-label">{sub.label}</span>
                        {sub.count === undefined ? null : (
                          <span className="ui-sidebar-count">{sub.count}</span>
                        )}
                      </Link>
                    </li>
                  ))}
                </ul>
              ) : null}
            </li>
          );
        })}
      </ul>
      {foot === undefined ? null : <div className="ui-sidebar-foot">{foot}</div>}
    </nav>
  );
}

// The element of the main column the toolbar of the screen it shows is drawn in, null until it is
// in the page; none outside a `Main`.
const ToolbarRoom = createContext<HTMLElement | null | undefined>(undefined);

export type MainProps = {
  readonly id?: string;
  readonly tabIndex?: number;
  readonly ref?: Ref<HTMLElement>;
  /**
   * That the column is the page's `main`, as it is in the application; a page that has a `main` of
   * its own around it, the gallery, draws it as a plain block.
   */
  readonly isLandmark?: boolean;
  /** The screen: its `Toolbar`, then a `Content` or a `Split`. */
  readonly children: ReactNode;
};

/**
 * Prune A's `Main`: the main column, the page's one `main`. Its toolbar stays at its top while
 * what is under it scrolls; a `Toolbar` rendered anywhere inside it is drawn there, so a screen
 * gives its toolbar beside its content.
 */
export function Main({ id, tabIndex, ref, isLandmark = true, children }: MainProps): ReactElement {
  const [room, setRoom] = useState<HTMLElement | null>(null);
  const column = (
    <>
      <div className="ui-main-toolbar" ref={setRoom} />
      <ToolbarRoom.Provider value={room}>{children}</ToolbarRoom.Provider>
    </>
  );
  return isLandmark ? (
    <main className="ui-main" id={id} tabIndex={tabIndex} ref={ref}>
      {column}
    </main>
  ) : (
    <div className="ui-main">{column}</div>
  );
}

/** A button of the history of the toolbar: its name and what it does. */
export type HistoryButton = {
  readonly label: string;
  readonly onPress: () => void;
  /** That there is somewhere to go: forward is not, until back was pressed. */
  readonly isEnabled?: boolean;
};

export type ToolbarProps = {
  /** The screen or the object: the title of the page. */
  readonly title: ReactNode;
  readonly subtitle?: ReactNode;
  /** Back and forward, for a page reached from a list, before the title. */
  readonly history?: { readonly back: HistoryButton; readonly forward: HistoryButton };
  /**
   * The object's own badge before the title: the icon of a recipe in its hue, or the control
   * drawn as that badge which changes it.
   */
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon } | ReactElement;
  /** The actions, from the least to the most important: one primary button at most, last. */
  readonly children?: ReactNode;
};

/**
 * Prune A's `Toolbar`: 60 points, the title of the screen on the content's left line and its
 * subtitle under it, the actions at the right, a hairline under it. Its empty parts move the
 * window. Inside a `Main` it is drawn at the top of the main column.
 */
export function Toolbar({ title, subtitle, history, badge, children }: ToolbarProps): ReactElement {
  const room = useContext(ToolbarRoom);
  const toolbar = (
    <header
      className="ui-toolbar"
      data-history={history === undefined ? undefined : ""}
      {...DRAG_REGION}
    >
      {history === undefined ? null : (
        <div className="ui-toolbar-history">
          <IconButton
            icon={ChevronLeftIcon}
            label={history.back.label}
            disabled={history.back.isEnabled === false}
            onClick={history.back.onPress}
          />
          <IconButton
            icon={ChevronRightIcon}
            label={history.forward.label}
            disabled={history.forward.isEnabled === false}
            onClick={history.forward.onPress}
          />
        </div>
      )}
      {badge === undefined || isValidElement(badge) ? (
        badge
      ) : (
        <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Medium} />
      )}
      <div className="ui-toolbar-title" {...DRAG_REGION}>
        <h1 {...DRAG_REGION}>{title}</h1>
        {subtitle === undefined ? null : <p {...DRAG_REGION}>{subtitle}</p>}
      </div>
      <span className="ui-toolbar-spacer" {...DRAG_REGION} />
      {children === undefined ? null : (
        <div className="ui-toolbar-actions" {...DRAG_REGION}>
          {children}
        </div>
      )}
    </header>
  );
  if (room === undefined) {
    return toolbar;
  }
  return <>{room === null ? null : createPortal(toolbar, room)}</>;
}

/** Prune A's `ToolbarSeparator`: a short hairline between two groups of actions. */
export function ToolbarSeparator(): ReactElement {
  return <span className="ui-toolbar-separator" aria-hidden="true" />;
}

export type ContentProps = {
  readonly children: ReactNode;
  /**
   * For a content of a `Split` that may be taller than the window with nothing in it that takes
   * the focus: its name for assistive technology, and the content takes the focus itself, so that
   * the keyboard scrolls it, as an `Inspector` that is focusable.
   */
  readonly focusableAs?: string;
};

/**
 * Prune A's `Content`: what a screen shows under its toolbar, padded 24 points on the left line of
 * the toolbar's title and 48 at its foot.
 */
export function Content({ children, focusableAs }: ContentProps): ReactElement {
  if (focusableAs === undefined) {
    return <div className="ui-content">{children}</div>;
  }
  return (
    <section className="ui-content" aria-label={focusableAs} tabIndex={focusableAs ? 0 : undefined}>
      {children}
    </section>
  );
}

export type SplitProps = {
  /** A `Content`, then an `Inspector`. */
  readonly children: ReactNode;
};

/** Prune A's `Split`: the content and the inspector side by side under the toolbar. */
export function Split({ children }: SplitProps): ReactElement {
  return <div className="ui-split">{children}</div>;
}

export type InspectorProps = {
  /** The name of the column, for assistive technology: "Inspecteur". */
  readonly label: string;
  /**
   * Whether the column takes the focus itself, so that the keyboard scrolls it: for a column
   * whose content may be taller than the window with nothing in it that takes the focus.
   */
  readonly isFocusable?: boolean;
  readonly children: ReactNode;
};

/**
 * Prune A's `Inspector`: the column of the object in view, 352 points on `surface`, at the right.
 * A region named by its label rather than Prune A's `aside`: it lies in the page's `main`, which a
 * complementary landmark may not.
 */
export function Inspector({ label, isFocusable = false, children }: InspectorProps): ReactElement {
  return (
    <section className="ui-inspector" aria-label={label} tabIndex={isFocusable ? 0 : undefined}>
      {children}
    </section>
  );
}
