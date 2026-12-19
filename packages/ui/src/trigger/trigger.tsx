import type { ReactElement } from "react";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import { ButtonSize, ButtonVariant } from "../button/button.tsx";
import { ChevronDownIcon, ChevronsUpDownIcon, type Icon } from "../icons.tsx";

/**
 * How the control that opens a menu, a popover or a dialog looks: a button, a chip as the facts
 * of a header are (the category of a recipe, which opens the choice of another), a point of a
 * curve (a price, which opens its correction), the text of the line it is in (the yield in the
 * subtitle of a recipe, which opens its form), a tag of a header (the unit of an article, which
 * opens its conversions), or the badge of an object (the icon of a recipe or an article, which
 * opens the grid of the catalogue), or a pop-up button as a select draws it, for a menu whose
 * entries say more than a select's options (a price, a line under the label), or a segment of a
 * segmented control whose way is chosen from a menu (the month of a period).
 */
export const TriggerLook = {
  Button: "button",
  Chip: "chip",
  Point: "point",
  Text: "text",
  Tag: "tag",
  Badge: "badge",
  PopUp: "pop-up",
  Segment: "segment",
} as const;
export type TriggerLook = (typeof TriggerLook)[keyof typeof TriggerLook];

/** A trigger drawn as a button: its label, with an icon before it, or its icon alone. */
export type ButtonTrigger = {
  readonly look?: typeof TriggerLook.Button;
  readonly label: string;
  readonly icon?: Icon;
  /** A trigger that shows its icon alone, as wide as it is high: the label names it, unseen. */
  readonly isLabelHidden?: boolean;
  readonly variant?: ButtonVariant;
  readonly size?: ButtonSize;
};

/**
 * A trigger drawn as a chip: its label, with the badge of what it names before it, and a detail
 * after it, small and muted, as "par fournée" after the yield of a recipe.
 */
export type ChipTrigger = {
  readonly look: typeof TriggerLook.Chip;
  readonly label: string;
  /**
   * The name assistive technology hears, for a chip whose label alone does not say what it
   * changes: "Catégorie : Tartes et flans" for a chip that shows "Tartes et flans".
   */
  readonly name?: string;
  readonly detail?: string;
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon };
};

/** How a point of a curve is marked: on its line, the current one, or one that waits, open. */
export const PointTone = { Past: "past", Current: "current", Waiting: "waiting" } as const;
export type PointTone = (typeof PointTone)[keyof typeof PointTone];

/**
 * A trigger drawn as a point of a curve: a mark in the middle of a round target a finger finds,
 * named by its label alone, unseen, since the curve labels the point to the eye.
 */
export type PointTrigger = {
  readonly look: typeof TriggerLook.Point;
  readonly label: string;
  readonly tone?: PointTone;
};

/**
 * A trigger drawn as the text of the line it is in, as Prune A draws it: a fact of a subtitle, "12 pièces par fournée", which opens what changes it.
 */
export type TextTrigger = {
  readonly look: typeof TriggerLook.Text;
  readonly label: string;
  /** The name assistive technology hears, for a text that alone does not say what it changes. */
  readonly name?: string;
  /** An icon before the text, as the lock of an offer chosen on a line. */
  readonly icon?: Icon;
  /** A chevron after the text, underlined dotted, as a pop-up in a line of text is drawn. */
  readonly isPopUp?: boolean;
};

/** A trigger drawn as a `Tag` of a header, as Prune A draws the facts of an article: "En grammes". */
export type TagTrigger = {
  readonly look: typeof TriggerLook.Tag;
  readonly label: string;
  /** The name assistive technology hears, for a tag that alone does not say what it changes. */
  readonly name?: string;
};

/**
 * A trigger drawn as the `Badge` of an object, its icon on the square of its hue: the icon of a
 * recipe in its toolbar, of an article in its inspector. Its label names it, unseen.
 */
export type BadgeTrigger = {
  readonly look: typeof TriggerLook.Badge;
  /** The name assistive technology hears: "Icône : Tartelette". */
  readonly label: string;
  readonly colour: BadgeColour;
  readonly icon: Icon;
  readonly size?: BadgeSize;
};

/**
 * A trigger drawn as Prune A's `PopUpButton`, the look of a select: the entry chosen, an icon
 * before it when it has one, and the chevrons after it. Its name says what it chooses ("Variante :
 * 70 %"). A choice that is missing something is drawn in the warning: its border in `--warn`, as
 * the mockup draws the name of a step that is no appliance of the venue.
 */
export type PopUpTrigger = {
  readonly look: typeof TriggerLook.PopUp;
  /** What it chooses, muted before the entry chosen: "Marge sur". */
  readonly prefix?: string;
  /** The entry chosen, which it shows. */
  readonly label: string;
  readonly name: string;
  /** An icon before the entry: the flame of an appliance, the triangle of a warning. */
  readonly icon?: Icon;
  readonly isWarned?: boolean;
  /** The identifier of what is said under it, its hint, as a field's control takes it. */
  readonly describedBy?: string;
};

/**
 * A trigger drawn as a segment of a `Segmented`, raised when its way is the one chosen, a chevron
 * after its label: the first way of "Période", which names the month chosen and opens the months.
 */
export type SegmentTrigger = {
  readonly look: typeof TriggerLook.Segment;
  /** The way, as the segment shows it: "Novembre". */
  readonly label: string;
  /** The name assistive technology hears, which says what the menu chooses: "Mois : Novembre". */
  readonly name: string;
  /** Whether its way is the one chosen in the control, announced as the current one. */
  readonly isChecked: boolean;
};

/** What a menu, a popover or a dialog is opened by, as its owner describes it. */
export type Trigger =
  | ButtonTrigger
  | SegmentTrigger
  | PopUpTrigger
  | ChipTrigger
  | PointTrigger
  | TextTrigger
  | TagTrigger
  | BadgeTrigger;

/** The attributes that give the element of a trigger its look and, for an icon alone, its name. */
export type TriggerAttributes = {
  readonly className: string;
  readonly "aria-label"?: string;
  readonly "aria-describedby"?: string;
  readonly "data-variant"?: ButtonVariant;
  readonly "data-size"?: ButtonSize | BadgeSize;
  readonly "data-colour"?: BadgeColour;
  readonly "data-icon-holder"?: "";
  readonly "data-square"?: "";
  readonly "data-badged"?: "";
  readonly "data-tone"?: PointTone;
  readonly "data-warned"?: "";
  readonly "data-checked"?: "";
  readonly "data-unchecked"?: "";
  readonly "aria-current"?: "true";
};

/**
 * The look of a trigger, in the classes of the button and of the chip: the element is the button of
 * the menu, the popover or the dialog, which handles the keyboard and the pointer, drawn as those
 * components are.
 */
export function attributesOf(trigger: Trigger): TriggerAttributes {
  if (trigger.look === TriggerLook.Point) {
    return {
      className: "ui-point ui-trigger",
      "aria-label": trigger.label,
      "data-tone": trigger.tone ?? PointTone.Past,
    };
  }
  if (trigger.look === TriggerLook.Badge) {
    return {
      className: "ui-badge ui-badge-trigger ui-trigger",
      "aria-label": trigger.label,
      "data-colour": trigger.colour,
      "data-size": trigger.size ?? BadgeSize.Medium,
      // Hovered, its icon plays its motion, as a badge's does.
      "data-icon-holder": "",
    };
  }
  if (trigger.look === TriggerLook.Tag) {
    return {
      className: "ui-tag ui-tag-trigger ui-trigger",
      ...(trigger.name === undefined ? {} : { "aria-label": trigger.name }),
    };
  }
  if (trigger.look === TriggerLook.PopUp) {
    return {
      className: "ui-input ui-select ui-trigger",
      "aria-label": trigger.name,
      ...(trigger.describedBy === undefined ? {} : { "aria-describedby": trigger.describedBy }),
      ...(trigger.isWarned === true ? { "data-warned": "" } : {}),
    };
  }
  if (trigger.look === TriggerLook.Segment) {
    return {
      className: "ui-segment ui-trigger",
      "aria-label": trigger.name,
      ...(trigger.isChecked
        ? { "data-checked": "", "aria-current": "true" }
        : { "data-unchecked": "" }),
    };
  }
  if (trigger.look === TriggerLook.Text) {
    return {
      className: "ui-text-trigger ui-trigger",
      ...(trigger.name === undefined ? {} : { "aria-label": trigger.name }),
    };
  }
  if (trigger.look === TriggerLook.Chip) {
    return {
      className: "ui-chip ui-trigger",
      ...(trigger.name === undefined ? {} : { "aria-label": trigger.name }),
      ...(trigger.badge === undefined ? {} : { "data-badged": "" }),
    };
  }
  const isLabelHidden = trigger.isLabelHidden === true;
  return {
    className: "ui-button ui-trigger",
    "data-variant": trigger.variant ?? ButtonVariant.Secondary,
    "data-size": trigger.size ?? ButtonSize.Medium,
    ...(isLabelHidden ? { "aria-label": trigger.label, "data-square": "" } : {}),
  };
}

/** What a trigger shows: its icon or its badge, and its label unless it is hidden; a point its mark. */
export function TriggerContent({ trigger }: { readonly trigger: Trigger }): ReactElement {
  if (trigger.look === TriggerLook.Point) {
    return <span className="ui-point-mark" aria-hidden="true" />;
  }
  if (trigger.look === TriggerLook.Text) {
    const { icon: TextIcon, isPopUp = false } = trigger;
    if (TextIcon === undefined && !isPopUp) {
      return <span className="ui-text-trigger-label">{trigger.label}</span>;
    }
    return (
      <span className="ui-text-trigger-label" data-pop-up={isPopUp ? "" : undefined}>
        {TextIcon === undefined ? null : <TextIcon aria-hidden />}
        <span className="ui-text-trigger-text">{trigger.label}</span>
        {isPopUp ? <ChevronDownIcon aria-hidden /> : null}
      </span>
    );
  }
  if (trigger.look === TriggerLook.Tag) {
    return <>{trigger.label}</>;
  }
  if (trigger.look === TriggerLook.Segment) {
    return (
      <>
        {trigger.label}
        <ChevronDownIcon className="ui-segment-chevron" aria-hidden />
      </>
    );
  }
  if (trigger.look === TriggerLook.PopUp) {
    const { icon: PopUpIcon } = trigger;
    return (
      <>
        <span className="ui-select-value">
          {PopUpIcon === undefined ? null : <PopUpIcon aria-hidden />}
          {/* The space after the prefix, which a flex item does not draw, keeps it a word of
              the name the trigger reads. */}
          {trigger.prefix === undefined ? null : (
            <span className="ui-select-prefix">{`${trigger.prefix} `}</span>
          )}
          {trigger.label}
        </span>
        <span className="ui-select-icon" aria-hidden="true">
          <ChevronsUpDownIcon />
        </span>
      </>
    );
  }
  if (trigger.look === TriggerLook.Badge) {
    const { icon: BadgeIcon } = trigger;
    return <BadgeIcon aria-hidden />;
  }
  if (trigger.look === TriggerLook.Chip) {
    return (
      <>
        {trigger.badge === undefined ? null : (
          <Badge colour={trigger.badge.colour} icon={trigger.badge.icon} size={BadgeSize.Small} />
        )}
        {trigger.label}
        {trigger.detail === undefined ? null : (
          <>
            {" "}
            <small className="ui-chip-detail">{trigger.detail}</small>
          </>
        )}
      </>
    );
  }
  const { icon: TriggerIcon, isLabelHidden = false, label } = trigger;
  return (
    <>
      {TriggerIcon === undefined ? null : <TriggerIcon aria-hidden />}
      {isLabelHidden ? null : label}
    </>
  );
}
