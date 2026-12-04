import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  type IconChoice,
  iconOfKey,
  LayersIcon,
} from "@comptoir/ui";
import { type KeyboardEvent, type ReactElement, type SubmitEvent, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { LONGEST_NAME } from "../typed-lengths.ts";
import {
  CATEGORY_COLOUR,
  CATEGORY_COLOURS,
  CATEGORY_ICONS,
  type CategoryColour,
  type CategoryIcon,
} from "./category-shown.ts";
import type { CategoryCreationBody } from "./use-category-picker.ts";

/** What the form of a new category holds: a name, and the colour and the icon chosen. */
type TypedCategory = {
  readonly name: string;
  readonly colour: CategoryColour;
  readonly icon: CategoryIcon;
};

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
 * The icons of the catalogue offered, each a tile chosen as a radio button: the one chosen filled
 * with the colour chosen, the others muted on the sunken surface.
 */
function IconChoices({
  colour,
  chosen,
  onChosen,
}: {
  readonly colour: CategoryColour;
  readonly chosen: CategoryIcon;
  readonly onChosen: (icon: CategoryIcon) => void;
}): ReactElement {
  const { t } = useTranslation();
  const name = useId();
  return (
    <fieldset className="category-creation-choices" data-icons="">
      <legend className="visually-hidden">{t("recipes.category.icon")}</legend>
      {CATEGORY_ICONS.map(({ key, name: iconName }: IconChoice) => {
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
    </fieldset>
  );
}

/**
 * The form of a new category, under the list of the popover: its name, its colour among the eight
 * hues and its icon among those of the catalogue offered, the first of each chosen to begin with. The name is sent as typed, and the
 * core's refusal (no name, or a name another category has) is said beside it. Escape in a name being typed keeps it, and the popover stays open.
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
    icon: CATEGORY_ICONS[0]?.key ?? "tartelette",
  });
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const [isSending, setIsSending] = useState(false);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isSending) {
      return;
    }
    setIsSending(true);
    const refused = await onCreate({ name: typed.name, colour: typed.colour, icon: typed.icon });
    setIsSending(false);
    setRefusal(refused);
    if (refused === undefined) {
      setTyped({ ...typed, name: "" });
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
      <Field
        label={t("recipes.category.new")}
        placeholder={t("recipes.category.namePlaceholder")}
        value={typed.name}
        onValueChange={(name) => setTyped({ ...typed, name })}
        maxLength={LONGEST_NAME}
        required
        {...(refusal === undefined ? {} : { error: refusal })}
      />
      <ColourChoice chosen={typed.colour} onChosen={(colour) => setTyped({ ...typed, colour })} />
      <IconChoices
        colour={typed.colour}
        chosen={typed.icon}
        onChosen={(icon) => setTyped({ ...typed, icon })}
      />
      <Button
        type={ButtonType.Submit}
        variant={ButtonVariant.Primary}
        busy={isSending ? t("recipes.category.creating") : undefined}
      >
        {t("recipes.category.create")}
      </Button>
    </form>
  );
}
