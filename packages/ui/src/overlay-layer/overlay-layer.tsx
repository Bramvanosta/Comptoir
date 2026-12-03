import { createContext, type ReactElement, type ReactNode, useContext, useState } from "react";

const OverlayContainer = createContext<HTMLElement | null>(null);

export type OverlayLayerProps = {
  /** What the menus, the popovers and the dialogs inside may open over. */
  readonly children: ReactNode;
};

/**
 * Where the menus, the popovers and the dialogs it holds are rendered when they open: an element
 * after its children, in the same landmark. The library renders an open overlay in a portal, by
 * default at the end of the body, outside any landmark, which the accessibility check refuses; a
 * screen puts this layer inside its `main`, around what it shows. What opens in it is drawn at the
 * z-index of the token `--layer-overlay`, above anything the screen stacks with one of its own.
 */
export function OverlayLayer({ children }: OverlayLayerProps): ReactElement {
  const [container, setContainer] = useState<HTMLElement | null>(null);
  return (
    <OverlayContainer.Provider value={container}>
      {children}
      <div className="ui-overlay-layer" ref={setContainer} />
    </OverlayContainer.Provider>
  );
}

/** The element an overlay opens in: the one of the nearest `OverlayLayer`, or the body without one. */
export function useOverlayContainer(): HTMLElement | undefined {
  return useContext(OverlayContainer) ?? undefined;
}
