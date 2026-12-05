import { iconOf, Tag, TagTone } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const WarnIcon = iconOf("triangle-alert");

const TAG = {
  component: "tag",
  isFixture: false,
  interaction: Interaction.None,
  holdsNoControl: true,
} as const;

export const TAG_VIEWS: readonly View[] = [
  { ...TAG, state: "quiet", render: () => <Tag>4 offres</Tag> },
  { ...TAG, state: "warn", render: () => <Tag tone={TagTone.Warn}>Sans prix</Tag> },
  {
    ...TAG,
    state: "warn-icon",
    render: () => (
      <Tag tone={TagTone.Warn} icon={WarnIcon}>
        À compléter
      </Tag>
    ),
  },
  { ...TAG, state: "outline", render: () => <Tag tone={TagTone.Outline}>Archivée</Tag> },
  { ...TAG, state: "good", render: () => <Tag tone={TagTone.Good}>Retenue</Tag> },
];
