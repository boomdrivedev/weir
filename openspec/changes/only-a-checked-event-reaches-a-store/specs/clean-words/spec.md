# Spec Delta

## Purpose

The one set of patterns that finds a path of the computer and a secret in words, and the cleaning of words that come from outside by the same set, so that what a tool cleans always passes the check of its events.

## ADDED Requirements

### Requirement: One set of patterns finds a path of the computer

weir SHALL find a path of the computer in words: an absolute path that opens a word, a path from `~/` or from `~` and a user's name, and a `file:` address. It SHALL find none in a web address, in a path relative to a repository, or in words that a `/` joins.

#### Scenario: Words that hold a path
- **WHEN** a test reads a table of words with one case for each form of path
- **THEN** weir finds a path in each

#### Scenario: Words that hold no path
- **WHEN** a test reads `https://example.com/a/b`, `src/lib.rs`, `and/or` and `<home>/notes`
- **THEN** weir finds no path in any of them

### Requirement: One set of patterns finds a secret

weir SHALL find a secret in words: a token after a known issuer's prefix, a private key's block, a JSON web token, a bearer token, and a mixed run: 32 or more letters, digits, `_` and `-` with upper case, lower case and digits. A SHA-256 fingerprint after its label SHALL be none. weir SHALL also say whether words hold a form other than the mixed run.

#### Scenario: Words that hold a secret
- **WHEN** a test reads a table of words with one case for each form of secret
- **THEN** weir finds a secret in each

#### Scenario: Words that hold no secret
- **WHEN** a test reads a revision of 40 hexadecimal digits, a UUID, a fingerprint `SHA256:` with 43 characters of base64, `a bearer of news` and a prefix with no token after it
- **THEN** weir finds no secret in any of them

#### Scenario: A mixed run alone
- **WHEN** a test asks for each form but the mixed run, of words that hold only a mixed run, and of words that hold a token after a prefix
- **THEN** weir finds none in the first and one in the second

### Requirement: Words from outside are cleaned by the same patterns

weir SHALL clean words with the patterns that its check of events uses. It SHALL put `<secret>` for each secret, the stand-in for each known folder, with the rest of the path kept, `<home>` for `~`, and `<path>` for any other path. A caller SHALL be able to name the known folders, each with one of the stand-ins `<home>`, `<place>` and `<repository>`, and secrets of its own.

#### Scenario: Known folders
- **WHEN** a caller names its home folder and a place inside it, and cleans words that hold a file of each
- **THEN** the words hold `<home>/` and `<place>/`, each with the rest of its path

#### Scenario: A path and a secret that nobody named
- **WHEN** a caller names nothing, and cleans words that hold an absolute path and a token
- **THEN** the words hold `<path>` and `<secret>` in their places

#### Scenario: A secret of the caller's own
- **WHEN** a caller names the secret `open sesame`, and cleans words that hold it
- **THEN** the words hold `<secret>` in its place

### Requirement: Cleaned words always pass the check

weir SHALL find no path and no secret in words that it cleaned, nor in any beginning of them, so that a tool can cut them. It SHALL say whether the cleaned words differ from what it was given. Words that hold neither SHALL come back unchanged.

#### Scenario: Any words
- **WHEN** a property test joins any pieces of words, paths, secrets and folders, cleans them and cuts them anywhere
- **THEN** weir finds no path, no secret and none of the caller's secrets in what is left

#### Scenario: Words with nothing to clean
- **WHEN** weir cleans `Milk and bread, see src/lib.rs`
- **THEN** the words come back as they were, and weir says that they do not differ
