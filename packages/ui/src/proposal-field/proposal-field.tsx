import {
  type KeyboardEvent,
  type ReactElement,
  type Ref,
  useCallback,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import { FilterChips, type FilterChipsProps } from "../filter-chips/filter-chips.tsx";
import type { Icon } from "../icons.tsx";
import { useLayer } from "../layer/layer.ts";
import { Kbd } from "../marks/marks.tsx";
import { whenPointerMoves } from "../pointer/pointer.ts";
import { revealInList, revealInWindow } from "../reveal/reveal.ts";
import { valueAfterKey, Walk } from "../roving/roving.ts";

/**
 * What the field proposes: a name, what it is said to be under it, its badge or a bare icon before
 * it, and at its end a value (its price) or the keys that choose it.
 */
export type Proposal = {
  /** What tells the proposal apart from the others, given back when it is chosen. */
  readonly key: string;
  readonly label: string;
  readonly detail?: string;
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon };
  /** An icon drawn without a badge, for a proposal that is an action: the plus of a creation. */
  readonly icon?: Icon;
  /** What it is worth, at its end, muted: "3,20 € / kg". */
  readonly value?: string;
  /** The keys that choose it, at its end: "⏎". */
  readonly keys?: string;
};

export type ProposalFieldProps = {
  /** The name of the field, also shown in it while it is empty. */
  readonly label: string;
  /** The name of the list of proposals, for assistive technology. */
  readonly listLabel: string;
  readonly value: string;
  readonly onValueChange: (value: string) => void;
  /** The most characters the field takes, counted as the input counts them (UTF-16 units). */
  readonly maxLength?: number;
  /** The proposals of the text typed: the list opens when there are some. */
  readonly proposals: readonly Proposal[];
  readonly onChoose: (key: string) => void;
  /** What the list says, politely, each time it changes: how many proposals, what else it holds. */
  readonly status: string;
  /** What could not be done, shown above the list: the proposals that could not be read. */
  readonly notice?: string;
  /** Chips that filter the proposals, above the list inside what drops. */
  readonly chips?: FilterChipsProps;
  /** A muted line above the list, which says what it holds: "Aucune proposition". */
  readonly heading?: string;
  /** What the keys do, at the foot of what drops, muted: "↑ ↓ pour choisir". */
  readonly hints?: readonly string[];
  /** The input, for a screen that gives it the focus back. */
  readonly ref?: Ref<HTMLInputElement>;
  /**
   * A field drawn as the text of the row it stands in, without a border nor a ground: the search
   * of the row under a table that adds to it, typed in place of its invitation.
   */
  readonly isBare?: boolean;
};

/**
 * The proposal the arrows or the pointer are on, and whether the keyboard put it there; the
 * first, as the text typed changes, the list opens or the field takes the focus; or none, once
 * the focus left the field for the chips.
 */
type Active = { readonly key: string; readonly isByKeyboard: boolean } | "first" | "none";

const FIRST = "first";
const NONE = "none";

function ProposalShown({ proposal }: { readonly proposal: Proposal }): ReactElement {
  const { badge, icon: Mark, value, keys } = proposal;
  return (
    <>
      {badge === undefined ? null : (
        <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Line} />
      )}
      {Mark === undefined ? null : <Mark aria-hidden className="ui-proposal-mark" />}
      <span className="ui-proposal-text">
        <strong>{proposal.label}</strong>
        {proposal.detail === undefined ? null : (
          <>
            {" "}
            <span className="ui-proposal-detail">{proposal.detail}</span>
          </>
        )}
      </span>
      {value === undefined ? null : (
        <>
          {" "}
          <span className="ui-proposal-value">{value}</span>
        </>
      )}
      {keys === undefined ? null : <Kbd>{keys}</Kbd>}
    </>
  );
}

/**
 * A field that proposes as a person types: the combobox with a list of the Authoring Practices,
 * on the layer of the popups. The focus stays in the field while the up and down arrows walk the
 * proposals, round from one end to the other, the one they are on (`aria-activedescendant`, the
 * first as the list opens) kept in view in the list and in the window; Enter or a click chooses
 * it and closes the list. The down arrow opens a list that was closed on its first proposal, the
 * up arrow on its last; Escape closes it, the text kept, then empties the field. Chips above the
 * list filter it: Tab reaches them, Escape there closes the list and gives the focus back to the
 * field. A press outside, Escape elsewhere in the page (WebKit leaves the focus on the body after
 * a press on a chip), or the focus leaving the field and what drops close the list; a list whose
 * proposals arrive after the focus left the field stays closed. While a text is being composed
 * (an input method), Escape, Enter and the arrows are the composition's. The
 * proposals are the screen's: the field filters nothing itself. What drops is rendered in place,
 * after the field, and not in the overlay layer, so that Tab reaches the chips next and a phone
 * gives it its place in the page. Its status is said by a polite live region while it shows.
 */
export function ProposalField({
  label,
  listLabel,
  value,
  onValueChange,
  maxLength,
  proposals,
  onChoose,
  status,
  notice,
  chips,
  heading,
  hints,
  ref,
  isBare = false,
}: ProposalFieldProps): ReactElement {
  const [isOpen, setIsOpen] = useState(false);
  const [active, setActive] = useState<Active>(FIRST);
  // Read from the composition's own events, never `isComposing`, which WebKit gets wrong: it sends
  // the key that ends a composition after `compositionend`, so the end is taken one task late.
  const isComposing = useRef(false);
  const input = useRef<HTMLInputElement | null>(null);
  const list = useRef<HTMLDivElement | null>(null);
  const shown = useRef(new Map<string, HTMLElement>());
  const isShown = isOpen && proposals.length > 0;
  const keys = proposals.map((proposal) => proposal.key);
  const activeKey =
    !isShown || active === NONE
      ? undefined
      : active !== FIRST && keys.includes(active.key)
        ? active.key
        : keys[0];
  const id = useId();
  const listId = `${id}-proposals`;
  const optionId = (key: string): string => `${id}-proposal-${encodeURIComponent(key)}`;
  const close = (): void => {
    setIsOpen(false);
    setActive(FIRST);
  };
  const layer = useLayer({
    isOpen: isShown,
    onEscape: close,
    onPressOutside: close,
    onFocusOutside: close,
  });
  const { trigger } = layer;
  const keepInput = useCallback(
    (node: HTMLInputElement | null) => {
      trigger(node);
      input.current = node;
      if (typeof ref === "function") {
        return ref(node);
      }
      if (ref !== undefined && ref !== null) {
        ref.current = node;
      }
      return undefined;
    },
    [trigger, ref],
  );

  // The proposal the keyboard moved to is scrolled into view, in the list, then in the window.
  const revealed = typeof active === "object" && active.isByKeyboard ? activeKey : undefined;
  useEffect(() => {
    if (revealed !== undefined) {
      const option = shown.current.get(revealed);
      revealInList(list.current, option);
      revealInWindow(option);
    }
  }, [revealed]);

  function choose(key: string): void {
    close();
    onChoose(key);
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (isComposing.current) {
      return;
    }
    switch (event.key) {
      case "Escape":
        // Taken only when used: on an empty field with no list, it is left to what holds the field.
        if (isShown) {
          event.preventDefault();
          close();
        } else if (value !== "") {
          event.preventDefault();
          onValueChange("");
        }
        return;
      case "Enter":
        if (activeKey !== undefined) {
          event.preventDefault();
          choose(activeKey);
        }
        return;
      default:
        break;
    }
    if (activeKey === undefined) {
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        const reached = event.key === "ArrowDown" ? keys[0] : keys[keys.length - 1];
        setIsOpen(true);
        setActive(reached === undefined ? FIRST : { key: reached, isByKeyboard: true });
      }
      return;
    }
    const next = valueAfterKey(event, Walk.Proposals, keys, activeKey);
    if (next !== undefined) {
      setActive({ key: next, isByKeyboard: true });
    }
  }

  function backToTheField(event: KeyboardEvent<HTMLFieldSetElement>): void {
    if (event.key === "Escape" && event.target !== input.current) {
      event.preventDefault();
      close();
      input.current?.focus();
    }
  }

  return (
    <fieldset className="ui-proposal-field" aria-label={label} onKeyDown={backToTheField}>
      <input
        ref={keepInput}
        className={isBare ? "ui-proposal-bare" : "ui-input"}
        role="combobox"
        aria-label={label}
        aria-autocomplete="list"
        aria-haspopup="listbox"
        aria-expanded={isShown}
        aria-controls={isShown ? listId : undefined}
        aria-activedescendant={activeKey === undefined ? undefined : optionId(activeKey)}
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="none"
        spellCheck={false}
        placeholder={label}
        value={value}
        {...(maxLength === undefined ? {} : { maxLength })}
        onChange={(event) => {
          setIsOpen(true);
          setActive(FIRST);
          onValueChange(event.target.value);
        }}
        onKeyDown={onKeyDown}
        onCompositionStart={() => {
          isComposing.current = true;
        }}
        onCompositionEnd={() => {
          setTimeout(() => {
            isComposing.current = false;
          }, 0);
        }}
        onFocus={() => setActive(FIRST)}
        // The active proposal is the field's: the focus gone to the chips, none is. Gone with no
        // list shown yet, proposals that arrive later do not open it.
        onBlur={() => {
          setActive(NONE);
          if (!isShown) {
            setIsOpen(false);
          }
        }}
      />
      {isShown ? (
        <div ref={layer.popup} className="ui-proposal-popup">
          {chips === undefined ? null : <FilterChips {...chips} />}
          {notice === undefined ? null : <p className="ui-proposal-notice">{notice}</p>}
          {heading === undefined ? null : <p className="ui-proposal-heading">{heading}</p>}
          {/* A press in the list leaves the focus in the field, which holds the keys of the list. */}
          <div
            ref={list}
            id={listId}
            role="listbox"
            tabIndex={-1}
            aria-label={listLabel}
            className="ui-proposal-list"
            onMouseDown={(event) => event.preventDefault()}
          >
            {proposals.map((proposal) => {
              const isActive = proposal.key === activeKey;
              return (
                // The proposal is active by `aria-activedescendant`, never focused, and its keys
                // are those of the field, as the Authoring Practices' combobox has them.
                // biome-ignore lint/a11y/useFocusableInteractive: active, never focused.
                // biome-ignore lint/a11y/useKeyWithClickEvents: its keys are the field's.
                <div
                  key={proposal.key}
                  ref={(element) => {
                    if (element === null) {
                      shown.current.delete(proposal.key);
                    } else {
                      shown.current.set(proposal.key, element);
                    }
                  }}
                  id={optionId(proposal.key)}
                  role="option"
                  aria-selected={isActive}
                  className="ui-proposal"
                  data-highlighted={isActive ? "" : undefined}
                  {...whenPointerMoves(() => {
                    if (!isActive || (typeof active === "object" && active.isByKeyboard)) {
                      setActive({ key: proposal.key, isByKeyboard: false });
                    }
                  })}
                  onClick={() => choose(proposal.key)}
                >
                  <ProposalShown proposal={proposal} />
                </div>
              );
            })}
          </div>
          {hints === undefined || hints.length === 0 ? null : (
            <p className="ui-proposal-hints">
              {hints.map((hint, index) => (
                <span key={hint}>
                  {index === 0 ? null : " "}
                  {hint}
                </span>
              ))}
            </p>
          )}
        </div>
      ) : null}
      <p className="ui-proposal-status" aria-live="polite">
        {isShown ? status : ""}
      </p>
    </fieldset>
  );
}
