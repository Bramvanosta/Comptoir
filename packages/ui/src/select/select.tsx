import {
  type KeyboardEvent,
  type ReactElement,
  type ReactNode,
  type Ref,
  useCallback,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { LabelText, nameOf, type Requirement } from "../field/label-text.tsx";
import { useMessages } from "../field/messages.tsx";
import { CheckIcon, ChevronsUpDownIcon, type Icon } from "../icons.tsx";
import { Align, Side, useLayer } from "../layer/layer.ts";
import { useOverlayContainer } from "../overlay-layer/overlay-layer.tsx";
import { whenPointerMoves } from "../pointer/pointer.ts";
import { revealInList } from "../reveal/reveal.ts";
import { useLetters, valueAfterKey, Walk } from "../roving/roving.ts";

export type SelectOption = {
  readonly value: string;
  readonly label: string;
};

export type SelectProps = Requirement & {
  readonly label: string;
  /** A select named for assistive technology alone, where the screen shows what it is for. */
  readonly isLabelHidden?: boolean;
  readonly options: readonly SelectOption[];
  /** What is said under the select: a text, or a text with a mark before it. */
  readonly hint?: ReactNode;
  /** Why the choice is refused: its presence makes the select invalid. */
  readonly error?: string;
  readonly name?: string;
  readonly value?: string;
  readonly defaultValue?: string;
  readonly onValueChange?: (value: string) => void;
  /** What the select shows, in the muted colour, while nothing is chosen. */
  readonly placeholder?: string;
  /** An icon before the option chosen: the globe of a time zone. */
  readonly icon?: Icon;
  /**
   * A select as wide as the option it shows, as Prune A's `PopUpButton` is by default, where it
   * stands alone under its label; it fills its field otherwise.
   */
  readonly isFitted?: boolean;
  readonly disabled?: boolean;
  /** The button of the select, for a screen that brings the focus to its first refused field. */
  readonly ref?: Ref<HTMLButtonElement>;
};

// The list drops under the select, aligned on its left edge, at the gap of a menu of the mockup.
const UNDER_AT_THE_START = { side: Side.Bottom, align: Align.Start, gap: 6 } as const;

/** The keys that open a closed select, the option chosen active, as the Authoring Practices say. */
const OPENING_KEYS: ReadonlySet<string> = new Set(["Enter", " ", "ArrowDown", "ArrowUp"]);

/** The option the keyboard or the pointer is on, and whether the keyboard put it there. */
type Active = { readonly value: string; readonly isByKeyboard: boolean };

/**
 * A choice of one option among a few, under its label, with a hint and an error under it: the
 * select-only combobox of the Authoring Practices. The focus stays on the select; the option the
 * keyboard is on is its `aria-activedescendant`. It opens with the pointer, Enter, Space or the
 * up and down arrows, the option chosen active; the arrows, Home, End and letters move the active
 * option, Enter, Space or a press chooses it and closes the list, Escape and a press outside close
 * it without a change, Tab closes it and moves on. The select shows the option chosen, which is
 * its text. The list drops under the select, never over it. A select with no option is disabled:
 * it has nothing to open.
 */
export function Select({
  label,
  isLabelHidden = false,
  options,
  hint,
  error,
  placeholder,
  icon: ValueIcon,
  isFitted = false,
  disabled = false,
  onValueChange,
  optional,
  required = false,
  name,
  value,
  defaultValue,
  ref,
}: SelectProps): ReactElement {
  const { describedBy, messages } = useMessages({ hint, error });
  const [kept, setKept] = useState(defaultValue);
  const chosen = value ?? kept;
  const chosenOption = options.find((option) => option.value === chosen);
  const [active, setActive] = useState<Active | undefined>(undefined);
  const isOpen = active !== undefined;
  const isDisabled = disabled || options.length === 0;
  const isInvalid = error !== undefined;
  const letters = useLetters();
  const list = useRef<HTMLDivElement | null>(null);
  const shown = useRef(new Map<string, HTMLElement>());
  const close = (): void => {
    setActive(undefined);
    letters.forget();
  };
  const layer = useLayer({
    isOpen,
    placement: UNDER_AT_THE_START,
    onPressOutside: close,
    // The list is as high as the window lets it be once it is placed: the option is revealed then.
    onPlaced: () => {
      if (active !== undefined) {
        revealInList(list.current, shown.current.get(active.value));
      }
    },
  });
  const container = useOverlayContainer() ?? document.body;
  const id = useId();
  const labelId = `${id}label`;
  const listId = `${id}list`;
  const optionId = (of: string): string =>
    `${id}option-${options.findIndex((one) => one.value === of)}`;
  const select = useRef<HTMLButtonElement | null>(null);
  const values = options.map((option) => option.value);
  const { trigger } = layer;
  const combobox = useCallback(
    (element: HTMLButtonElement | null) => {
      trigger(element);
      select.current = element;
      if (typeof ref === "function") {
        return ref(element);
      }
      if (ref !== null && ref !== undefined) {
        ref.current = element;
      }
      return undefined;
    },
    [trigger, ref],
  );

  useEffect(() => {
    if (active !== undefined) {
      revealInList(list.current, shown.current.get(active.value));
    }
  }, [active]);

  // Options the owner changes while the list is open: the active one gone, the chosen one or the
  // first is active; the select disabled, or left with no option, the list closes.
  useEffect(() => {
    if (active === undefined) {
      return;
    }
    const first = chosenOption?.value ?? values[0];
    if (isDisabled || first === undefined) {
      setActive(undefined);
    } else if (!values.includes(active.value)) {
      setActive({ value: first, isByKeyboard: active.isByKeyboard });
    }
  }, [active, isDisabled, chosenOption, values]);

  const open = (isByKeyboard: boolean): void => {
    const first = chosenOption?.value ?? values[0];
    if (first !== undefined) {
      setActive({ value: first, isByKeyboard });
    }
  };

  const choose = (option: string): void => {
    close();
    if (option === chosen) {
      return;
    }
    setKept(option);
    onValueChange?.(option);
  };

  const onKey = (event: KeyboardEvent): void => {
    if (active === undefined) {
      if (OPENING_KEYS.has(event.key)) {
        event.preventDefault();
        open(true);
        return;
      }
      const reached = letters.valueAfter(event, options, chosenOption?.value);
      if (reached !== undefined) {
        setActive({ value: reached, isByKeyboard: true });
      }
      return;
    }
    switch (event.key) {
      case "Escape":
        // The list's alone: taken, no layer reads it, so a popover the select is in stays open.
        event.preventDefault();
        close();
        return;
      case "Tab":
        close();
        return;
      case "Enter":
        event.preventDefault();
        choose(active.value);
        return;
      case " ":
        if (!letters.isSearching(event)) {
          event.preventDefault();
          choose(active.value);
          return;
        }
        break;
      default:
        break;
    }
    const next =
      valueAfterKey(event, Walk.List, values, active.value) ??
      letters.valueAfter(event, options, active.value);
    if (next !== undefined) {
      setActive({ value: next, isByKeyboard: true });
    }
  };

  return (
    <div className="ui-field">
      {isLabelHidden ? null : (
        // A press on the label focuses the select, as the label of a field does its input.
        // biome-ignore lint/a11y/noStaticElementInteractions: the select is reached by the keyboard itself.
        // biome-ignore lint/a11y/useKeyWithClickEvents: the select is reached by the keyboard itself.
        <div id={labelId} className="ui-label" onClick={() => select.current?.focus()}>
          <LabelText label={label} optional={optional} />
        </div>
      )}
      <button
        ref={combobox}
        type="button"
        role="combobox"
        // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
        tabIndex={0}
        className="ui-input ui-select"
        disabled={isDisabled}
        data-disabled={isDisabled ? "" : undefined}
        aria-haspopup="listbox"
        aria-expanded={isOpen}
        aria-controls={isOpen ? listId : undefined}
        aria-activedescendant={active === undefined ? undefined : optionId(active.value)}
        aria-labelledby={isLabelHidden ? undefined : labelId}
        aria-label={isLabelHidden ? nameOf({ label, optional }) : undefined}
        aria-required={required ? true : undefined}
        aria-describedby={describedBy}
        aria-invalid={isInvalid ? true : undefined}
        data-invalid={isInvalid ? "" : undefined}
        data-fitted={isFitted ? "" : undefined}
        data-popup-open={isOpen ? "" : undefined}
        onClick={() => (isOpen ? close() : open(false))}
        onKeyDown={onKey}
        // The focus gone elsewhere (a field focused by the screen, the window left), the list closes.
        onBlur={() => {
          if (isOpen) {
            close();
          }
        }}
        // Space, taken on its press, would press the button again as it is let go.
        onKeyUp={(event) => {
          if (event.key === " ") {
            event.preventDefault();
          }
        }}
      >
        <span
          className="ui-select-value"
          data-placeholder={chosenOption === undefined ? "" : undefined}
        >
          {ValueIcon === undefined ? null : <ValueIcon aria-hidden />}
          {chosenOption?.label ?? placeholder}
        </span>
        <span className="ui-select-icon" aria-hidden="true">
          <ChevronsUpDownIcon />
        </span>
      </button>
      {name === undefined ? null : (
        <input type="hidden" name={name} value={chosen ?? ""} disabled={isDisabled} />
      )}
      {active === undefined
        ? null
        : createPortal(
            // The positioner is what the layer places; the list is drawn inside it. A press in the
            // list leaves the focus on the select, which holds the keys of the list.
            // biome-ignore lint/a11y/noStaticElementInteractions: the press is the select's, not this frame's.
            <div
              ref={layer.popup}
              className="ui-popup-positioner"
              onMouseDown={(event) => event.preventDefault()}
            >
              <div ref={list} className="ui-popup ui-select-popup">
                <div
                  id={listId}
                  role="listbox"
                  aria-labelledby={isLabelHidden ? undefined : labelId}
                  aria-label={isLabelHidden ? nameOf({ label, optional }) : undefined}
                  className="ui-select-list"
                >
                  {options.map((option) => {
                    const isActive = option.value === active.value;
                    const isChosen = option.value === chosen;
                    return (
                      // The option is active by `aria-activedescendant`, never focused, and its keys
                      // are those of the select, as the Authoring Practices' select-only combobox has them.
                      // biome-ignore lint/a11y/useFocusableInteractive: active, never focused.
                      // biome-ignore lint/a11y/useKeyWithClickEvents: its keys are the select's.
                      <div
                        key={option.value}
                        ref={(element) => {
                          if (element === null) {
                            shown.current.delete(option.value);
                          } else {
                            shown.current.set(option.value, element);
                          }
                        }}
                        id={optionId(option.value)}
                        role="option"
                        aria-selected={isChosen}
                        className="ui-popup-item ui-select-option"
                        data-highlighted={isActive ? "" : undefined}
                        data-focus-visible={isActive && active.isByKeyboard ? "" : undefined}
                        {...whenPointerMoves(() => {
                          if (!isActive || active.isByKeyboard) {
                            setActive({ value: option.value, isByKeyboard: false });
                          }
                        })}
                        onClick={() => choose(option.value)}
                      >
                        <div>{option.label}</div>
                        {isChosen ? (
                          <span className="ui-select-icon" aria-hidden="true">
                            <CheckIcon />
                          </span>
                        ) : null}
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>,
            container,
          )}
      {messages}
    </div>
  );
}
