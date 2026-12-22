import type { AriaAttributes, MouseEventHandler, ReactElement, ReactNode, Ref } from "react";
import { useElementRef } from "../element-ref/element-ref.ts";
import { type Icon, SpinnerIcon } from "../icons.tsx";

/**
 * What a button weighs on its screen: the one action of the screen, another one, one that removes,
 * or one that stands back on each line of a list, as the bin of a line (the mockup's `.iconbtn`).
 */
export const ButtonVariant = {
  Secondary: "secondary",
  Primary: "primary",
  Danger: "danger",
  Quiet: "quiet",
  /** Prune A's name of `Quiet`. */
  Plain: "quiet",
} as const;
export type ButtonVariant = (typeof ButtonVariant)[keyof typeof ButtonVariant];

export const ButtonSize = { Medium: "medium", Small: "small" } as const;
export type ButtonSize = (typeof ButtonSize)[keyof typeof ButtonSize];

/** What a button does to the form it is in: nothing, unless it submits or resets it. */
export const ButtonType = { Button: "button", Submit: "submit", Reset: "reset" } as const;
export type ButtonType = (typeof ButtonType)[keyof typeof ButtonType];

/** The attributes a screen may add to a component: those of ARIA and its own `data-*`. */
export type AriaAndDataAttributes = AriaAttributes & {
  readonly [attribute: `data-${string}`]: string | undefined;
};

/**
 * The properties of a button, a closed list: nothing else reaches its element, neither a class
 * nor a style, and it is never rendered as another element.
 */
export type ButtonProps = AriaAndDataAttributes & {
  readonly variant?: ButtonVariant;
  readonly size?: ButtonSize;
  /** A button that holds an icon alone, as wide as it is high: it takes its name from `aria-label`. */
  readonly isSquare?: boolean;
  readonly type?: ButtonType;
  readonly disabled?: boolean;
  /**
   * What the button is doing while its action is under way, as "Connexion en cours": its
   * presence makes the button busy (Q-909). A spinner turns in its middle while what it holds keeps
   * its place unseen, so the button keeps its width; the text given is its name, and the button
   * keeps the focus and cannot be pressed again.
   */
  readonly busy?: string | undefined;
  readonly onClick?: MouseEventHandler<HTMLElement>;
  /** What the button sends with its form, and the form it belongs to when it is outside it. */
  readonly name?: string;
  /** The tooltip the system shows under the pointer. */
  readonly title?: string;
  readonly value?: string;
  readonly form?: string;
  readonly children?: ReactNode;
  readonly ref?: Ref<HTMLElement>;
};

const ARIA_OR_DATA = /^(aria|data)-/u;

/** Of the properties a caller gave beside the named ones, those that are attributes of ARIA or `data-*`. */
function ariaAndDataOf(given: AriaAndDataAttributes): AriaAndDataAttributes {
  const kept = { ...given };
  for (const name of Object.keys(kept)) {
    if (!ARIA_OR_DATA.test(name)) {
      Reflect.deleteProperty(kept, name);
    }
  }
  return kept;
}

/**
 * A button: its text, with an icon before it or an icon alone, as its children. It submits a form
 * only with `type={ButtonType.Submit}`.
 */
export function Button({
  variant = ButtonVariant.Secondary,
  size = ButtonSize.Medium,
  isSquare = false,
  type = ButtonType.Button,
  disabled = false,
  busy,
  onClick,
  name,
  title,
  value,
  form,
  children,
  ref,
  ...others
}: ButtonProps): ReactElement {
  const isBusy = busy !== undefined;
  // A button that says it is disabled keeps its focus, as the arrows of a carousel at its end, and
  // looks disabled: its owner makes its press do nothing.
  const saysDisabled = others["aria-disabled"] === true || others["aria-disabled"] === "true";
  const element = useElementRef(ref);
  return (
    <button
      {...ariaAndDataOf(others)}
      {...(isBusy ? { "aria-label": busy, "aria-busy": true, "aria-disabled": true } : {})}
      ref={element}
      type={type}
      // WebKit on macOS leaves a button out of Tab unless it says it takes the focus, with the
      // setting "Keyboard navigation" off, which is its default: so it says so, as Base UI did.
      tabIndex={0}
      // Busy, it says it is disabled and keeps the focus, which a disabled element would lose: a
      // press does nothing, and submits no form.
      disabled={disabled && !isBusy}
      onClick={(event) => {
        if (isBusy) {
          event.preventDefault();
          return;
        }
        onClick?.(event);
      }}
      name={name}
      title={title}
      value={value}
      form={form}
      className="ui-button"
      data-variant={variant}
      data-size={size}
      data-square={isSquare ? "" : undefined}
      data-disabled={disabled || isBusy || saysDisabled ? "" : undefined}
      data-busy={isBusy ? "" : undefined}
    >
      {isBusy ? (
        <>
          <span className="ui-button-held">{children}</span>
          <span className="ui-button-spinner">
            <SpinnerIcon />
          </span>
        </>
      ) : (
        children
      )}
    </button>
  );
}

export type IconButtonProps = Omit<ButtonProps, "isSquare" | "children" | "aria-label"> & {
  readonly icon: Icon;
  /** What the button does, its accessible name and its tooltip: "Supprimer la ligne". */
  readonly label: string;
};

/**
 * Prune A's `IconButton`: an icon alone on a square button, plain unless told otherwise, whose
 * label is its name.
 */
export function IconButton({
  icon: ButtonIcon,
  label,
  variant = ButtonVariant.Plain,
  ...button
}: IconButtonProps): ReactElement {
  return (
    <Button {...button} variant={variant} isSquare aria-label={label} title={label}>
      <ButtonIcon />
    </Button>
  );
}
