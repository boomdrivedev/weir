# Spec Delta

## MODIFIED Requirements

### Requirement: The read posts the follow's drive, its id and the repository

For the `host.toml` at the path its caller gives, weir SHALL post the body `drive`, `follow` and `repository`, each as its caller gives it, to `/host/v7/follow-releases` at the file's `cloud_origin`. Where no `host.toml` is at the path, weir SHALL refuse, saying that the host is not attached, and SHALL send nothing.

#### Scenario: A follow's read
- **WHEN** a caller reads the releases of `example/app` under the follow `3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e` of the drive `7c9e6679-7425-40de-944b-e07fc1f90ae7`, for a host whose `host.toml` names the Worker's origin
- **THEN** the Worker receives one POST at `/host/v7/follow-releases` with the body `drive` `7c9e6679-7425-40de-944b-e07fc1f90ae7`, `follow` `3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e` and `repository` `example/app`

#### Scenario: A read for a host that is not attached
- **WHEN** a caller reads a follow's releases with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and no connection reaches the Worker

### Requirement: A read not of its version is refused before any call

weir SHALL refuse, before any call, a drive, a follow or a repository that the request's schema of version 7 refuses: a drive not of 1 to 64 letters, digits, `_` or `-`, a follow that is not a version 4 UUID in lowercase, or a repository not of the form `owner/name`. The refusal SHALL name the field, and weir SHALL send nothing.

#### Scenario: A follow in upper case
- **WHEN** a caller reads the releases of `example/app` under the follow `3F2B8C1D-5E6A-4B7C-9D8E-0F1A2B3C4D5E`
- **THEN** weir refuses, naming `follow`, and no connection reaches the Worker

#### Scenario: A drive and a repository of another form
- **WHEN** a caller reads under a drive that holds a space, and a caller reads the repository `app` with no owner
- **THEN** weir refuses the first, naming `drive`, and the second, naming `repository`, and no connection reaches the Worker

### Requirement: An answer that does not answer the read fails it

weir SHALL fail the read, naming the follow releases call, where its 200 answer is not one that the answer's schema of version 7 takes once each property that it lacks is left out, where it names a repository other than the one asked, in any case, or where a version's publish time does not read as RFC 3339. Such a failure SHALL not be tried again.

#### Scenario: Another repository named
- **WHEN** the Worker answers a read of `example/app` with 200 and the repository `example/other`
- **THEN** one request reached the Worker, and the call fails, naming the follow releases call, `example/other` and `example/app`

#### Scenario: The repository in another case
- **WHEN** the Worker answers a read of `example/app` with 200 and the repository `Example/App`
- **THEN** weir gives the answer, with the repository `Example/App`

#### Scenario: An answer of another form
- **WHEN** the Worker answers a read with 200 and a body whose one version lacks `notes`
- **THEN** one request reached the Worker, and the call fails, naming the follow releases call
