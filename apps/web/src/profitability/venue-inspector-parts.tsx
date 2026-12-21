import { Badge, BadgeColour, BadgeSize, HouseIcon } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useId } from "react";

/**
 * Prune A's `InspectorHeader` of a fixed charge: the badge every charge carries, a charge having
 * no icon of its own, its name and what is said under it.
 */
export function ChargeHeader({
  title,
  subtitle,
}: {
  readonly title: string;
  readonly subtitle?: string;
}): ReactElement {
  return (
    <header className="venue-inspector-head">
      <Badge colour={BadgeColour.Slate} icon={HouseIcon} size={BadgeSize.Large} />
      <div className="venue-inspector-names">
        <h2 className="venue-inspector-title">{title}</h2>
        {subtitle === undefined ? null : <p className="venue-inspector-subtitle">{subtitle}</p>}
      </div>
    </header>
  );
}

/** Prune A's `InspectorSection`: its title and its meta, then what it holds. */
export function InspectorSection({
  title,
  meta,
  children,
}: {
  readonly title: string;
  readonly meta?: string;
  readonly children: ReactNode;
}): ReactElement {
  const headingId = useId();
  return (
    <section className="venue-inspector-section" aria-labelledby={headingId}>
      <h3 id={headingId} className="venue-inspector-heading">
        {title}
        {meta === undefined ? null : <small>{meta}</small>}
      </h3>
      {children}
    </section>
  );
}
