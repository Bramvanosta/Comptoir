import { useRef, useState } from "react";
import { useNavigate } from "react-router";
import type { Answer } from "../api/sent.ts";

/** Why a creation was refused: said on a field of its form, or for the whole form. */
export type CreationRefusal<Field extends string> = Partial<Record<Field | "form", string>>;

function wasCreated<Created, Failure>(
  answered: Answer<Created, Failure>,
): answered is { readonly data: Created } {
  return answered.data !== undefined;
}

export type Creation<Body, Created, Failure, Field extends string> = {
  /** Sends the creation to the API or the core. */
  readonly send: (body: Body) => Promise<Answer<Created, Failure>>;
  /** Why the API or the core refused it, on a field or for the form. */
  readonly refusalOf: (failure: Failure) => CreationRefusal<Field>;
  /** The page of what was created, which opens once it is. */
  readonly pathOf: (created: Created) => string;
  /** The refusal of a creation that did not reach the API or the core. */
  readonly unreachable: CreationRefusal<Field>;
};

/**
 * Creates through the API or the core, once whatever the times it is asked while a creation is
 * under way, and opens the page of what was created; otherwise keeps why, which `create` also
 * gives back so that the form brings the focus to the field refused. `send`, `refusalOf`, `pathOf` and `unreachable`
 * are read when a creation is asked.
 */
export function useCreation<Body, Created, Failure, Field extends string>(
  creation: Creation<Body, Created, Failure, Field>,
) {
  const navigate = useNavigate();
  const [refusal, setRefusal] = useState<CreationRefusal<Field>>({});
  const [isCreating, setIsCreating] = useState(false);
  // Read at once by a second call: the state above is only known at the next render.
  const isUnderWay = useRef(false);

  async function create(body: Body): Promise<CreationRefusal<Field>> {
    if (isUnderWay.current) {
      return {};
    }
    isUnderWay.current = true;
    setIsCreating(true);
    let refused: CreationRefusal<Field> = {};
    try {
      const answered = await creation.send(body);
      if (wasCreated(answered)) {
        navigate(creation.pathOf(answered.data));
      } else {
        refused = creation.refusalOf(answered.error);
      }
    } catch {
      refused = creation.unreachable;
    } finally {
      isUnderWay.current = false;
      setIsCreating(false);
    }
    setRefusal(refused);
    return refused;
  }

  return { refusal, setRefusal, isCreating, create };
}
