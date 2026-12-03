import { type Ref, type RefCallback, useCallback } from "react";

/**
 * The ref a component takes for its element, as a callback that an element of any kind accepts:
 * a screen holds a button or an input as an `HTMLElement`, which is all it focuses.
 */
export function useElementRef(ref: Ref<HTMLElement> | undefined): RefCallback<HTMLElement> {
  return useCallback(
    (element: HTMLElement | null) => {
      if (typeof ref === "function") {
        return ref(element);
      }
      if (ref !== null && ref !== undefined) {
        ref.current = element;
      }
      return undefined;
    },
    [ref],
  );
}
