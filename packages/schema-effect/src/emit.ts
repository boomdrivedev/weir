// The TypeScript half of `weir schema gen`: each version's file, from the
// version's document, by Effect's own import of JSON Schema and its own
// printing of Schema source, in LiveStore's events (design 7).

/** A JSON Schema, as a version's document holds it. */
export type JsonSchema = { readonly [keyword: string]: unknown };

/** One version's document, as weir-schema writes it. */
export interface VersionDocument {
  /** The version's number. */
  readonly version: number;
  /** Each event's JSON Schema, by its name in the version. */
  readonly events: { readonly [name: string]: JsonSchema };
  /** The definitions the version's events share, by name. */
  readonly $defs: { readonly [name: string]: JsonSchema };
  /** Each event's permission, by the event's name, `v<N>.<Name>`. */
  readonly permissions: { readonly [event: string]: string };
}

/** The files the emitter writes, each by its name, `v<N>.ts`. */
export type Files = { readonly [file: string]: string };

/** Writes each version's file from the versions' documents. */
export function emit(documents: ReadonlyArray<VersionDocument>): Files {
  throw new Error(`emit is not written yet: ${documents.length} documents`);
}
