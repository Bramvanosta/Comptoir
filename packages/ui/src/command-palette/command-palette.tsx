import {
  type KeyboardEvent,
  type ReactElement,
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import { type Icon, SearchIcon } from "../icons.tsx";
import { useLayer } from "../layer/layer.ts";
import { Kbd } from "../marks/marks.tsx";
import { useOverlayContainer } from "../overlay-layer/overlay-layer.tsx";
import { whenPointerMoves } from "../pointer/pointer.ts";
import { revealInList } from "../reveal/reveal.ts";
import { valueAfterKey, Walk } from "../roving/roving.ts";

/** The key that chooses the result highlighted, shown beside what it does. */
const RETURN_KEY = "⏎";

/**
 * A result of the palette: its name, its badge or a bare icon before it, and at its end what it
 * is or is worth, or the keys that run it.
 */
export type PaletteResult = {
  /** What tells the result apart from every other of the palette, given back when it is chosen. */
  readonly key: string;
  readonly label: string;
  /** What it is or what it is worth, at its end, muted: "catégorie, 4 recettes". */
  readonly detail?: string;
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon };
  /** An icon drawn without a badge, for a result that is a command. */
  readonly icon?: Icon;
  /** The keys that run it, at its end: "⌘N". */
  readonly keys?: string;
  /** What Return does to it, said at its end with ⏎ in place of its detail while it is highlighted: "Ouvrir". */
  readonly action?: string;
};

/** A group of results under its title, in the order given. */
export type PaletteGroup = {
  readonly key: string;
  readonly title: string;
  readonly results: readonly PaletteResult[];
};

export type CommandPaletteProps = {
  /** The name of the palette: "Aller à". */
  readonly label: string;
  /** The name of its field, for assistive technology. */
  readonly fieldLabel: string;
  readonly value: string;
  readonly onValueChange: (value: string) => void;
  /** The most characters the field takes, counted as the input counts them (UTF-16 units). */
  readonly maxLength?: number;
  readonly groups: readonly PaletteGroup[];
  readonly onChoose: (key: string) => void;
  /** Escape, or a press beside it: its owner closes it. */
  readonly onClose: () => void;
  /** The key that closes it, shown at the end of its field: "Échap". */
  readonly closeKey: string;
  /** What the keys do, at its foot, muted: "↑ ↓ pour choisir". */
  readonly hints: readonly string[];
  /** What the results are, said politely each time they change: how many there are. */
  readonly status: string;
  /** Said under the field in place of the results when there is none: "Aucun résultat". */
  readonly none?: string;
  /** What could not be done, under the field: a search or a command that failed. */
  readonly notice?: string;
};

/**
 * The result the arrows or the pointer are on, and whether the keyboard put it there; the first,
 * as the text typed changes.
 */
type Active = { readonly key: string; readonly isByKeyboard: boolean } | "first";

const FIRST = "first";

/** The element that had the focus as the palette opened, the body left out. */
function focusedBefore(): HTMLElement | undefined {
  const focused = document.activeElement;
  return focused instanceof HTMLElement && focused !== document.body ? focused : undefined;
}

function ResultShown({
  result,
  isHighlighted,
}: {
  readonly result: PaletteResult;
  readonly isHighlighted: boolean;
}): ReactElement {
  const { badge, icon: Mark, action } = result;
  const isActionSaid = isHighlighted && action !== undefined;
  const detail = isActionSaid ? action : result.detail;
  const keys = isActionSaid ? RETURN_KEY : result.keys;
  return (
    <>
      {badge === undefined ? null : (
        <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Line} />
      )}
      {Mark === undefined ? null : <Mark aria-hidden className="ui-palette-mark" />}
      <span className="ui-palette-label">{result.label}</span>
      {detail === undefined && keys === undefined ? null : (
        <span className="ui-palette-end">
          {detail === undefined ? null : (
            <>
              {" "}
              <span className="ui-palette-detail">{detail}</span>
            </>
          )}
          {keys === undefined ? null : <Kbd>{keys}</Kbd>}
        </span>
      )}
    </>
  );
}

/**
 * Prune A's `CommandPalette`, "Aller à": one field over the content column, the results under it
 * in their groups, the first highlighted, and the keys at its foot. It is mounted open, and its
 * owner unmounts it to close it. A modal popup of the layer: its field takes the focus, Tab stays
 * inside it and the rest of the page is hidden from assistive technology; Escape or a press beside
 * it asks its owner to close it, the press going on to what it landed on, and the focus goes back
 * where it was as it opened. The field is the combobox of the Authoring Practices: the focus stays
 * in it while the up and down arrows walk the results, round from one end to the other, the one
 * they are on kept in view; Return or a click chooses it. The results are the owner's: the palette
 * filters nothing. While a text is being composed (an input method), the arrows and Return are the
 * composition's.
 */
export function CommandPalette({
  label,
  fieldLabel,
  value,
  onValueChange,
  maxLength,
  groups,
  onChoose,
  onClose,
  closeKey,
  hints,
  status,
  none,
  notice,
}: CommandPaletteProps): ReactElement {
  const [active, setActive] = useState<Active>(FIRST);
  // Read from the composition's own events, never `isComposing`, which WebKit gets wrong.
  const isComposing = useRef(false);
  const input = useRef<HTMLInputElement | null>(null);
  const popup = useRef<HTMLDivElement | null>(null);
  const list = useRef<HTMLDivElement | null>(null);
  const shown = useRef(new Map<string, HTMLElement>());
  // What had the focus as it opened, which takes it back as it closes.
  const [opener] = useState(focusedBefore);
  const layer = useLayer({
    isOpen: true,
    isModal: true,
    initialFocus: input,
    onEscape: onClose,
    onPressOutside: onClose,
  });
  const container = useOverlayContainer() ?? document.body;
  const { trigger, popup: holdPopup } = layer;
  // The layer holds a popup against its trigger: opened by a key, the palette has none, and what
  // had the focus stands in for it, or the palette itself when nothing had it.
  useLayoutEffect(() => {
    trigger(opener ?? popup.current);
  }, [trigger, opener]);
  const keepPopup = useCallback(
    (node: HTMLDivElement | null) => {
      holdPopup(node);
      popup.current = node;
    },
    [holdPopup],
  );

  const keys = groups.flatMap((group) => group.results.map((result) => result.key));
  const activeKey = active !== FIRST && keys.includes(active.key) ? active.key : keys[0];
  const id = useId();
  const listId = `${id}-results`;
  const resultId = (key: string): string => `${id}-result-${encodeURIComponent(key)}`;
  const titleId = (key: string): string => `${id}-group-${encodeURIComponent(key)}`;

  // The result the keyboard moved to is scrolled into view in the list.
  const revealed = typeof active === "object" && active.isByKeyboard ? activeKey : undefined;
  useEffect(() => {
    if (revealed !== undefined) {
      revealInList(list.current, shown.current.get(revealed));
    }
  }, [revealed]);

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (isComposing.current || activeKey === undefined) {
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      onChoose(activeKey);
      return;
    }
    const next = valueAfterKey(event, Walk.Proposals, keys, activeKey);
    if (next !== undefined) {
      setActive({ key: next, isByKeyboard: true });
    }
  }

  const hasResults = keys.length > 0;
  return createPortal(
    <div
      ref={keepPopup}
      role="dialog"
      aria-modal="true"
      aria-label={label}
      tabIndex={-1}
      className="ui-palette"
    >
      <div className="ui-palette-query">
        <SearchIcon aria-hidden className="ui-palette-search" />
        <input
          ref={input}
          className="ui-palette-input"
          role="combobox"
          aria-label={fieldLabel}
          aria-autocomplete="list"
          aria-haspopup="listbox"
          aria-expanded={hasResults}
          aria-controls={hasResults ? listId : undefined}
          aria-activedescendant={activeKey === undefined ? undefined : resultId(activeKey)}
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="none"
          spellCheck={false}
          value={value}
          {...(maxLength === undefined ? {} : { maxLength })}
          onChange={(event) => {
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
        />
        <Kbd>{closeKey}</Kbd>
      </div>
      {notice === undefined ? null : <p className="ui-palette-notice">{notice}</p>}
      {hasResults ? (
        // A press in the list leaves the focus in the field, which holds the keys of the list.
        <div
          ref={list}
          id={listId}
          role="listbox"
          tabIndex={-1}
          aria-label={label}
          className="ui-palette-list"
          onMouseDown={(event) => event.preventDefault()}
        >
          {groups.map((group) =>
            group.results.length === 0 ? null : (
              // biome-ignore lint/a11y/useSemanticElements: a fieldset draws its legend apart, and a listbox holds groups of options, not fieldsets.
              <div key={group.key} role="group" aria-labelledby={titleId(group.key)}>
                <div id={titleId(group.key)} role="presentation" className="ui-palette-title">
                  {group.title}
                </div>
                {group.results.map((result) => {
                  const isActive = result.key === activeKey;
                  return (
                    // The result is active by `aria-activedescendant`, never focused, and its
                    // keys are those of the field, as the Authoring Practices' combobox has them.
                    // biome-ignore lint/a11y/useFocusableInteractive: active, never focused.
                    // biome-ignore lint/a11y/useKeyWithClickEvents: its keys are the field's.
                    <div
                      key={result.key}
                      ref={(element) => {
                        if (element === null) {
                          shown.current.delete(result.key);
                        } else {
                          shown.current.set(result.key, element);
                        }
                      }}
                      id={resultId(result.key)}
                      role="option"
                      aria-selected={isActive}
                      className="ui-palette-result"
                      data-highlighted={isActive ? "" : undefined}
                      {...whenPointerMoves(() => {
                        if (!isActive || (typeof active === "object" && active.isByKeyboard)) {
                          setActive({ key: result.key, isByKeyboard: false });
                        }
                      })}
                      onClick={() => onChoose(result.key)}
                    >
                      <ResultShown result={result} isHighlighted={isActive} />
                    </div>
                  );
                })}
              </div>
            ),
          )}
        </div>
      ) : none === undefined ? null : (
        <p className="ui-palette-none">{none}</p>
      )}
      {hints.length === 0 ? null : (
        <p className="ui-palette-hints">
          {hints.map((hint, index) => (
            <span key={hint}>
              {index === 0 ? null : " "}
              {hint}
            </span>
          ))}
        </p>
      )}
      <p className="ui-palette-status" role="status" aria-live="polite">
        {status}
      </p>
    </div>,
    container,
  );
}
