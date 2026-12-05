/**
 * What names a view of the gallery: one component in one state. `button` and `disabled` give the
 * view `button-disabled`, and its reference `button-disabled-light.png`.
 */
export type ViewName = {
  readonly component: string;
  readonly state: string;
  /** The appearance the view is drawn in: light unless said. */
  readonly theme?: Theme;
};

/** The appearances of Prune A: the tokens of the dark one apply under `[data-theme="dark"]`. */
export const Theme = { Light: "light", Dark: "dark" } as const;
export type Theme = (typeof Theme)[keyof typeof Theme];

/** The parameter of the address of the gallery that asks for the dark appearance: `?theme=dark`. */
export const THEME_PARAMETER = "theme";

/**
 * What a person does to the first control of a view to bring it to its state: the test that visits
 * the view does it in the browser, so that no state is drawn by a class of its own.
 */
export const Interaction = {
  None: "none",
  /** The pointer over the control. */
  Hover: "hover",
  /** The pointer pressed on the control and held. */
  Press: "press",
  /** The control reached with Tab. */
  Focus: "focus",
  /** A select reached with Tab and opened with Enter. */
  Open: "open",
  /** A select opened, then the next option reached with the down arrow. */
  Highlight: "highlight",
  /** A select opened, the next option reached and chosen with Enter. */
  Choose: "choose",
  /** A field that proposes reached with Tab, and letters typed in it: its proposals open. */
  Type: "type",
  /** A field that proposes, letters typed, then the next proposal reached with the down arrow. */
  TypeThenNext: "type-then-next",
  /** A menu, a popover or a dialog reached by its trigger with Tab and opened with Enter. */
  Unfold: "unfold",
  /** A menu opened, then its next entry reached with the down arrow. */
  UnfoldThenNext: "unfold-then-next",
} as const;
export type Interaction = (typeof Interaction)[keyof typeof Interaction];

/** The parameter of the address of the gallery that names the view to show: `?view=button-disabled`. */
export const VIEW_PARAMETER = "view";

/** The attribute of the element that holds a view and nothing else, whose value is its name. */
export const VIEW_ATTRIBUTE = "data-view";

/** The name of a view, in its address and on its element. */
export function nameOfView(view: ViewName): string {
  return `${view.component}-${view.state}`;
}

/** The file of the reference of a view in its appearance: `button-primary-dark.png`. */
export function nameOfReference(view: ViewName): string {
  return `${nameOfView(view)}-${view.theme ?? Theme.Light}.png`;
}
