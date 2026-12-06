import type { ReactElement } from "react";
import { GlobeIcon, Panel, Select, type SelectProps } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const SELECT = { component: "select", isFixture: false, interaction: Interaction.None } as const;

const ALL_KINDS = "tous";

const KINDS_OF_ARTICLE = [
  { value: ALL_KINDS, label: "Tous les types" },
  { value: "ingredients", label: "Ingrédients" },
  { value: "emballages", label: "Emballages" },
  { value: "revendus", label: "Revendus tels quels" },
] as const;

/** A select of the kind of an article. */
export function KindOfArticle(select: Partial<SelectProps>): ReactElement {
  return (
    <div className="column">
      <Select
        label="Type d'article"
        options={KINDS_OF_ARTICLE}
        defaultValue={ALL_KINDS}
        {...select}
      />
    </div>
  );
}

const kindOfArticle = (select: Partial<SelectProps>) => () => <KindOfArticle {...select} />;

const TIME_ZONES = [
  { value: "Europe/Lisbon", label: "Europe/Lisbon, heure de Lisbon" },
  { value: "Europe/Paris", label: "Europe/Paris, heure de Paris" },
] as const;

// The open list is drawn under the select, outside its box: the view keeps room for it, so that
// its screenshot holds the list.
const overRoomForItsList = () => (
  <div className="room-below">
    <KindOfArticle />
  </div>
);

export const SELECT_VIEWS: readonly View[] = [
  { ...SELECT, state: "rest", render: kindOfArticle({}) },
  { ...SELECT, state: "focus", interaction: Interaction.Focus, render: kindOfArticle({}) },
  { ...SELECT, state: "open", interaction: Interaction.Open, render: overRoomForItsList },
  {
    ...SELECT,
    state: "highlighted",
    interaction: Interaction.Highlight,
    render: overRoomForItsList,
  },
  {
    // The list of a select at the foot of a panel, which the panel must not cut.
    ...SELECT,
    state: "open-in-panel",
    interaction: Interaction.Open,
    render: () => (
      <div className="room-below">
        <div className="column">
          <Panel title="Filtrer les articles">
            <Select label="Type d'article" options={KINDS_OF_ARTICLE} defaultValue={ALL_KINDS} />
          </Panel>
        </div>
      </div>
    ),
  },
  {
    // The list of a select inside an area that scrolls and is not positioned: it drops over the
    // edge of the area, which does not cut it. The area holds more than its height, so it does
    // scroll; its surface and its edge are drawn by a frame that does not (see gallery.css).
    ...SELECT,
    state: "open-in-scrolling-area",
    interaction: Interaction.Open,
    render: () => (
      <div className="room-below">
        <div className="column">
          <div className="scrolling-area-frame">
            <div className="scrolling-area">
              <Select label="Type d'article" options={KINDS_OF_ARTICLE} defaultValue={ALL_KINDS} />
              <p>Les articles du type choisi sont listés ici.</p>
              <p>Grossiste exemple, Laiterie exemple, Minoterie exemple.</p>
            </div>
          </div>
        </div>
      </div>
    ),
  },
  { ...SELECT, state: "chosen", interaction: Interaction.Choose, render: kindOfArticle({}) },
  { ...SELECT, state: "disabled", render: kindOfArticle({ disabled: true }) },
  {
    ...SELECT,
    state: "invalid",
    render: kindOfArticle({ error: "Choisis le type de cet article." }),
  },
  {
    // A select that may stay as it is: the exception, said after its label.
    ...SELECT,
    state: "optional",
    render: () => (
      <div className="column">
        <Select
          label="Type d'article"
          options={KINDS_OF_ARTICLE}
          placeholder="Choisis un type"
          optional="facultatif"
        />
      </div>
    ),
  },
  { ...SELECT, state: "label-hidden", render: kindOfArticle({ isLabelHidden: true }) },
  {
    // A select alone under its label, as wide as the option it shows, its icon before it: the time
    // zone of a venue, with its hint.
    ...SELECT,
    state: "fitted",
    render: () => (
      <div className="column">
        <Select
          label="Fuseau horaire"
          options={TIME_ZONES}
          defaultValue="Europe/Paris"
          icon={GlobeIcon}
          isFitted
          hint="Il dit quel jour on est."
        />
      </div>
    ),
  },
  {
    ...SELECT,
    state: "placeholder",
    render: () => (
      <div className="column">
        <Select label="Type d'article" options={KINDS_OF_ARTICLE} placeholder="Choisis un type" />
      </div>
    ),
  },
  {
    // A list with no option: the select is disabled, since it has nothing to open.
    ...SELECT,
    state: "no-option",
    render: () => (
      <div className="column">
        <Select label="Fournisseur" options={[]} placeholder="Aucun fournisseur" />
      </div>
    ),
  },
];
