import type { ReactElement, ReactNode } from "react";

/** What a tag says by its colour: a plain fact, something missing, something settled. */
export const TagTone = { Quiet: "quiet", Warn: "warn", Good: "good" } as const;
export type TagTone = (typeof TagTone)[keyof typeof TagTone];

export type TagProps = {
  readonly tone?: TagTone;
  readonly children: ReactNode;
};

/** A few words in a pill, beside what they qualify. */
export function Tag({ tone = TagTone.Quiet, children }: TagProps): ReactElement {
  return (
    <span className="ui-tag" data-tone={tone}>
      {children}
    </span>
  );
}
