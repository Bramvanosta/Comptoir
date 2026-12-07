import {
  CostStack,
  Figure,
  FigureSize,
  Kbd,
  MarginBar,
  MarginBarTone,
  Rate,
  RateTone,
  Swatch,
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
    // The parts of the full cost of the fictional tart, where the core draws them.
    ...MARK,
    component: "cost-stack",
    state: "parts",
    render: () => (
      <div className="bars">
        <CostStack
          label="Matière 21 %, Main d'oeuvre 53 %, Énergie 1 %, Part de l'atelier 24 %"
          parts={[
            { drawnStart: "0", drawnWidth: "21.36", swatch: Swatch.Material },
            { drawnStart: "21.36", drawnWidth: "53.42", swatch: Swatch.Labour },
            { drawnStart: "74.78", drawnWidth: "1.18", swatch: Swatch.Energy },
            { drawnStart: "75.96", drawnWidth: "24.04", swatch: Swatch.Workshop },
          ]}
        />
        <CostStack
          label="Matière 46 %, Énergie 2 %, Part de l'atelier 52 %"
          parts={[
            { drawnStart: "0", drawnWidth: "45.87", swatch: Swatch.Material },
            { drawnStart: "45.87", drawnWidth: "2.39", swatch: Swatch.Energy },
            { drawnStart: "48.26", drawnWidth: "51.74", swatch: Swatch.Workshop },
          ]}
        />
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
