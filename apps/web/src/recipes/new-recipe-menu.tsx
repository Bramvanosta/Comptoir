import { ButtonVariant, Menu, PlusIcon } from "@comptoir/ui";
import { type ReactElement, type RefObject, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { desktopApi } from "../api/desktop-client.ts";
import { Path } from "../routes/paths.ts";

/** The ways of the menu of Nouvelle recette. */
const NewRecipeWay = { Empty: "empty", FromAPhoto: "from-a-photo" } as const;

/**
 * Whether the reading of a photo is on, as the core says it: off until it answers, and off when it
 * does not, so that the button stays the one of today.
 */
export function useReadingIsOn(): boolean {
  const [isOn, setIsOn] = useState(false);
  useEffect(() => {
    let isShown = true;
    desktopApi.readAssistantSettings().then(
      (settings) => {
        if (isShown) {
          setIsOn(settings.on);
        }
      },
      () => undefined,
    );
    return () => {
      isShown = false;
    };
  }, []);
  return isOn;
}

/**
 * "Nouvelle recette" while the reading of a photo is on: Prune A's context menu of its ways, an
 * empty recipe (⌘N), then, after a separator, from a photo (⌥⌘N, the keys of its item in Fichier),
 * whose sheet shows over the list at its own address. The toolbar and the empty list both draw it.
 */
export function NewRecipeMenu({
  onEmpty,
  triggerRef,
}: {
  readonly onEmpty: () => void;
  readonly triggerRef?: RefObject<HTMLElement | null>;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  return (
    <Menu
      trigger={{
        label: t("recipes.list.newRecipe"),
        icon: PlusIcon,
        variant: ButtonVariant.Primary,
      }}
      items={[
        { value: NewRecipeWay.Empty, label: t("recipes.list.emptyRecipe"), shortcut: "⌘N" },
        {
          value: NewRecipeWay.FromAPhoto,
          label: t("recipes.list.fromAPhoto"),
          shortcut: "⌥⌘N",
          isSeparated: true,
        },
      ]}
      onChoose={(way) => {
        if (way === NewRecipeWay.FromAPhoto) {
          void navigate(Path.RecipeFromAPhoto);
        } else {
          onEmpty();
        }
      }}
      {...(triggerRef === undefined ? {} : { triggerRef })}
    />
  );
}
