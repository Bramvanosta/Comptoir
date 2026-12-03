// The types the type tests of the bindings (`api/*.test-d.ts`) share, read by the type check of
// `pnpm check` alone.

/** One object of the members of an intersection, which an equality of types compares. */
export type Flat<Members> = { [Key in keyof Members]: Members[Key] };

/** A refusal of a route as the typed error carries it, with what the core writes of it beside. */
export type RefusalWrittenOf<Schema extends { code: string; message: string }, Written> = {
  kind: Schema["code"];
  message: string;
  data: Flat<Omit<Schema, "code" | "message"> & Written>;
};
