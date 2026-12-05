import {
  Badge,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  CheckIcon,
  GripVerticalIcon,
  InlineField,
  PencilIcon,
} from "@comptoir/ui";
import {
  type KeyboardEvent,
  type PointerEvent,
  type ReactElement,
  type Ref,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { CATEGORY_COLOUR, categoryIcon } from "./category-shown.ts";
import type { Category } from "./listed-recipes.ts";

/** Which way the keyboard moves a category: one place up, or one place down. */
export const Step = { Up: -1, Down: 1 } as const;
export type Step = (typeof Step)[keyof typeof Step];

// The button of a pointer a drag starts from: the main one, never the one that opens a menu.
const PRIMARY_BUTTON = 0;

const STEP_OF_A_KEY: Readonly<Record<string, Step>> = { ArrowUp: Step.Up, ArrowDown: Step.Down };

/** What a row asks of the popover that holds it. */
export type CategoryRowActions = {
  readonly onChosen: (category: Category) => void;
  /** Sends the new name; says why it was refused, or nothing once it is the category's. */
  readonly onRenamed: (category: Category, name: string) => Promise<string | undefined>;
  readonly onStepped: (category: Category, step: Step) => void;
  /** The handle let go at a height of the window, which says the place it goes to. */
  readonly onDropped: (category: Category, clientY: number) => void;
};

/** The choice of a category: its badge and its name, checked before them when it is the recipe's. */
function CategoryChoice({
  category,
  isCurrent,
  onChosen,
  choiceRef,
}: {
  readonly category: Category;
  readonly isCurrent: boolean;
  readonly onChosen: (category: Category) => void;
  readonly choiceRef: Ref<HTMLButtonElement> | undefined;
}): ReactElement {
  return (
    <button
      type="button"
      ref={choiceRef}
      className="category-picker-choice"
      aria-current={isCurrent ? "true" : undefined}
      onClick={() => onChosen(category)}
    >
      <span className="category-picker-check">{isCurrent ? <CheckIcon aria-hidden /> : null}</span>
      <Badge
        colour={CATEGORY_COLOUR[category.colour]}
        icon={categoryIcon(category.icon)}
        size={BadgeSize.Menu}
      />
      <span className="category-picker-name">{category.name}</span>
    </button>
  );
}

/**
 * The handle a category is moved by: dragged with a pointer to another row, or moved one place
 * with the up and down arrows, which the hint it is described by says.
 */
function Handle({
  category,
  hintId,
  actions,
}: {
  readonly category: Category;
  readonly hintId: string;
  readonly actions: CategoryRowActions;
}): ReactElement {
  const { t } = useTranslation();
  const [isDragged, setIsDragged] = useState(false);

  function onKeyDown(event: KeyboardEvent<HTMLButtonElement>): void {
    const step = STEP_OF_A_KEY[event.key];
    if (step !== undefined) {
      event.preventDefault();
      actions.onStepped(category, step);
    }
  }
  function onPointerDown(event: PointerEvent<HTMLButtonElement>): void {
    if (event.button !== PRIMARY_BUTTON) {
      return;
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    setIsDragged(true);
  }
  function onPointerUp(event: PointerEvent<HTMLButtonElement>): void {
    if (isDragged) {
      setIsDragged(false);
      actions.onDropped(category, event.clientY);
    }
  }

  return (
    <button
      type="button"
      className="category-picker-handle"
      aria-label={t("recipes.category.move", { name: category.name })}
      aria-describedby={hintId}
      data-dragged={isDragged ? "" : undefined}
      onKeyDown={onKeyDown}
      onPointerDown={onPointerDown}
      onPointerUp={onPointerUp}
      onPointerCancel={() => setIsDragged(false)}
    >
      <GripVerticalIcon aria-hidden />
    </button>
  );
}

/**
 * The name of a category typed in place of its choice. Enter or leaving the field sends it;
 * Escape puts it back and ends the renaming, the focus back on the button that started it.
 */
function NameInPlace({
  category,
  onRenamed,
  onEnded,
}: {
  readonly category: Category;
  readonly onRenamed: CategoryRowActions["onRenamed"];
  readonly onEnded: (isFocusGivenBack: boolean) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [error, setError] = useState<string | undefined>(undefined);
  const place = useRef<HTMLSpanElement>(null);
  const holdsTheFocus = () => place.current?.contains(document.activeElement) === true;
  // Renaming starts in the field, which the button that started it has just shown.
  useEffect(() => {
    place.current?.querySelector("input")?.focus();
  }, []);

  async function rename(typed: string): Promise<boolean> {
    const refusal = await onRenamed(category, typed);
    setError(refusal);
    if (refusal === undefined) {
      onEnded(holdsTheFocus());
    }
    return refusal === undefined;
  }

  return (
    <span ref={place} className="category-picker-renaming">
      <InlineField
        label={t("recipes.category.name", { name: category.name })}
        value={category.name}
        maxLength={LONGEST_NAME}
        onCommit={rename}
        onRevert={() => {
          setError(undefined);
          onEnded(holdsTheFocus());
        }}
        {...(error === undefined ? {} : { error })}
      />
    </span>
  );
}

/**
 * A category of the popover, a row of a menu: its choice, which a name typed in place replaces
 * while it is renamed, then its handle and the button that renames it, shown under the pointer.
 */
export function CategoryRow({
  category,
  isCurrent,
  hintId,
  choiceRef,
  actions,
}: {
  readonly category: Category;
  readonly isCurrent: boolean;
  readonly hintId: string;
  /** For the choice the focus goes to when the popover opens. */
  readonly choiceRef?: Ref<HTMLButtonElement>;
  readonly actions: CategoryRowActions;
}): ReactElement {
  const { t } = useTranslation();
  const [isRenamed, setIsRenamed] = useState(false);
  const renameButton = useRef<HTMLElement>(null);
  const isFocusToGiveBack = useRef(false);
  // Once the field has left, never before: moving the focus out of it would commit it. In the
  // same commit, before the popover sees the focus gone from it and closes.
  useLayoutEffect(() => {
    if (!isRenamed && isFocusToGiveBack.current) {
      isFocusToGiveBack.current = false;
      renameButton.current?.focus();
    }
  }, [isRenamed]);

  return (
    <li
      className="category-picker-row"
      data-current={isCurrent ? "" : undefined}
      data-renamed={isRenamed ? "" : undefined}
      // Escape in the name typed in place ends the renaming alone: the popover stays open.
      onKeyDown={(event) => isRenamed && event.key === "Escape" && event.stopPropagation()}
    >
      {isRenamed ? (
        <NameInPlace
          category={category}
          onRenamed={actions.onRenamed}
          onEnded={(isFocusGivenBack) => {
            isFocusToGiveBack.current = isFocusGivenBack;
            setIsRenamed(false);
          }}
        />
      ) : (
        <CategoryChoice
          category={category}
          isCurrent={isCurrent}
          onChosen={actions.onChosen}
          choiceRef={choiceRef}
        />
      )}
      <Handle category={category} hintId={hintId} actions={actions} />
      <Button
        ref={renameButton}
        variant={ButtonVariant.Quiet}
        size={ButtonSize.Small}
        isSquare
        aria-label={t("recipes.category.rename", { name: category.name })}
        onClick={() => setIsRenamed(true)}
      >
        <PencilIcon aria-hidden />
      </Button>
    </li>
  );
}
