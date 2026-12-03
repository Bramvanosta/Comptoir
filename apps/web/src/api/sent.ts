/** What became of a change sent to the API or the core: what it answered, why it refused, or no answer. */
export type Sent<Data, Failure> =
  | { readonly data: Data }
  | { readonly failure: Failure }
  | { readonly isUnreachable: true };

/**
 * An answer of the typed client, or of a command of the core read through `answerOrError`: what
 * was asked, or why not. The one shape `sent` and `useCreation` take.
 */
export type Answer<Data, Failure> =
  | { readonly data: Data; readonly error?: never }
  | { readonly data?: never; readonly error: Failure };

/** Whether the API did what was asked: an answer without an error, also one without a body (204). */
function isDone<Data, Failure>(
  answer: Answer<Data, Failure>,
): answer is { readonly data: Data; readonly error?: never } {
  return answer.error === undefined;
}

/** Sends a change through the client or a command and says what became of it, a call not answered included. */
export async function sent<Data, Failure>(
  send: () => Promise<Answer<Data, Failure>>,
): Promise<Sent<Data, Failure>> {
  try {
    const answered = await send();
    return isDone(answered) ? { data: answered.data } : { failure: answered.error };
  } catch {
    return { isUnreachable: true };
  }
}
