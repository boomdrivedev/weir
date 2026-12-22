# host-key Specification

## Purpose
The host's key: the Ed25519 key pair that weir makes on the host for an attachment, the host's id that its public half gives, and how weir keeps its private half only in the host's credential store and reads it back.

## Requirements

### Requirement: A host's key is an Ed25519 key pair made on the host

weir SHALL make a host's key as an Ed25519 key pair from 32 bytes of the operating system's random source. The host's id SHALL be `hst-` and the first 32 lowercase hex digits of the SHA-256 digest of the public key's 32 bytes, so weir knows the id before it attaches.

#### Scenario: The id of a known key
- **WHEN** weir reads the id of the key whose private half is RFC 8032's first test key, `9d61b19d…7f60`
- **THEN** the id is `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: Two keys made
- **WHEN** weir makes two keys
- **THEN** their public halves differ

### Requirement: The key is named in the store by its host.toml's path

weir SHALL keep one key for each `host.toml`, under the service `weir-attach` and the account that is the lowercase hex SHA-256 digest of the bytes of the absolute path of that `host.toml`. weir SHALL refuse a path that is not absolute, naming it.

#### Scenario: The account of a path
- **WHEN** weir names the key of `/Users/example/.config/attach/host.toml`
- **THEN** the account is `453ff9fd258fac04eb4e39410d954cb68ffc7ad7b168eb9f941e2a32aacdb405` and the service `weir-attach`

#### Scenario: A relative path
- **WHEN** weir names the key of `host.toml`
- **THEN** it refuses, naming `host.toml`

### Requirement: On macOS the key is kept and read through /usr/bin/security alone

On macOS, weir SHALL keep and read the key only by running `/usr/bin/security`: a keep waited on to its end, and a read to its end, its limit or its caller's halt. The item SHALL hold the private key's 32 bytes as 64 lowercase hex digits. weir SHALL pass the key to `security` on its standard input, through `security -i`, and never on a command line. No file in the clear SHALL hold the key.

#### Scenario: A key kept and read back
- **WHEN** weir keeps a key in a keychain made for the test, and reads the key of the same name from it
- **THEN** it reads the same key

#### Scenario: No key kept under a name
- **WHEN** weir reads the key of a name that the keychain holds no item for
- **THEN** it answers that no key is kept, and that answer is no error

#### Scenario: The key on no command line
- **WHEN** weir forms the run of `security` that keeps a key
- **THEN** its command line holds no byte of the key in any encoding, and its standard input holds the key's 64 hex digits

### Requirement: A host with no credential store weir can use keeps no key

On an operating system other than macOS and Linux, weir SHALL refuse to keep or read a key, naming the operating system and both stores that weir keeps a key in, and SHALL write no file.

#### Scenario: Another operating system
- **WHEN** weir is asked for the credential store of `freebsd`
- **THEN** it refuses, naming `freebsd`, the macOS keychain and `systemd-creds`, and writes no file

### Requirement: An attach takes the kept key, or a new one only on the caller's ask

For an attach, weir SHALL take the key kept for the `host.toml`'s path where one is, and make and keep a new key where none is. It SHALL make a new key in place of a kept one only where its caller asks. Before the attach sends its code, weir SHALL read the key back from the store, and refuse where the store does not give the same key.

#### Scenario: A host whose host.toml was lost
- **WHEN** weir takes the key for an attach at a path whose key the store keeps and where no `host.toml` is
- **THEN** it takes the kept key, and the host's id is the one it had

#### Scenario: A new key asked for
- **WHEN** the caller asks for a new key for an attach at a path whose key the store keeps
- **THEN** the store keeps the new key under the path's name, and its id differs from the old one's

#### Scenario: A store that does not give the key back
- **WHEN** a store keeps a key without error and then gives another key, or none, under its name
- **THEN** weir refuses the attach before any call, naming the store

### Requirement: A call takes the key of its host.toml's host

For a call, weir SHALL read the key kept for the `host.toml`'s path, and refuse where none is kept or where the key's id is not the `host_id` of that `host.toml`, naming the path and the id it found.

#### Scenario: A key of another host
- **WHEN** a call reads, for a `host.toml` whose `host_id` is `hst-21fe31dfa154a261626bf854046fd227`, a kept key of another id
- **THEN** weir refuses the call before it sends anything, naming the path and the other id

### Requirement: No word of weir's holds the key

weir SHALL write no byte of a private key into an error, a debug form or any text that it gives. A key's debug form SHALL show its host's id alone.

#### Scenario: A key's debug form
- **WHEN** weir writes the debug form of a key
- **THEN** it holds the key's host id and no byte of its private half in any encoding

### Requirement: On Linux the key is a credential that the user's systemd-creds encrypts

On Linux, weir SHALL keep and read the key only by running `systemd-creds --user`: a keep waited on to its end, and a read to its end, its limit or its caller's halt. The credential SHALL be named `weir-attach.` and the account of its `host.toml`'s path, in the folder `credstore.encrypted` beside that `host.toml`, made for its user alone. The key's 64 hex digits SHALL go on standard input and come back on standard output. No file in the clear SHALL hold the key.

#### Scenario: A key kept and read back
- **WHEN** weir keeps a key through a `systemd-creds` of systemd 256, and two stores, each opened apart, read the key of the same `host.toml`
- **THEN** both read the same key, and after a second key is kept under the name, both read the second

#### Scenario: The credential's name and place
- **WHEN** weir keeps the key of `<folder>/host.toml`
- **THEN** it runs `systemd-creds encrypt --user --name=weir-attach.<account> - <folder>/credstore.encrypted/weir-attach.<account>`, reads it back with `decrypt --user --name=weir-attach.<account> <file> -`, and the folder `credstore.encrypted` has mode 0700

#### Scenario: The key on no command line and in no clear file
- **WHEN** weir keeps and reads a key through `systemd-creds`
- **THEN** no argument of any run holds a byte of the key in any encoding, `encrypt` reads the key's 64 hex digits on standard input, and no file under the `host.toml`'s folder holds the key in any encoding

#### Scenario: No key kept under a name
- **WHEN** weir reads the key of a `host.toml` whose folder holds no credential of its name
- **THEN** it answers that no key is kept, that answer is no error, and `systemd-creds` runs nothing but its `--version`

#### Scenario: A credential that is no key
- **WHEN** `systemd-creds` decrypts the credential of a `host.toml` to text that is not 64 hex digits
- **THEN** weir refuses, naming the run, and its words hold none of the text

### Requirement: On Linux a systemd older than 256 keeps no key

On Linux, before it keeps or reads a key, weir SHALL run `systemd-creds --version`, and SHALL refuse where the program cannot be run, where it names no systemd version, or where it names a systemd older than 256. Each refusal SHALL name the version it found, or that it found none, and systemd 256. weir SHALL then run nothing more and write no file.

#### Scenario: An old or missing systemd
- **WHEN** weir opens the store with a `systemd-creds` that says it is systemd 255, with one that names no version, and with a path where no program is
- **THEN** each is refused with its own words, naming systemd 255, no version, or a program that could not be run, and each naming systemd 256, and no program runs but `--version`

### Requirement: The key is read through the caller's child call

weir SHALL read a host's key, and ask `systemd-creds` its version for that store, only through the child call that its caller gives, and SHALL start no process of its own for either. The read SHALL be awaited, so that it blocks no thread of its caller's runtime. weir-resident's children SHALL be such a child call: each run is a child of the resident, with its group, its record and its end at the stop.

#### Scenario: A client answered while the key's read hangs
- **WHEN** a resident on a runtime of one thread reads its key through a `systemd-creds` whose `decrypt` never ends, and another task of that runtime is asked for an answer
- **THEN** the other task answers while the read still waits, and the resident's `children/` holds the run's record

#### Scenario: A key read through a resident's children
- **WHEN** weir reads, through a resident's children, a key that a `systemd-creds` of systemd 256 keeps
- **THEN** it reads the same key

### Requirement: A read of the key ends at its limit or its caller's halt

Each run for a read of the key SHALL run at most 10 seconds, its start included, and SHALL end at its caller's halt, its whole group ended. A read past its limit SHALL fail, naming the run and the limit, as a failure that passes. A halted read SHALL fail as a halted call does, and a call whose key's read is halted SHALL send nothing. No error SHALL hold any of the run's output.

#### Scenario: A read that never ends
- **WHEN** a read's `decrypt` never ends, and 10 seconds pass
- **THEN** the read fails, naming `systemd-creds decrypt` and `10s`, the run's group is gone, and a caller is told that the failure passes

#### Scenario: A halt during a read
- **WHEN** a sync token is asked for, the key's `decrypt` never ends, and the caller sets its halt once the run has begun
- **THEN** the ask fails with `weir-bounded`'s words for a halted call, the run's group is gone, and no connection reaches the server

#### Scenario: A read begun with its halt set
- **WHEN** a key is read with its caller's halt already set
- **THEN** the read fails as halted, and no process runs

### Requirement: The key that a read gives lies in no file

A child call that reads a key SHALL give the run's output to weir through a pipe, into memory that is wiped, and SHALL write none of it to a file, a record or a log, an unnamed temporary file among them.

#### Scenario: A key's output through a resident's children
- **WHEN** a run through a resident's children for a key's read looks at what its own standard output is
- **THEN** it is a pipe and no file

#### Scenario: A run that prints more than a key
- **WHEN** a run for a key's read prints more bytes than the most that the read keeps
- **THEN** the read is refused, naming the run, and its words hold none of the bytes
