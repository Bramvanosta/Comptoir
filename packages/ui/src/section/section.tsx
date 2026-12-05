import type { ReactElement, ReactNode } from "react";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import type { Icon } from "../icons.tsx";

export type SectionProps = {
  readonly children: ReactNode;
};

/** Prune A's `Section`: a block of the content, its header then its body, 32 points from the next. */
export function Section({ children }: SectionProps): ReactElement {
  return <section className="ui-section">{children}</section>;
}

export type SectionHeaderProps = {
  readonly title: string;
  /** What the section holds, said under the title's weight: "12 recettes". */
  readonly meta?: ReactNode;
  /** The badge of a group: the hue and the icon of a category of recipes. */
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon };
  /** What acts on the section, at its end: a button or two. */
  readonly actions?: ReactNode;
};

/** Prune A's `SectionHeader`: the title of a section, its meta and its actions. */
export function SectionHeader({ title, meta, badge, actions }: SectionHeaderProps): ReactElement {
  return (
    <div className="ui-section-header">
      {badge === undefined ? null : (
        <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Small} />
      )}
      <h2 className="ui-section-title">{title}</h2>
      {meta === undefined ? null : <span className="ui-section-meta">{meta}</span>}
      {actions === undefined ? null : <div className="ui-section-actions">{actions}</div>}
    </div>
  );
}
