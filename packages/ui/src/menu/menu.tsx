import {
  Fragment,
  type KeyboardEvent,
  type ReactElement,
  type Ref,
  useCallback,
  useId,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { useElementRef } from "../element-ref/element-ref.ts";
import type { Icon } from "../icons.tsx";
import { Align, Side, useLayer } from "../layer/layer.ts";
import { useOverlayContainer } from "../overlay-layer/overlay-layer.tsx";
import { whenPointerMoves } from "../pointer/pointer.ts";
import { useLetters, valueAfterKey, Walk } from "../roving/roving.ts";
import { attributesOf, type Trigger, TriggerContent } from "../trigger/trigger.tsx";

/** What an entry of a menu does to what the screen shows: an action, or one that removes. */
export const MenuItemTone = { Plain: "plain", Danger: "danger" } as const;
export type MenuItemTone = (typeof MenuItemTone)[keyof typeof MenuItemTone];

export type MenuItem = {
  /** What the menu tells its owner when the entry is chosen. */
  readonly value: string;
  readonly label: string;
  readonly icon?: Icon;
  readonly tone?: MenuItemTone;
  /** The keys that choose the same from the keyboard, as macOS writes them (`⇧⌘N`), after it. */
  readonly shortcut?: string;
  /** Drawn after a separator, apart from the entries before it: another kind of action. */
  readonly isSeparated?: boolean;
  /** A line under the label, small and muted: what the entry says beside its name. */
  readonly detail?: string;
  /** A figure at the end of the entry, as a price, in the place of keys. */
  readonly figure?: string;
  /**
   * Whether the entry is the one chosen among its own, as a pop-up of macOS marks it: an entry
   * that has the field is one of a choice (`menuitemradio`), marked when it is true.
   */
  readonly isChecked?: boolean;
  /**
   * An entry that does not apply to what the menu acts on, as a menu of macOS greys it: it is
   * reached by the keys and heard as disabled, and choosing it does nothing.
   */
  readonly isDisabled?: boolean;
};

export type MenuProps = {
  readonly trigger: Trigger;
  readonly items: readonly MenuItem[];
  readonly onChoose: (value: string) => void;
  /** The button of the menu, for what an entry opens and gives the focus back to once closed. */
  readonly triggerRef?: Ref<HTMLElement>;
  /** Aligned on the left edge of its trigger, as a choice in a line of text, not on its right. */
  readonly isAlignedOnTheStart?: boolean;
  /** The menu opens: its owner may read its entries then, which it shows once given. */
  readonly onOpen?: () => void;
};

// The menu drops under its trigger at the gap of the mockup's `.menu`, aligned on an edge of it.
const UNDER = { side: Side.Bottom, gap: 6 } as const;

/** Which entry takes the focus when the menu opens: the first, or the last (ArrowUp). */
const From = { First: "first", Last: "last" } as const;
type From = (typeof From)[keyof typeof From];

/** The entry that has the focus, and whether a key gave it. */
type Focused = { readonly value: string; readonly isByKeyboard: boolean };

/**
 * The actions of what a screen shows, behind one trigger: the mockup's menu "…" of a recipe, the
 * menu button of the Authoring Practices. It drops under its trigger, aligned on its right edge.
 * It opens with the pointer, Enter or Space on its first entry, ArrowDown on its first, ArrowUp
 * on its last; the arrow keys go round its entries, Home and End reach its ends, a letter reaches
 * the next entry that starts with it, and Enter, Space or a press chooses one. Escape, Tab and a
 * press outside close it without choosing. Closed, the focus is back on the trigger. Assistive
 * technology hears a menu of items, named by the trigger.
 */
export function Menu({
  trigger,
  items,
  onChoose,
  triggerRef,
  isAlignedOnTheStart = false,
  onOpen,
}: MenuProps): ReactElement {
  const [opened, setOpened] = useState<From | undefined>(undefined);
  const [focused, setFocused] = useState<Focused | undefined>(undefined);
  // Whether what moves the focus next is a key, so that the entry draws its ring (Safari 13.1 has
  // no `:focus-visible`): a press opens with the pointer, its `detail` 0 when a key pressed it.
  const isByKeyboard = useRef(false);
  const isOpen = opened !== undefined;
  const letters = useLetters();
  const close = (): void => {
    setOpened(undefined);
    setFocused(undefined);
    letters.forget();
  };
  const layer = useLayer({
    isOpen,
    placement: { ...UNDER, align: isAlignedOnTheStart ? Align.Start : Align.End },
    onEscape: close,
    onPressOutside: close,
    // Opened, the focus goes to the entry the key asked once the menu is in its place, once per
    // opening, not again when the owner gives new entries: not before, when the layer of the menu
    // is not open yet, and a popover the menu is in would read the focus as gone outside it. A
    // choice opened from its start goes to the entry checked, as a pop-up of macOS does.
    onPlaced: () => {
      const checked = items.find(({ isChecked }) => isChecked === true)?.value;
      const first = opened === From.First ? (checked ?? values[0]) : values[values.length - 1];
      if (opened !== undefined && first !== undefined) {
        entries.current.get(first)?.focus();
      }
    },
  });
  const container = useOverlayContainer() ?? document.body;
  const id = useId();
  const triggerId = `${id}trigger`;
  const menuId = `${id}menu`;
  const entries = useRef(new Map<string, HTMLElement>());
  const values = items.map(({ value }) => value);
  // A choice keeps a column for its mark on every entry, as a pop-up of macOS does.
  const isAChoice = items.some((item) => item.isChecked !== undefined);
  const giveTheTrigger = useElementRef(triggerRef);
  const holdTheTrigger = layer.trigger;
  const triggerOf = useCallback(
    (element: HTMLElement | null) => {
      holdTheTrigger(element);
      giveTheTrigger(element);
    },
    [holdTheTrigger, giveTheTrigger],
  );

  const choose = (value: string): void => {
    if (items.some((item) => item.value === value && item.isDisabled === true)) {
      return;
    }
    close();
    onChoose(value);
  };

  const onTriggerKey = (event: KeyboardEvent): void => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      isByKeyboard.current = true;
      onOpen?.();
      setOpened(event.key === "ArrowDown" ? From.First : From.Last);
    }
  };

  const onEntryKey = (event: KeyboardEvent, value: string): void => {
    if (event.key === "Tab") {
      event.preventDefault();
      close();
      return;
    }
    if (event.key === "Enter" || (event.key === " " && !letters.isSearching(event))) {
      event.preventDefault();
      choose(value);
      return;
    }
    const next =
      valueAfterKey(event, Walk.Menu, values, value) ?? letters.valueAfter(event, items, value);
    if (next !== undefined) {
      isByKeyboard.current = true;
      entries.current.get(next)?.focus();
    }
  };

  return (
    <>
      <button
        ref={triggerOf}
        type="button"
        id={triggerId}
        {...attributesOf(trigger)}
        // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
        tabIndex={0}
        aria-haspopup="menu"
        aria-expanded={isOpen}
        aria-controls={isOpen ? menuId : undefined}
        data-popup-open={isOpen ? "" : undefined}
        onClick={(event) => {
          if (isOpen) {
            close();
          } else {
            isByKeyboard.current = event.detail === 0;
            onOpen?.();
            setOpened(From.First);
          }
        }}
        onKeyDown={onTriggerKey}
      >
        <TriggerContent trigger={trigger} />
      </button>
      {isOpen
        ? createPortal(
            // The positioner is what the layer places; the menu is drawn inside it.
            <div ref={layer.popup} className="ui-popup-positioner">
              <div
                id={menuId}
                role="menu"
                aria-labelledby={triggerId}
                tabIndex={-1}
                className="ui-popup ui-menu"
              >
                {items.map(
                  (
                    {
                      value,
                      label,
                      icon: ItemIcon,
                      tone = MenuItemTone.Plain,
                      shortcut,
                      isSeparated = false,
                      detail,
                      figure,
                      isChecked,
                      isDisabled = false,
                    },
                    index,
                  ) => (
                    <Fragment key={value}>
                      {/* What removes comes last, after a separator, as a menu of macOS has it. */}
                      {index > 0 &&
                      (isSeparated ||
                        (tone === MenuItemTone.Danger &&
                          items[index - 1]?.tone !== MenuItemTone.Danger)) ? (
                        <hr className="ui-menu-separator" />
                      ) : null}
                      {/* biome-ignore lint/a11y/noStaticElementInteractions: its role is an item of the menu, `menuitemradio` in a choice, which the rule reads only when written alone. */}
                      <div
                        ref={(element) => {
                          if (element === null) {
                            entries.current.delete(value);
                          } else {
                            entries.current.set(value, element);
                          }
                        }}
                        role={isChecked === undefined ? "menuitem" : "menuitemradio"}
                        {...(isChecked === undefined ? {} : { "aria-checked": isChecked })}
                        {...(isDisabled ? { "aria-disabled": true } : {})}
                        tabIndex={-1}
                        className="ui-popup-item"
                        data-detailed={detail === undefined ? undefined : ""}
                        data-tone={tone}
                        data-disabled={isDisabled ? "" : undefined}
                        data-highlighted={focused?.value === value ? "" : undefined}
                        data-focus-visible={
                          focused?.value === value && focused.isByKeyboard ? "" : undefined
                        }
                        onFocus={() => setFocused({ value, isByKeyboard: isByKeyboard.current })}
                        {...whenPointerMoves<HTMLDivElement>((event) => {
                          if (event.currentTarget !== document.activeElement) {
                            isByKeyboard.current = false;
                            event.currentTarget.focus();
                          }
                        })}
                        onKeyDown={(event) => onEntryKey(event, value)}
                        onClick={() => choose(value)}
                      >
                        {isAChoice ? (
                          <span className="ui-menu-check" aria-hidden>
                            {isChecked === true ? "\u2713" : ""}
                          </span>
                        ) : null}
                        {ItemIcon === undefined ? null : <ItemIcon aria-hidden />}
                        {detail === undefined ? (
                          label
                        ) : (
                          <span className="ui-menu-label">
                            {label}
                            <small className="ui-menu-detail">{detail}</small>
                          </span>
                        )}
                        {figure === undefined ? null : (
                          <span className="ui-menu-figure">{figure}</span>
                        )}
                        {shortcut === undefined ? null : (
                          <kbd className="ui-menu-shortcut" aria-hidden>
                            {shortcut}
                          </kbd>
                        )}
                      </div>
                    </Fragment>
                  ),
                )}
              </div>
            </div>,
            container,
          )
        : null}
    </>
  );
}
