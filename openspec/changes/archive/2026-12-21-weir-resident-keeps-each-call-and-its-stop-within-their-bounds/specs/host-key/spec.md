# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
