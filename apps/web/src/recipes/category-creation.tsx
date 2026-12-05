import {
  Button,
  ButtonType,
  ButtonVariant,
  EllipsisIcon,
  Field,
  type IconChoice,
  IconSearch,
  IconSearchLook,
  iconOfKey,
  LayersIcon,
} from "@comptoir/ui";
import {
  type KeyboardEvent,
  type ReactElement,
  type SubmitEvent,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { LONGEST_NAME } from "../typed-lengths.ts";
import {
  CATEGORY_COLOUR,
  CATEGORY_COLOURS,
  CATEGORY_ICONS,
  type CategoryColour,
  type CategoryIcon,
} from "./category-shown.ts";
import { ICONS_SHOWN, iconsProposed, searchOfAnObject } from "./icon-picker.tsx";
import type { CategoryCreationBody } from "./use-category-picker.ts";

/**
 * What the form of a new category holds: a name, the colour chosen, and the icon chosen by hand,
 * none until one is.
 */
type TypedCategory = {
  readonly name: string;
  readonly colour: CategoryColour;
  readonly icon: CategoryIcon | undefined;
};

/** The first icons of the group of a category, which a name not typed yet is offered. */
const FIRST_OF_THE_GROUP = CATEGORY_ICONS.slice(0, ICONS_SHOWN);

/**
 * The icons offered for the name typed: those the core's search proposes for it, the first of
 * the group after them up to a row; the first of the group while no name is typed.
 */
function useIconsOffered(name: string): readonly IconChoice[] {
  const [offered, setOffered] = useState<readonly IconChoice[]>(FIRST_OF_THE_GROUP);
  useEffect(() => {
    if (name.trim() === "") {
      setOffered(FIRST_OF_THE_GROUP);
      return undefined;
    }
    let isLatest = true;
    void iconsProposed(name).then((proposed) => {
      if (!isLatest) {
        return;
      }
      const kept = new Set(proposed.map(({ key }) => key));
      setOffered(
        [...proposed, ...CATEGORY_ICONS.filter(({ key }) => !kept.has(key))].slice(0, ICONS_SHOWN),
      );
    });
    return () => {
      isLatest = false;
    };
  }, [name]);
  return offered;
}

/** The first of the colours: the set the API describes is never empty, and the form starts on it. */
function firstOf<Value>(values: readonly Value[], fallback: Value): Value {
  return values[0] ?? fallback;
}

/** The colours offered, each a swatch in its token, chosen as a radio button of the group. */
function ColourChoice({
  chosen,
  onChosen,
}: {
  readonly chosen: CategoryColour;
  readonly onChosen: (colour: CategoryColour) => void;
}): ReactElement {
  const { t } = useTranslation();
  const name = useId();
  return (
    <fieldset className="category-creation-choices" data-swatches="">
      <legend className="visually-hidden">{t("recipes.category.colour")}</legend>
      {CATEGORY_COLOURS.map((colour) => (
        <span key={colour} className="category-creation-option">
          <input
            type="radio"
            name={name}
            value={colour}
            checked={colour === chosen}
            onChange={() => onChosen(colour)}
            aria-label={t(`recipes.category.colours.${colour}`)}
          />
          <span className="category-creation-swatch" data-colour={CATEGORY_COLOUR[colour]} />
        </span>
      ))}
    </fieldset>
  );
}

/**
 * The icons of the catalogue offered for the name typed, each chosen as a radio button: the one
 * chosen filled with the colour chosen, the others muted; then the button that opens the whole
 * catalogue under them.
 */
function IconChoices({
  offered,
  colour,
  chosen,
  onChosen,
  every,
}: {
  readonly offered: readonly IconChoice[];
  readonly colour: CategoryColour;
  readonly chosen: CategoryIcon;
  readonly onChosen: (icon: CategoryIcon) => void;
  readonly every: ReactElement;
}): ReactElement {
  const { t } = useTranslation();
  const name = useId();
  return (
    <fieldset className="category-creation-choices" data-icons="">
      <legend className="visually-hidden">{t("recipes.category.icon")}</legend>
      {offered.map(({ key, name: iconName }: IconChoice) => {
        const Drawn = iconOfKey(key, LayersIcon);
        return (
          <span key={key} className="category-creation-option">
            <input
              type="radio"
              name={name}
              value={key}
              checked={key === chosen}
              onChange={() => onChosen(key)}
              aria-label={iconName}
            />
            <span
              className="category-creation-icon"
              data-colour={key === chosen ? CATEGORY_COLOUR[colour] : undefined}
            >
              <Drawn aria-hidden />
            </span>
          </span>
        );
      })}
      {every}
    </fieldset>
  );
}

/**
 * The icons a form offers: the one chosen in the whole catalogue first when the name does not
 * propose it, then those the name proposes, a row of them.
 */
function iconsInTheRow(
  offered: readonly IconChoice[],
  chosenInTheCatalogue: IconChoice | undefined,
): readonly IconChoice[] {
  if (
    chosenInTheCatalogue === undefined ||
    offered.some(({ key }) => key === chosenInTheCatalogue.key)
  ) {
    return offered;
  }
  return [chosenInTheCatalogue, ...offered].slice(0, ICONS_SHOWN);
}

/**
 * The form of a new category, under the list of the popover, its labels on the left as macOS lays
 * a form out: its name, its colour among the eight hues and its icon among the seven the core's
 * search proposes for its name, or any of the catalogue, which "…" opens under them: the first
 * colour to begin with, and the first icon offered until one is chosen by hand. The name is sent
 * as typed, and the core's refusal (no name, or a name another category has) is said beside it.
 * Escape in a name being typed keeps it, and in the catalogue closes it; the popover stays open.
 */
export function CategoryCreation({
  onCreate,
}: {
  /** Creates the category; says why its name was refused, or nothing once it exists. */
  readonly onCreate: (body: CategoryCreationBody) => Promise<string | undefined>;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState<TypedCategory>({
    name: "",
    colour: firstOf(CATEGORY_COLOURS, "gold"),
    icon: undefined,
  });
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const [isSending, setIsSending] = useState(false);
  const [chosenInTheCatalogue, setChosenInTheCatalogue] = useState<IconChoice | undefined>(
    undefined,
  );
  const [isCatalogueOpen, setIsCatalogueOpen] = useState(false);
  const everyButton = useRef<HTMLButtonElement>(null);
  const catalogue = useRef<HTMLDivElement>(null);
  // The catalogue opened, its search takes the focus, as the grid of an icon does.
  useEffect(() => {
    if (isCatalogueOpen) {
      catalogue.current?.querySelector("input")?.focus();
    }
  }, [isCatalogueOpen]);
  const catalogueId = useId();
  const offered = iconsInTheRow(useIconsOffered(typed.name), chosenInTheCatalogue);
  // The icons the catalogue answered, by key, for the name of the one chosen in it.
  const answered = useRef(new Map<string, IconChoice>());
  const searchOfTheName = useMemo(() => {
    const search = searchOfAnObject(typed.name);
    return async (text: string): Promise<readonly IconChoice[]> => {
      const icons = await search(text);
      for (const icon of icons) {
        answered.current.set(icon.key, icon);
      }
      return icons;
    };
  }, [typed.name]);
  // The icon chosen by hand, while it is offered; the first offered otherwise, the one the name
  // suggests.
  const icon =
    typed.icon !== undefined && offered.some(({ key }) => key === typed.icon)
      ? typed.icon
      : (offered[0]?.key ?? "tartelette");

  function chooseInTheCatalogue(key: CategoryIcon): void {
    setChosenInTheCatalogue(answered.current.get(key));
    setTyped((before) => ({ ...before, icon: key }));
    setIsCatalogueOpen(false);
    everyButton.current?.focus();
  }

  function closeTheCatalogue(event: KeyboardEvent<HTMLDivElement>): void {
    if (event.key === "Escape") {
      event.stopPropagation();
      setIsCatalogueOpen(false);
      everyButton.current?.focus();
    }
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isSending) {
      return;
    }
    setIsSending(true);
    const refused = await onCreate({ name: typed.name, colour: typed.colour, icon });
    setIsSending(false);
    setRefusal(refused);
    if (refused === undefined) {
      setTyped({ ...typed, name: "", icon: undefined });
      setChosenInTheCatalogue(undefined);
    }
  }

  function keepTheName(event: KeyboardEvent<HTMLFormElement>): void {
    const isInTheName = event.target instanceof HTMLInputElement && event.target.type === "text";
    if (event.key === "Escape" && isInTheName && typed.name !== "") {
      event.stopPropagation();
    }
  }

  return (
    <form className="category-creation" noValidate onSubmit={submit} onKeyDown={keepTheName}>
      <p className="category-creation-title">{t("recipes.category.new")}</p>
      <div className="ui-fields-beside category-creation-fields">
        <Field
          label={t("recipes.category.nameLabel")}
          value={typed.name}
          onValueChange={(name) => setTyped({ ...typed, name })}
          maxLength={LONGEST_NAME}
          required
          {...(refusal === undefined ? {} : { error: refusal })}
        />
        <div className="ui-field">
          {/* The set is named by its legend already: shown to the eye alone. */}
          <span className="ui-label" aria-hidden="true">
            {t("recipes.category.colour")}
          </span>
          <ColourChoice
            chosen={typed.colour}
            onChosen={(colour) => setTyped({ ...typed, colour })}
          />
        </div>
        <div className="ui-field">
          <span className="ui-label" aria-hidden="true">
            {t("recipes.category.icon")}
          </span>
          <IconChoices
            offered={offered}
            colour={typed.colour}
            chosen={icon}
            onChosen={(icon) => setTyped({ ...typed, icon })}
            every={
              <button
                ref={everyButton}
                type="button"
                className="category-creation-every"
                aria-label={t("recipes.category.everyIcon")}
                aria-expanded={isCatalogueOpen}
                aria-controls={isCatalogueOpen ? catalogueId : undefined}
                onClick={() => setIsCatalogueOpen(!isCatalogueOpen)}
              >
                <EllipsisIcon aria-hidden />
              </button>
            }
          />
          {typed.name.trim() === "" ? null : (
            <p className="ui-hint">{t("recipes.category.iconsOfTheName")}</p>
          )}
        </div>
      </div>
      {isCatalogueOpen ? (
        // biome-ignore lint/a11y/noStaticElementInteractions: Escape is caught on its way out of the search, which has the focus.
        <div
          ref={catalogue}
          id={catalogueId}
          className="category-creation-catalogue"
          onKeyDown={closeTheCatalogue}
        >
          <IconSearch
            label={t("icons.search")}
            gridLabel={t("icons.grid")}
            search={searchOfTheName}
            onChoose={chooseInTheCatalogue}
            current={icon}
            look={IconSearchLook.Compact}
            nothingFound={t("icons.nothingFound")}
          />
        </div>
      ) : null}
      <div className="category-creation-actions">
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("recipes.category.creating") : undefined}
        >
          {t("recipes.category.create")}
        </Button>
      </div>
    </form>
  );
}
