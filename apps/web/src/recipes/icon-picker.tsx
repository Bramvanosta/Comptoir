import {
  type BadgeColour,
  type BadgeSize,
  type Icon,
  type IconChoice,
  IconSearch,
  IconSearchLook,
  iconChoiceOf,
  Popover,
  TriggerLook,
} from "@comptoir/ui";
import { type ReactElement, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { desktopApi } from "../api/desktop-client.ts";
import "./icon-picker.css";

/**
 * The icons the core's search of the catalogue proposes for a text, each with the name the core
 * gives it and the hue of the catalogue; a key this version does not draw is left out. None when
 * the core does not answer: the grid says so.
 */
export async function iconsProposed(text: string): Promise<readonly IconChoice[]> {
  try {
    const { icons } = await desktopApi.searchIcons(text);
    return icons.flatMap(({ key, name }) => {
      const choice = iconChoiceOf(key);
      return choice === undefined ? [] : [{ ...choice, name }];
    });
  } catch {
    return [];
  }
}

/** How many icons the creation of a category offers: one row, with the button of the catalogue. */
export const ICONS_SHOWN = 7;

/**
 * The search of the grid of an object: what is typed, or while nothing is, the object's name,
 * whose icons come first, then every other icon of the catalogue.
 */
export function searchOfAnObject(name: string): (typed: string) => Promise<readonly IconChoice[]> {
  return async (typed) => {
    if (typed.trim() !== "") {
      return iconsProposed(typed);
    }
    const [ofTheName, every] = await Promise.all([iconsProposed(name), iconsProposed("")]);
    const kept = new Set(ofTheName.map(({ key }) => key));
    return [...ofTheName, ...every.filter(({ key }) => !kept.has(key))];
  };
}

export type IconPickerProps = {
  /** The key of the object's icon, as the core keeps it. */
  readonly icon: string;
  /** The object's name, which the core's search is asked while nothing is typed. */
  readonly name: string;
  /** The badge as the object shows it: its hue and its icon drawn. */
  readonly badge: { readonly colour: BadgeColour; readonly icon: Icon };
  readonly size: BadgeSize;
  /** What the popover is: "Icône de la recette". */
  readonly title: string;
  /**
   * Writes the icon chosen through the core: answers nothing once it is kept, or what to say when
   * it was not.
   */
  readonly onChoose: (key: string) => Promise<string | undefined>;
};

/**
 * The badge of a recipe or an article, which opens the grid of the catalogue, named by its title
 * but showing none, as the mockup draws it: a field whose text the core searches, and the compact
 * grid of the emoji picker of macOS, the whole catalogue by its groups while nothing is typed with
 * the bar of the groups under it, the icons the core answers once something is, each named under
 * the pointer, the object's own marked and highlighted. A
 * click on an icon, or Return on the one highlighted, writes it through the core and closes the
 * popover, the focus back on the badge; a refusal is said in the popover, which stays open.
 */
export function IconPicker({
  icon,
  name: objectName,
  badge,
  size,
  title,
  onChoose,
}: IconPickerProps): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const name = iconChoiceOf(icon)?.name;
  const search = useMemo(() => searchOfAnObject(objectName), [objectName]);

  function openOrClose(isOpened: boolean): void {
    setIsOpen(isOpened);
    setRefusal(undefined);
  }

  async function choose(key: string): Promise<void> {
    if (key === icon) {
      openOrClose(false);
      return;
    }
    const refused = await onChoose(key);
    if (refused === undefined) {
      openOrClose(false);
      return;
    }
    setRefusal(refused);
  }

  return (
    <Popover
      trigger={{
        look: TriggerLook.Badge,
        label: name === undefined ? title : t("icons.badge", { name }),
        colour: badge.colour,
        icon: badge.icon,
        size,
      }}
      label={title}
      open={isOpen}
      onOpenChange={openOrClose}
    >
      <div className="icon-picker-grid">
        <IconSearch
          label={t("icons.search")}
          gridLabel={t("icons.grid")}
          search={search}
          onChoose={(key) => void choose(key)}
          current={icon}
          look={IconSearchLook.Compact}
          byGroups
          groupsLabel={t("icons.groups")}
          nothingFound={t("icons.nothingFound")}
        />
      </div>
      {refusal === undefined ? null : (
        <p className="icon-picker-refusal" role="alert">
          {refusal}
        </p>
      )}
    </Popover>
  );
}
