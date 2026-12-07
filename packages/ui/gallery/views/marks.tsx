import {
  Figure,
  FigureSize,
  Kbd,
  MarginBar,
  MarginBarTone,
  Rate,
  RateTone,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const MARK = { isFixture: false, interaction: Interaction.None, holdsNoControl: true } as const;

// Examples, on a fictional case.
export const MARK_VIEWS: readonly View[] = [
  {
    ...MARK,
    component: "rate",
    state: "tones",
    render: () => (
      <div className="row">
        <Rate>68 %</Rate>
        <Rate tone={RateTone.Good}>72 %</Rate>
        <Rate tone={RateTone.Warn}>61 %</Rate>
        <Rate tone={RateTone.Bad}>48 %</Rate>
      </div>
    ),
  },
  {
    ...MARK,
    component: "margin-bar",
    state: "tones",
    render: () => (
      <div className="bars">
        <MarginBar drawn="62.5" label="Utilisation 62,5 %" />
        <MarginBar drawn="72" tone={MarginBarTone.Good} label="Taux de marque 72 %" />
        <MarginBar drawn="61" tone={MarginBarTone.Warn} label="Taux de marque 61 %" />
        <MarginBar drawn="48" tone={MarginBarTone.Bad} label="Taux de marque 48 %" />
        <MarginBar drawn="60" tone={MarginBarTone.Signal} label="Utilisation 60 %" />
        <MarginBar drawn="100" tone={MarginBarTone.Signal} label="Utilisation 100 %" />
      </div>
    ),
  },
  {
    ...MARK,
    component: "figure",
    state: "large",
    render: () => <Figure value="0,77 €" unit="par pièce" />,
  },
  {
    ...MARK,
    component: "figure",
    state: "medium",
    render: () => <Figure value="9,20 €" unit="la fournée" size={FigureSize.Medium} />,
  },
  {
    ...MARK,
    component: "kbd",
    state: "keys",
    render: () => (
      <div className="row">
        <Kbd>⌘K</Kbd>
        <Kbd>⇧⌘A</Kbd>
        <Kbd>↵</Kbd>
      </div>
    ),
  },
];
