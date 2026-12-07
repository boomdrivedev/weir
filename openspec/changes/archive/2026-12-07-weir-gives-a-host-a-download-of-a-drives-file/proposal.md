# Proposal

## Why

The cloud's Worker now answers a fifth host call of version 1,
`POST /host/v1/file-downloads`: on a store's sync token, it gives a
presigned download URL for each file of the store's drive that R2 holds
(`files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host@120fff8ac52a`).
A host keeps only the files that it made, so a host that syncs another
host's entries holds their events and none of their files, and today it
can put a file in R2 on its sync token but cannot take one out. The
cloud wrote the call's bodies by hand in
`workers/control-plane/src/host-api/v1.ts` of
boomdrivedev/boomdrive-cloud, landed on its main at `53924671`, in the
form weir's generator writes. The bodies of a host's calls belong in
weir's schema of calls, which the cloud pins
(`a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins@ba7d2c17c5b7`),
and weir's schema does not hold them yet. No tool can make the call
through `weir-attach`, so no tool can fetch a file of its store that its
host lacks.

## What Changes

- Version 1 of the schema of calls, `crates/weir-attach/schema/v1/`,
  holds `FileDownloadsRequest` and `FileDownloadsAnswer` as the cloud
  wrote them. They name a file by the shared `fingerprint` and `size`,
  and need no new refusal.
- The crate's Rust bodies, `src/bodies/v1.rs`, are written again by
  weir's generator from the schema.
- `weir-attach` makes the call: `file_downloads` posts a store's files,
  by fingerprint and size, under `Authorization: Bearer <sync token>`,
  to the `cloud_origin` of the caller's `host.toml`, and gives each file
  not held or its download's URL and end, in the order asked. It tries
  again under the family's one policy, refuses before any call an ask of
  no file, of more than 64 or of a file not of its form, and fetches no
  file's bytes.
- What the two file calls share, a store's file, the bound of 64 files
  an ask, the files of a request and the check that an answer answers
  the files asked, moves to one module that both calls read.
- **BREAKING** for a caller that matches `weir_attach::Call` whole:
  `Call` gains `FileDownloads`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-calls-schema`: version 1 holds the file downloads call's two
  bodies, with the limits the Worker checks, and each body that weir
  sends and reads for it passes its schema.
- `host-calls`: `weir-attach` makes the file downloads call on a store's
  sync token, reads its answer, tries it again under the family's
  policy, fetches no file's bytes, and keeps the token and each URL out
  of its words.

## Impact

- `crates/weir-attach/schema/v1/`: two new files.
- `crates/weir-attach/src/bodies/`, written by the generator.
- `crates/weir-attach/src/`: `bodies.rs`, `calls.rs`, `error.rs`,
  `lib.rs` and `uploads.rs`, a new `files.rs` and a new `downloads.rs`,
  with their unit tests, and the crate's `Cargo.toml` description.
- The cloud's pin of weir's schema, and its gate's comparison of the
  TypeScript that weir's generator writes with its hand-written
  `host-api/v1.ts`, are the cloud's change.
- A tool whose store's events list files fetches each file that its host
  lacks by the URL weir gives. That is the tool's change.
