import { Button, ButtonSize, ButtonVariant, IconButton, iconOf } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const EllipsisIcon = iconOf("ellipsis");
const PlusIcon = iconOf("plus");
const Trash2Icon = iconOf("trash-2");

const BUTTON = { component: "button", isFixture: false, interaction: Interaction.None } as const;

const secondary = () => <Button>Imprimer</Button>;
const primary = () => <Button variant={ButtonVariant.Primary}>Enregistrer</Button>;
const danger = () => <Button variant={ButtonVariant.Danger}>Retirer</Button>;

// A disabled button of each variant alone, for the pointer to hover and to press: it must look
// as it does at rest.
const DISABLED_UNDER_THE_POINTER: readonly View[] = [
  ...new Set(Object.values(ButtonVariant)),
].flatMap((variant) => {
  const render = () => (
    <Button disabled variant={variant}>
      Enregistrer
    </Button>
  );
  return [
    { ...BUTTON, state: `${variant}-disabled-hover`, interaction: Interaction.Hover, render },
    { ...BUTTON, state: `${variant}-disabled-pressed`, interaction: Interaction.Press, render },
  ];
});

const PrinterIcon = iconOf("printer");

export const BUTTON_VIEWS: readonly View[] = [
  {
    // A button that holds a state on, as "Fiche technique" in the toolbar of a recipe.
    ...BUTTON,
    state: "pressed",
    render: () => (
      <Button aria-pressed>
        <PrinterIcon />
        Fiche technique
      </Button>
    ),
  },
  {
    // An icon alone, plain and framed, at both sizes: its label is its name.
    ...BUTTON,
    state: "icon-button",
    render: () => (
      <div className="row">
        <IconButton icon={Trash2Icon} label="Retirer Beurre doux de la recette" />
        <IconButton icon={EllipsisIcon} label="Autres actions" variant={ButtonVariant.Secondary} />
        <IconButton icon={EllipsisIcon} label="Autres actions" size={ButtonSize.Small} />
      </div>
    ),
  },
  { ...BUTTON, state: "secondary", render: secondary },
  { ...BUTTON, state: "primary", render: primary },
  { ...BUTTON, state: "danger", render: danger },
  {
    ...BUTTON,
    state: "small",
    render: () => (
      <div className="row">
        <Button size={ButtonSize.Small}>Nouveau fournisseur</Button>
        <Button size={ButtonSize.Small} variant={ButtonVariant.Primary}>
          Ajouter
        </Button>
        <Button size={ButtonSize.Small} variant={ButtonVariant.Danger}>
          Retirer
        </Button>
      </div>
    ),
  },
  {
    ...BUTTON,
    state: "icon",
    render: () => (
      <Button variant={ButtonVariant.Primary}>
        <PlusIcon />
        Nouvel article
      </Button>
    ),
  },
  {
    ...BUTTON,
    state: "square",
    render: () => (
      <Button size={ButtonSize.Small} isSquare aria-label="Autres actions">
        <EllipsisIcon />
      </Button>
    ),
  },
  {
    // The bin of a line, which stands back.
    ...BUTTON,
    state: "quiet",
    render: () => (
      <Button variant={ButtonVariant.Quiet} isSquare aria-label="Retirer Beurre doux de la recette">
        <Trash2Icon />
      </Button>
    ),
  },
  {
    // The buttons of a form on a phone, each as wide as the form: their content in the middle.
    ...BUTTON,
    state: "wide",
    render: () => (
      <div className="as-wide-as-a-form">
        <Button variant={ButtonVariant.Primary}>Enregistrer</Button>
        <Button>
          <PlusIcon />
          Nouvel article
        </Button>
      </div>
    ),
  },
  {
    // A button whose action is under way: a spinner in its middle, at the width of its text.
    ...BUTTON,
    state: "busy",
    render: () => (
      <div className="row">
        <Button busy="Impression en cours…">Imprimer</Button>
        <Button variant={ButtonVariant.Primary} busy="Enregistrement en cours…">
          Enregistrer
        </Button>
        <Button variant={ButtonVariant.Danger} busy="Retrait en cours…">
          Retirer
        </Button>
      </div>
    ),
  },
  {
    ...BUTTON,
    state: "busy-wide",
    render: () => (
      <div className="as-wide-as-a-form">
        <Button variant={ButtonVariant.Primary} busy="Connexion en cours…">
          Se connecter
        </Button>
      </div>
    ),
  },
  { ...BUTTON, state: "secondary-hover", interaction: Interaction.Hover, render: secondary },
  { ...BUTTON, state: "primary-hover", interaction: Interaction.Hover, render: primary },
  { ...BUTTON, state: "danger-hover", interaction: Interaction.Hover, render: danger },
  { ...BUTTON, state: "secondary-pressed", interaction: Interaction.Press, render: secondary },
  { ...BUTTON, state: "primary-pressed", interaction: Interaction.Press, render: primary },
  { ...BUTTON, state: "danger-pressed", interaction: Interaction.Press, render: danger },
  { ...BUTTON, state: "focus", interaction: Interaction.Focus, render: secondary },
  {
    ...BUTTON,
    state: "disabled",
    render: () => (
      <div className="row">
        <Button disabled>Imprimer</Button>
        <Button disabled variant={ButtonVariant.Primary}>
          Enregistrer
        </Button>
        <Button disabled variant={ButtonVariant.Danger}>
          Retirer
        </Button>
      </div>
    ),
  },
  ...DISABLED_UNDER_THE_POINTER,
];
