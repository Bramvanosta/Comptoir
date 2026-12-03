import { type ReactElement, type ReactNode, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Button, Field, InlineField, OverlayLayer } from "../../src/index.ts";
import { Align, Side, useLayer } from "../../src/layer/layer.ts";
import { useOverlayContainer } from "../../src/overlay-layer/overlay-layer.tsx";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

// The popups of the layer, which its tests open: fixtures, without a screenshot. Every text is an
// example, on a fictional case.
const LAYER = { isFixture: true, interaction: Interaction.None, component: "layer" } as const;

const UNDER_AT_THE_END = { side: Side.Bottom, align: Align.End, gap: 6 } as const;
const UNDER_AT_THE_START = { side: Side.Bottom, align: Align.Start, gap: 6 } as const;

type PopupProps = {
  readonly name: string;
  readonly isModal: boolean;
  readonly popup: (element: HTMLElement | null) => void;
  readonly children: ReactNode;
};

/** A popup of the layer, rendered in the element of the nearest overlay layer, as every popup is. */
function Popup({ name, isModal, popup, children }: PopupProps): ReactElement {
  const container = useOverlayContainer() ?? document.body;
  return createPortal(
    <div
      ref={popup}
      role="dialog"
      aria-modal={isModal ? "true" : undefined}
      aria-label={name}
      tabIndex={-1}
      className="ui-popup"
    >
      {children}
    </div>,
    container,
  );
}

/** What the layer told an owner, in order, and the function that keeps one more. */
function useTold(): [readonly string[], (said: string) => void] {
  const [told, setTold] = useState<readonly string[]>([]);
  return [told, (said) => setTold((before) => [...before, said])];
}

/**
 * A modal popup opened from a trigger in the bottom right corner of the window, where it has no
 * room under it. Around the trigger, in the screen's own overlay layer, so that each is a sibling
 * of the popup: a field at the top of the window, a note already hidden from assistive
 * technology, a button, and what the layer told the owner.
 */
function ModalPopupNearTheEdge(): ReactElement {
  const [isOpen, setIsOpen] = useState(false);
  const [told, tell] = useTold();
  const close = (why: string): void => {
    tell(why);
    setIsOpen(false);
  };
  const layer = useLayer({
    isOpen,
    placement: UNDER_AT_THE_END,
    isModal: true,
    onEscape: () => close("escape"),
    onPressOutside: () => close("outside"),
  });
  return (
    <div className="room-for-a-dialog at-the-bottom-end">
      <OverlayLayer>
        <Field label="Note" />
        <p aria-hidden="true">Note déjà cachée</p>
        <Button>Avant</Button>
        <output>{told.join(" ")}</output>
        <Button ref={layer.trigger} onClick={() => setIsOpen(!isOpen)}>
          Ouvrir
        </Button>
        {isOpen ? (
          <Popup name="Exemple" isModal popup={layer.popup}>
            <Button>Premier</Button>
            <Button onClick={() => close("closed")}>Fermer</Button>
          </Popup>
        ) : null}
      </OverlayLayer>
    </div>
  );
}

/**
 * A popup that is not modal, as a popover: a field beside it, and what the layer told the owner.
 * Its trigger opens and closes it; the focus goes in with Tab.
 */
function PopupNotModal(): ReactElement {
  const [isOpen, setIsOpen] = useState(false);
  const [told, tell] = useTold();
  const close = (why: string): void => {
    tell(why);
    setIsOpen(false);
  };
  const layer = useLayer({
    isOpen,
    placement: UNDER_AT_THE_START,
    onEscape: () => close("escape"),
    onPressOutside: () => close("outside"),
  });
  return (
    <div className="room-for-a-popup">
      <Button ref={layer.trigger} onClick={() => setIsOpen(!isOpen)}>
        Catégorie
      </Button>
      {isOpen ? (
        <Popup name="Catégorie de la recette" isModal={false} popup={layer.popup}>
          <Button>Tartes</Button>
        </Popup>
      ) : null}
      <Field label="Note" />
      <output>{told.join(" ")}</output>
    </div>
  );
}

/**
 * A popover holding an inline field with its own Escape and a button that opens a modal dialog
 * from inside it, the dialog rendered beside the popover: what each layer told the owner.
 */
function NestedLayers(): ReactElement {
  const [isPopoverOpen, setIsPopoverOpen] = useState(false);
  const [isDialogOpen, setIsDialogOpen] = useState(false);
  const [name, setName] = useState("Tartes");
  const [told, tell] = useTold();
  const popover = useLayer({
    isOpen: isPopoverOpen,
    placement: UNDER_AT_THE_START,
    onEscape: () => {
      tell("popover:escape");
      setIsPopoverOpen(false);
    },
    onPressOutside: () => {
      tell("popover:outside");
      setIsPopoverOpen(false);
    },
  });
  const closeDialog = (why: string): void => {
    tell(`dialog:${why}`);
    setIsDialogOpen(false);
  };
  const dialog = useLayer({
    isOpen: isDialogOpen,
    isModal: true,
    onEscape: () => closeDialog("escape"),
  });
  return (
    <div className="room-for-a-popup">
      <Button ref={popover.trigger} onClick={() => setIsPopoverOpen(!isPopoverOpen)}>
        Catégorie
      </Button>
      {isPopoverOpen ? (
        <Popup name="Catégorie de la recette" isModal={false} popup={popover.popup}>
          <InlineField
            label="Nom de la catégorie"
            value={name}
            onCommit={(typed) => {
              setName(typed);
              return Promise.resolve(true);
            }}
          />
          <Button ref={dialog.trigger} onClick={() => setIsDialogOpen(true)}>
            Supprimer la catégorie
          </Button>
        </Popup>
      ) : null}
      {isDialogOpen ? (
        <Popup name="Supprimer la catégorie" isModal popup={dialog.popup}>
          <Button onClick={() => closeDialog("cancel")}>Annuler</Button>
          <Button onClick={() => closeDialog("confirm")}>Supprimer</Button>
        </Popup>
      ) : null}
      <output>{told.join(" ")}</output>
    </div>
  );
}

/**
 * A modal popup opened from the line of a list, which a button inside it removes, trigger and
 * all: the popup is told its trigger is gone, and the focus goes to the button the owner names.
 */
function PopupWhoseTriggerGoes(): ReactElement {
  const [isOpen, setIsOpen] = useState(false);
  const [isLineThere, setIsLineThere] = useState(true);
  const [told, tell] = useTold();
  const adding = useRef<HTMLElement>(null);
  const layer = useLayer({
    isOpen,
    placement: UNDER_AT_THE_START,
    isModal: true,
    focusFallback: adding,
    onTriggerGone: () => {
      tell("trigger-gone");
      setIsOpen(false);
    },
  });
  return (
    <div className="room-for-a-popup">
      <Button ref={adding}>Ajouter une ligne</Button>
      {isLineThere ? (
        <Button ref={layer.trigger} onClick={() => setIsOpen(true)}>
          Farine de blé
        </Button>
      ) : null}
      {isOpen ? (
        <Popup name="Ligne" isModal popup={layer.popup}>
          <Button onClick={() => setIsLineThere(false)}>Retirer la ligne</Button>
        </Popup>
      ) : null}
      <output>{told.join(" ")}</output>
    </div>
  );
}

export const LAYER_VIEWS: readonly View[] = [
  { ...LAYER, state: "modal", render: () => <ModalPopupNearTheEdge /> },
  { ...LAYER, state: "not-modal", render: () => <PopupNotModal /> },
  { ...LAYER, state: "nested", render: () => <NestedLayers /> },
  { ...LAYER, state: "trigger-gone", render: () => <PopupWhoseTriggerGoes /> },
];
