# drive-id-key Specification

## Purpose
How weir keeps each drive's id key in the host's credential store, makes a host's drive with its key and its entry in the host's own `host.toml`, signs each drive's join when the host attaches to an Account, and deletes the key once an account's `host.toml` lists the drive.

## Requirements

### Requirement: An id key is named by the host's own host.toml and its drive

weir SHALL keep each drive's id key under the service `weir-drive-key.<drive id>` and the account that is the lowercase hex SHA-256 digest of the bytes of the absolute path of the host's own `host.toml`. weir SHALL refuse a path that is not absolute, and a drive's id that is not a host's drive's id, naming each.

#### Scenario: The names of an id key
- **WHEN** weir names the id key of the drive `18bff7b3-2316-55de-aade-38259fb31fd0` for `/Users/example/.config/attach/host.toml`
- **THEN** the service is `weir-drive-key.18bff7b3-2316-55de-aade-38259fb31fd0` and the account is `453ff9fd258fac04eb4e39410d954cb68ffc7ad7b168eb9f941e2a32aacdb405`

#### Scenario: Names that are refused
- **WHEN** weir names the id key of the drive `18bff7b3-2316-55de-aade-38259fb31fd0` for `host.toml`, and of the drive `0193-c2` for `/Users/example/.config/attach/host.toml`
- **THEN** it refuses each, naming `host.toml` and `0193-c2`

### Requirement: On macOS an id key is kept, read and deleted through /usr/bin/security alone

On macOS, weir SHALL keep, read and delete an id key only by running `/usr/bin/security`, waited on to its end. The item SHALL hold the key's 32 private bytes as 64 lowercase hex digits, which weir SHALL pass on the standard input of `security -i` and never on a command line. A read or a delete of a name that holds no item SHALL be no error.

#### Scenario: An id key kept, read back and deleted
- **WHEN** weir keeps an id key in a keychain made for the test, reads the key of its name, deletes it and reads it again
- **THEN** the first read gives the same key, the delete answers that it deleted a key, and the second read answers that no key is kept

#### Scenario: A delete of no key
- **WHEN** weir deletes the id key of a name that the keychain holds no item for
- **THEN** it answers that no key was kept, and that answer is no error

#### Scenario: The id key on no command line
- **WHEN** weir forms the run of `security` that keeps an id key
- **THEN** its command line holds no byte of the key in any encoding, and its standard input holds the key's 64 hex digits

### Requirement: On Linux an id key is a credential beside the host's own host.toml

On Linux, weir SHALL keep and read an id key as a credential that `systemd-creds --user` of systemd 256 or later encrypts, named `weir-drive-key.<drive id>`, in the folder `credstore.encrypted` beside the host's own `host.toml`, made for its user alone. weir SHALL delete the key by removing that credential's file. No file in the clear SHALL hold the key.

#### Scenario: An id key kept, read back and deleted
- **WHEN** weir keeps an id key through a `systemd-creds` of systemd 256, reads the key of its name, deletes it and reads it again
- **THEN** the first read gives the same key, the delete removes `credstore.encrypted/weir-drive-key.<drive id>` and answers that it deleted a key, and the second read answers that no key is kept

#### Scenario: The id key on no command line and in no clear file
- **WHEN** weir keeps and reads an id key through `systemd-creds`
- **THEN** no argument of any run holds a byte of the key in any encoding, `encrypt` reads the key's 64 hex digits on standard input, and no file under the `host.toml`'s folder holds the key in any encoding

#### Scenario: A delete of no key
- **WHEN** weir deletes the id key of a name whose credential is not there
- **THEN** it answers that no key was kept, that answer is no error, and `systemd-creds` runs nothing but its `--version`

### Requirement: A host with no credential store weir can use keeps no id key

On an operating system other than macOS and Linux, weir SHALL refuse to keep, read or delete an id key, naming the operating system and both stores that weir keeps a key in, and SHALL write no file.

#### Scenario: Another operating system
- **WHEN** weir is asked for the store of id keys of `freebsd`
- **THEN** it refuses, naming `freebsd`, the macOS keychain and `systemd-creds`, and writes no file

### Requirement: weir makes a host's drive with its id key and its entry

To make a drive, weir SHALL make an id key from 32 bytes of the operating system's random source, derive the drive's id, keep the key under its name and read it back, then add the drive's `[[drives]]` table, with its id and the name and repositories that its caller gives, after the text of the host's own `host.toml`, making the file with its format where none is, and SHALL answer the drive.

#### Scenario: A drive made in an empty folder
- **WHEN** weir makes the drive named `work` with the repository `example/notes` in an empty folder
- **THEN** the folder's `host.toml` holds `format = "weir-host-drives/1"` and the drive, whose id is the one its kept id key gives, named `work` with `example/notes`, and weir answers that drive

#### Scenario: A drive made beside the file's own text
- **WHEN** weir makes a drive where the host's own `host.toml` holds a comment, `default_drive`, a drive and a tool's own table
- **THEN** the file begins with its text as it was, byte for byte, followed by the new drive's table, and weir reads from it both drives, the default and the tool's table

#### Scenario: Makes at once
- **WHEN** weir makes eight drives at once in one folder
- **THEN** the host's own `host.toml` lists the eight, and the store keeps each one's key under its name

### Requirement: A make that cannot finish leaves no drive and no key

weir SHALL refuse a make, leave the host's own `host.toml` as it was and keep no key where the file does not read, the name is empty or is a listed drive's, or a repository is not `<owner>/<name>`, each before it makes a key; where the store does not give the key back; and where the file cannot be written. Each refusal after the key was kept SHALL delete the key before it answers.

#### Scenario: A file that does not read
- **WHEN** weir makes a drive where the host's own `host.toml` names the format `weir-host-drives/2`
- **THEN** it refuses, naming `format`, the file is as it was, and the store was asked to keep no key

#### Scenario: A name that a listed drive has
- **WHEN** weir makes a drive named `work` where `accounts/acct-1/host.toml` names a drive `work`
- **THEN** it refuses, naming `work`, and the store was asked to keep no key

#### Scenario: A store that does not give the key back
- **WHEN** weir makes a drive with a store that keeps a key without error and then gives another key under its name
- **THEN** it refuses, naming the store, no `host.toml` is written, and the store keeps no key under the drive's name

#### Scenario: A file that cannot be written
- **WHEN** weir makes a drive in a folder that it can read and cannot write
- **THEN** it refuses, naming the file, the folder holds what it held, and the store keeps no key under the drive's name

### Requirement: weir signs each drive's join when the host attaches

Given the folder of the host's `host.toml` files and an Account's id that forms an act, weir SHALL give, for each listed drive that no account holds, in the list's order, its id, its name and either the key's line and the proof of its join to that Account, signed with the id key kept under its name, or why it cannot join: its id is no host's drive's id, no key is kept for it, or the kept key gives another id.

#### Scenario: Two drives of the host
- **WHEN** weir has made two drives in a folder, and signs their joins to `acct-1`
- **THEN** it gives each drive in the file's order with its name, its key's line and a proof that weir's check holds as the drive's join to `acct-1`

#### Scenario: Drives that cannot join
- **WHEN** the host's own `host.toml` lists a drive that weir made, the drive `0193-c2`, and the drive `85cbd269-53b8-5d8a-a396-f3bf006cc1db` whose key the store does not keep, and weir signs their joins to `acct-1`
- **THEN** it gives the made drive with its proof, `0193-c2` as one whose id is no host's drive's id, and `85cbd269-53b8-5d8a-a396-f3bf006cc1db` as one whose key is not kept

#### Scenario: A drive that an account holds
- **WHEN** weir has made a drive, `accounts/acct-1/host.toml` names it, and weir signs the joins to `acct-1`
- **THEN** it gives no entry for that drive and reads no key for it

#### Scenario: Asks that are refused
- **WHEN** weir signs the joins to an Account whose id is empty, and to `acct-1` where the host's own `host.toml` names the format `weir-host-drives/2`
- **THEN** it refuses the first naming the Account's id and the second naming the file and `format`, and reads no key for either

### Requirement: weir deletes the id key of each drive that an account's host.toml lists

Given the folder of the host's `host.toml` files, weir SHALL delete the id key kept for each drive that an account's `host.toml` lists and whose id is a host's drive's id, and SHALL answer the drives whose key it deleted. It SHALL ask the store nothing for any other drive.

#### Scenario: A joined drive
- **WHEN** weir has made the drives `d1` and `d2` in a folder, `accounts/acct-1/host.toml` names `d1`, and weir deletes the keys of joined drives
- **THEN** the store keeps no key under `d1`'s name and keeps `d2`'s, and weir answers `d1`

#### Scenario: A drive that the cloud made
- **WHEN** `accounts/acct-1/host.toml` names a drive whose id is a lower-case UUID of version 8, and weir deletes the keys of joined drives
- **THEN** it answers no drive and asks the store nothing

#### Scenario: A second delete
- **WHEN** weir deletes the keys of joined drives twice over the same folder
- **THEN** the second answers no drive
