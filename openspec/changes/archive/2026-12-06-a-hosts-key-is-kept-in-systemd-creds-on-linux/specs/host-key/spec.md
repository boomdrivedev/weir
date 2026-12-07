## MODIFIED Requirements

### Requirement: A host with no credential store weir can use keeps no key

On an operating system other than macOS and Linux, weir SHALL refuse to keep or read a key, naming the operating system and both stores that weir keeps a key in, and SHALL write no file.

#### Scenario: Another operating system
- **WHEN** weir is asked for the credential store of `freebsd`
- **THEN** it refuses, naming `freebsd`, the macOS keychain and `systemd-creds`, and writes no file

## ADDED Requirements

### Requirement: On Linux the key is a credential that the user's systemd-creds encrypts

On Linux, weir SHALL keep and read the key only by running `systemd-creds` with `--user`, waited on to its end. The credential SHALL be named `weir-attach.` and the account of its `host.toml`'s path, and SHALL lie in the folder `credstore.encrypted` beside that `host.toml`, which weir makes for its user alone. weir SHALL pass the key's 64 hex digits on standard input and read them on standard output. No file in the clear SHALL hold the key.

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
