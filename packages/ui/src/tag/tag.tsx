import type { ReactElement, ReactNode } from "react";
import type { Icon } from "../icons.tsx";

/**
 * What a tag says by its colour: a plain fact (`Quiet`, Prune A's neutral), something missing, a
 * quieter fact in a ring, something settled.
 */
export const TagTone = { Quiet: "quiet", Warn: "warn", Outline: "outline", Good: "good" } as const;
export type TagTone = (typeof TagTone)[keyof typeof TagTone];

export type TagProps = {
  readonly tone?: TagTone;
  /** An icon before the words, which say what it means. */
  readonly icon?: Icon;
  readonly children: ReactNode;
};

/** A few words in a pill, beside what they qualify. */
export function Tag({ tone = TagTone.Quiet, icon: TagIcon, children }: TagProps): ReactElement {
  return (
    <span className="ui-tag" data-tone={tone}>
      {TagIcon === undefined ? null : <TagIcon />}
      {children}
    </span>
  );
}
