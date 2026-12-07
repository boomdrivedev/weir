# Proposal

## Why

The cloud's Worker now answers a fourth host call of version 1,
`POST /host/v1/file-uploads`: on a store's sync token, it gives a
presigned upload URL for each file of the store that R2 does not hold
(`files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host@120fff8ac52a`).
The cloud wrote the call's bodies, and the refusal `token` that goes
with it, by hand in `workers/control-plane/src/host-api/v1.ts` of
boomdrivedev/boomdrive-cloud, on its bolt
`bolt/the-cloud-keeps-each-drives-boom-store`, in the form weir's
generator writes. The bodies of a host's calls belong in weir's schema
of calls, which the cloud pins
(`a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins@ba7d2c17c5b7`),
and weir's schema does not hold them yet. No tool can make the call
through `weir-attach`, so a tool whose store's events list files has no
way to put those files where the cloud takes them.

## What Changes

- Version 1 of the schema of calls, `crates/weir-attach/schema/v1/`,
  holds `FileUploadsRequest` and `FileUploadsAnswer` as the cloud wrote
  them, and `shared.schema.json` defines `fingerprint` and `size`.
- `Refusal`'s `refused` takes `token`, the file uploads call's refusal,
  and `removed`, which the cloud's `Refusal` already lists for a removed
  host's token asks.
- The crate's Rust bodies, `src/bodies/v1.rs`, are written again by
  weir's generator from the schema.
- `weir-attach` makes the call: `file_uploads` posts a store's files,
  by fingerprint and size, under `Authorization: Bearer <sync token>`,
  to the `cloud_origin` of the caller's `host.toml`, and gives each file
  held or its upload's URL, headers and end, in the order asked. It
  tries again under the family's one policy, refuses before any call an
  ask of no file or of more than 64, and sends no file's bytes.
- **BREAKING** for a caller that matches `weir_attach::Call` whole:
  `Call` gains `FileUploads`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-calls-schema`: version 1 holds the file uploads call's two
  bodies and the shared definitions `fingerprint` and `size`, with the
  limits the Worker checks, and the refusal takes `token` and `removed`.
- `host-calls`: `weir-attach` makes the file uploads call on a store's
  sync token, reads its answer, tries it again under the family's
  policy, and keeps the token and each URL out of its words; a refusal
  of a removed host is read as a refusal.

## Impact

- `crates/weir-attach/schema/v1/`: two new files, and
  `shared.schema.json` and `Refusal.schema.json` changed.
- `crates/weir-attach/src/bodies/v1.rs`, written by the generator.
- `crates/weir-attach/src/`: `bodies.rs`, `calls.rs`, `error.rs`,
  `lib.rs`, and a new `uploads.rs`, with their unit tests.
- The cloud pins the schema by weir's revision, and its gate then
  compares the TypeScript that weir's generator writes with its
  hand-written `host-api/v1.ts`. That pin is the cloud's change.
- A tool that lists files in its store's events uploads each file by
  the URL weir gives before it pushes the event. That is the tool's
  change.
