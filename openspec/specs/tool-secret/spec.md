# tool-secret Specification

## Purpose
A tool's named secret: how weir keeps it only in the host's credential store, the macOS keychain or a credential that the user's `systemd-creds` encrypts, under the tool's folder, the tool's name and the secret's name, and gives it back to that tool alone.

## Requirements

### Requirement: A secret is named by its tool's folder, its tool and its name

weir SHALL name each secret by three parts that its caller gives: the absolute path of the tool's folder, the tool's name and the secret's name. The tool's name and the secret's name SHALL each be 1 to 32 characters of lowercase ASCII letters, digits and hyphens, the first a letter. weir SHALL refuse a folder that is not absolute, or another name, naming it, and run nothing.

#### Scenario: The store's names of a secret
- **WHEN** weir names the secret `sign-in` of the tool `example` in the folder `/Users/example/.config/example`
- **THEN** its keychain service and its credential are `weir-attach.example.sign-in`, and its account is `3f3baeae3c018b350d4aa937bcebb5bed2849025a25a01b2ece167fa6ff3a978`

#### Scenario: A relative folder
- **WHEN** weir names a secret in the folder `.config/example`
- **THEN** it refuses, naming `.config/example`

#### Scenario: Names that are refused
- **WHEN** weir names a secret with each of the names `Sign-in`, `sign.in`, `sign in`, `1sign-in`, an empty name and a name of 33 letters, as the tool's name and as the secret's name
- **THEN** it refuses each, naming the name and whether it is the tool's or the secret's

### Requirement: A secret holds 1 to 2048 bytes

weir SHALL take as a secret any bytes, 1 to 2048 of them. weir SHALL refuse an empty secret or a longer one before it runs anything, naming its length and the bound of 2048 bytes.

#### Scenario: The largest secret
- **WHEN** weir keeps a secret of 2048 bytes that holds every byte value, and reads it back
- **THEN** it reads the same 2048 bytes

#### Scenario: An empty or a longer secret
- **WHEN** weir is given a secret of 0 bytes, and one of 2049 bytes
- **THEN** it refuses each, naming its length and 2048, and runs nothing

### Requirement: A secret is given back under its three parts alone

weir SHALL give a secret back only under the folder, the tool and the name it was kept under. A read under another folder, tool or name SHALL give no secret. A read where no secret is kept SHALL answer that none is kept, which is no error. A secret kept under a name that holds one SHALL replace it.

#### Scenario: Another tool, another name and another folder
- **WHEN** weir keeps a secret under the folder `/Users/example/.config/example`, the tool `example` and the name `sign-in`, and reads under the tool `other`, under the name `sign-out`, and under the folder `/Users/example/.config/other`
- **THEN** each read answers that no secret is kept

#### Scenario: A secret and a host's key in one folder
- **WHEN** weir keeps a host's key for the `host.toml` of a folder, and a secret under the same folder
- **THEN** a read of the key gives the key, and a read of the secret gives the secret

### Requirement: A secret is read back before its keep ends

When weir keeps a secret, it SHALL read the secret back from the store, and refuse where the store gives another secret or none, naming the tool, the secret's name and the folder.

#### Scenario: A store that does not give the secret back
- **WHEN** a store keeps a secret without error and then gives another secret, or none, under its name
- **THEN** weir refuses the keep, naming the tool, the secret's name and the folder

### Requirement: On macOS a secret is kept and read through /usr/bin/security alone

On macOS, weir SHALL keep and read a secret only by running `/usr/bin/security` through the child call that its caller gives, as a read of the host's key is run, and SHALL start no process of its own for either. The keychain item SHALL hold the secret in standard base64 with padding. weir SHALL pass the secret to `security` on its standard input, through `security -i`, and never on a command line. No file in the clear SHALL hold the secret.

#### Scenario: A secret kept and read back
- **WHEN** weir keeps a secret in a keychain made for the test, and reads the secret of the same three parts from it
- **THEN** it reads the same secret, and after a second secret is kept under the three parts, it reads the second

#### Scenario: No secret kept under a name
- **WHEN** weir reads a secret of three parts that the keychain holds no item for
- **THEN** it answers that no secret is kept, and that answer is no error

#### Scenario: The secret on no command line
- **WHEN** weir forms the run of `security` that keeps a secret
- **THEN** its command line holds no byte of the secret, as its bytes, in hex or in base64, and its standard input holds the secret in base64

### Requirement: On macOS a keep and a read of a secret end at their limit

On macOS, each run that keeps a secret, reads it back or reads it SHALL end at the limit of a run for a read of the host's key, 10 seconds, its start included, or at its caller's halt. At either the run's whole group SHALL be ended and its process waited for, so that none is left.

#### Scenario: The process of a run past its limit
- **WHEN** a `security` that keeps or reads a secret never ends, and 10 seconds pass
- **THEN** its process is gone

### Requirement: A keychain that does not answer is never read as no secret

On macOS, a run past its limit SHALL fail with an error of its own, which names the run and the limit and says that the keychain did not answer and may be locked. It SHALL never answer that no secret is kept. Where a keep or its read back passed the limit, the error SHALL say that the secret may have been kept or not.

#### Scenario: A read that the keychain does not answer
- **WHEN** a read's `security` never ends, and 10 seconds pass
- **THEN** the read fails, naming `security find-generic-password` and `10s` and saying that the keychain may be locked

#### Scenario: A keep that the keychain does not answer
- **WHEN** a keep's `security` never ends, and 10 seconds pass
- **THEN** the keep fails, saying that the keychain may be locked and that the secret may have been kept or not, and no read back is run

#### Scenario: A read back that the keychain does not answer
- **WHEN** a keep ends well and its read back passes its limit
- **THEN** the keep fails, saying that the secret may have been kept or not

### Requirement: On macOS each line that security reads holds 4096 bytes or fewer

On macOS, each line that weir gives to `security -i` SHALL hold 4096 bytes or fewer, so that `security` reads the line whole as one command. The bounds of a secret's names and of its length SHALL keep each line within 4096 bytes, for a keychain at any path that macOS opens.

#### Scenario: The longest line
- **WHEN** weir forms the run that keeps a secret of 2048 bytes, under a tool's name and a secret's name of 32 characters each, in a keychain whose path is 1000 bytes
- **THEN** its line holds 4096 bytes or fewer, and ends with the keychain's path

### Requirement: On Linux a secret is a credential in its tool's folder

On Linux, weir SHALL keep and read a secret only by running `systemd-creds --user`, of systemd 256 or later as for the host's key, waited on to its end. The credential SHALL be named `weir-attach.<tool>.<name>` and lie in the folder `credstore.encrypted` inside the tool's folder, which weir makes for its user alone. The secret's bytes SHALL go on standard input and come back on standard output.

#### Scenario: A secret kept and read back
- **WHEN** weir keeps a secret through a `systemd-creds` of systemd 256, and two stores, each opened apart, read the secret of the same three parts
- **THEN** both read the same secret, and after a second secret is kept under the three parts, both read the second

#### Scenario: A secret's credential and its place
- **WHEN** weir keeps the secret `sign-in` of the tool `example` in `<folder>`
- **THEN** it runs `systemd-creds encrypt --user --name=weir-attach.example.sign-in - <folder>/credstore.encrypted/weir-attach.example.sign-in`, reads it back with `decrypt --user --name=weir-attach.example.sign-in <file> -`, and the folder `credstore.encrypted` has mode 0700

#### Scenario: The secret on no command line and in no clear file
- **WHEN** weir keeps and reads a secret through `systemd-creds`
- **THEN** no argument of any run holds a byte of the secret in any encoding, `encrypt` reads the secret's bytes on standard input, and no file under the tool's folder holds the secret in any encoding

#### Scenario: No secret kept under a name
- **WHEN** weir reads a secret whose credential the tool's folder does not hold
- **THEN** it answers that no secret is kept, that answer is no error, and `systemd-creds` runs nothing but its `--version`

#### Scenario: An old systemd keeps no secret
- **WHEN** weir opens the store of secrets with a `systemd-creds` that says it is systemd 255
- **THEN** it refuses, naming systemd 255, systemd 256 and a tool's secret, and no program runs but `--version`

### Requirement: No word of weir's holds a secret

weir SHALL write no byte of a secret into an error, a debug form or any text that it gives. A store that gives back a credential or an item that is no secret SHALL be refused, naming the run, with none of what it gave.

#### Scenario: A secret's debug form
- **WHEN** weir writes the debug form of a secret
- **THEN** it holds no byte of the secret, as its bytes, in hex or in base64

#### Scenario: A credential that is no secret
- **WHEN** `systemd-creds` decrypts a secret's credential to 2049 bytes
- **THEN** weir refuses, naming the run, and its words hold none of the bytes

### Requirement: A host with no credential store weir can use keeps no secret

On an operating system other than macOS and Linux, weir SHALL refuse to keep or read a secret, naming the operating system and both stores that weir keeps a secret in, and SHALL write no file.

#### Scenario: Another operating system keeps no secret
- **WHEN** weir is asked for the store of secrets of `freebsd`
- **THEN** it refuses, naming `freebsd`, the macOS keychain and `systemd-creds`, and writes no file
