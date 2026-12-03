import type { ReactElement, ReactNode } from "react";

export type PanelProps = {
  readonly title?: string;
  /** What acts on the whole panel, at the end of its head: a button or two. */
  readonly actions?: ReactNode;
  /** A panel whose content goes to its edges: a table, a list of rows. */
  readonly isFlush?: boolean;
  readonly children: ReactNode;
};

/** The surface a screen groups things on, with a head when it has a title or actions. */
export function Panel({ title, actions, isFlush = false, children }: PanelProps): ReactElement {
  const hasHead = title !== undefined || actions !== undefined;
  return (
    <section className="ui-panel" data-flush={isFlush ? "" : undefined}>
      {hasHead ? (
        <header className="ui-panel-header">
          {title === undefined ? null : <h2 className="ui-label">{title}</h2>}
          {actions}
        </header>
      ) : null}
      <div className="ui-panel-body">{children}</div>
    </section>
  );
}
