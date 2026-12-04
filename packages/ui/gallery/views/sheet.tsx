import { type ReactElement, useState } from "react";
import {
  BadgeColour,
  Button,
  ButtonVariant,
  Field,
  FieldGrid,
  FieldGridColumns,
  PlusIcon,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  TriangleAlertIcon,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const SHEET = { component: "sheet", isFixture: false, interaction: Interaction.Unfold } as const;

/** The creation of a supplier in a sheet, which says what it last created: an example. */
export function NewSupplier({
  onCreate = () => {},
}: {
  readonly onCreate?: (name: string) => void;
}): ReactElement {
  const [isOpen, setIsOpen] = useState(false);
  const [name, setName] = useState("");
  return (
    <Sheet
      trigger={{ label: "Nouveau fournisseur", icon: PlusIcon }}
      title="Nouveau fournisseur"
      text="Son nom, et ce qu'il faut savoir pour commander."
      width={SheetWidth.Confirmation}
      open={isOpen}
      onOpenChange={setIsOpen}
    >
      <SheetPart>
        <FieldGrid>
          <Field label="Nom" value={name} onValueChange={setName} />
          <Field label="Note" hint="Facultative" />
        </FieldGrid>
      </SheetPart>
      <SheetActions>
        <Button onClick={() => setIsOpen(false)}>Annuler</Button>
        <Button
          variant={ButtonVariant.Primary}
          onClick={() => {
            setIsOpen(false);
            onCreate(name);
          }}
        >
          Créer le fournisseur
        </Button>
      </SheetActions>
    </Sheet>
  );
}

/** The creation of an article and its first offer, a sheet of two parts: an example. */
function NewArticle(): ReactElement {
  return (
    <Sheet
      trigger={{ label: "Nouvel article", icon: PlusIcon }}
      title="Nouvel article"
      text="Ce que vous achetez, et une première offre si vous l'avez sous la main."
      width={SheetWidth.Form}
    >
      <SheetPart>
        <FieldGrid>
          <Field label="Nom" defaultValue="Beurre doux" />
        </FieldGrid>
      </SheetPart>
      <SheetPart label="Première offre, facultative" isDivided>
        <FieldGrid columns={FieldGridColumns.Three}>
          <Field label="Fournisseur" defaultValue="Laiterie exemple" />
          <Field label="Conditionnement" defaultValue="Plaque de 1 kg" />
          <Field label="Prix HT" defaultValue="8,90 €" />
        </FieldGrid>
      </SheetPart>
      <SheetActions>
        <Button>Annuler</Button>
        <Button variant={ButtonVariant.Primary}>Créer l'article</Button>
      </SheetActions>
    </Sheet>
  );
}

/** A deletion the core refused, said in a sheet with a signal badge: an example. */
function RefusedDeletion(): ReactElement {
  return (
    <Sheet
      trigger={{ label: "Supprimer l'article" }}
      title="Beurre doux ne peut pas être supprimé"
      text="Ces 2 recettes l'utilisent : Tarte exemple, Flan exemple."
      badge={{ colour: BadgeColour.Signal, icon: TriangleAlertIcon }}
      width={SheetWidth.Confirmation}
    >
      <SheetActions>
        <Button variant={ButtonVariant.Primary}>OK</Button>
      </SheetActions>
    </Sheet>
  );
}

const overTheWindow = (sheet: ReactElement) => () => (
  <div className="room-for-a-dialog">{sheet}</div>
);

export const SHEET_VIEWS: readonly View[] = [
  { ...SHEET, state: "form", render: overTheWindow(<NewSupplier />) },
  { ...SHEET, state: "parts", render: overTheWindow(<NewArticle />) },
  { ...SHEET, state: "signal", render: overTheWindow(<RefusedDeletion />) },
];
