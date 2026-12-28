# clean-words Specification

## Purpose
The one set of patterns that finds a path of the computer and a secret in words, and the cleaning of words that come from outside by the same set, so that what a tool cleans always passes the check of its events.

## Requirements

### Requirement: One set of patterns finds a path of the computer

weir SHALL find a path of the computer in words: an absolute path that opens a word, a path from `~/` or from `~` and a user's name, and a `file:` address. A line's end that is written as an escape and a terminal's code SHALL end a word. It SHALL find none in a web address, in a path relative to a repository, or in words that a `/` joins.

#### Scenario: Words that hold a path
- **WHEN** a test reads a table of words with one case for each form of path
- **THEN** weir finds a path in each

#### Scenario: Words that hold no path
- **WHEN** a test reads `https://example.com/a/b`, `src/lib.rs`, `and/or` and `<home>/notes`
- **THEN** weir finds no path in any of them

### Requirement: A path is found behind a mark

After a mark that ordinary words put before a slash, weir SHALL find an absolute path that opens with a folder of a computer's root, and so after a `//` with no colon before it. After one of the marks `*`, `@`, `_`, `-` and `%` it SHALL find a path from `~/` or from `~` and a user's name. It SHALL find none in a closing tag.

#### Scenario: A path behind a mark
- **WHEN** a test reads `**/Users/ada/x**`, `@/Users/ada/n.md`, `unix:///Users/ada/s.sock`, `@~/Code/x`, `**~bo/x`, `//Users/bo/x`, and `/srv/x` right after a colour's code and after a written `\n`
- **THEN** weir finds a path in each

#### Scenario: A slash behind a mark
- **WHEN** a test reads `</summary>`, `${HOME}/notes`, `(a+b)/2` and `@/homework/notes`
- **THEN** weir finds no path in any of them

### Requirement: A name out of a repository has a narrower form of path

In a name out of a repository, such as a check, a test, a branch or a file, weir SHALL find a path only where it opens a word and begins with `/Users/`, `/home/`, `/var/home/`, `/root/`, `/private/`, `/var/folders/`, `/tmp/`, `/Volumes/`, `~/`, `~` and a user's name, or `file:/`.

#### Scenario: Names with a slash
- **WHEN** a test reads the names `//home/web:test`, `//opt/tools:test`, `rootfs/{base}/etc/passwd`, `fixtures/@/etc/hosts` and `GET /api/users returns 200`
- **THEN** weir finds no path in any of them

#### Scenario: Names that hold a path
- **WHEN** a test reads the names `reads[/Users/ann/x.csv]`, `see /home/ann/x`, `~ann/x` and `file:///Users/ann/x`
- **THEN** weir finds a path in each

### Requirement: A word of a name opens behind a mark

In a name out of a repository a word SHALL open at the start, and after white space, a control character, a quote, an opening bracket, `=`, `:`, `,`, `;`, `|`, `&`, `>`, `-`, `_`, a line's end or a tab as an escape writes it, or a terminal's code. None SHALL open right after a stand-in.

#### Scenario: A path behind a mark in a name
- **WHEN** a test reads the names `test_read[True-/Users/bo/x.csv]` and `TestRead/open_/tmp/x`
- **THEN** weir finds a path in each

### Requirement: Two slashes in a name are the root of a label

In a name out of a repository `//` SHALL open no path at the start, after white space, a quote, an opening bracket, `=`, `,`, a written line's end or tab, or a terminal's code, nor behind a repository's name that stands there and begins with `@`. Behind any other word, and in `:///`, a path SHALL open at the last slash. In `://` none SHALL.

#### Scenario: Labels
- **WHEN** a test reads the names `//home/web:test`, `@repo//home/web:test`, `@my-repo//home/web:test` and `bazel test //tmp/x:y`
- **THEN** weir finds no path in any of them

#### Scenario: Two slashes that are no label's
- **WHEN** a test reads the names `TestRead//Users/bo/x` and `sqlite:///Users/bo/x.db`
- **THEN** weir finds a path in each

### Requirement: One set of patterns finds a secret

weir SHALL find a secret in words: a token after a known issuer's prefix, a private key's block, OpenPGP's among them, a JSON web token, a bearer token, and a mixed run: 32 or more letters, digits, `_` and `-` with upper case, lower case and digits. It SHALL find a token right behind a backslash, whatever its first letter.

#### Scenario: Words that hold a secret
- **WHEN** a test reads a table of words with one case for each form of secret
- **THEN** weir finds a secret in each

### Requirement: A token inside a run is a secret

In names and in words alike, weir SHALL find an issuer's token at the start of a run of letters, digits, `-` and `_`, and behind a `-` or a `_` in it, where 16 or more characters of the run follow the prefix. It SHALL find a JSON web token in the same two places.

#### Scenario: A token at the end of a name
- **WHEN** a test reads `test_login[ann-` and `one-`, each with `ghp_` and 36 letters and digits right behind it
- **THEN** weir finds a secret in each, and cleans each to `<secret>` behind the `-`

#### Scenario: A token that holds a mark
- **WHEN** a test reads `glpat-` with 20 characters behind it, one of them a `-`, alone and behind `x-`
- **THEN** weir finds a secret in each

### Requirement: A prefix that opens ordinary words asks for more behind it

The prefixes `npm_`, `hf_`, `sk-` and `pypi-` open ordinary words too. weir SHALL find a token behind one of them only where the rest of the run holds a UUID, or a piece with no `-` or `_`: 16 or more letters and digits with a digit among them, or 30 or more letters with no digit. Behind `sk-`, a rest of 16 or more characters with upper case, lower case and a digit SHALL count too.

#### Scenario: A prefix among ordinary words
- **WHEN** a test reads `npm_install_dependencies`, `sk-learn-upgrade-the-parser`, `pypi-publish-the-package`, `hf_download_the_model_files`, `hf_internationalization` and `fix--PROJ-1234-sk-learn-upgrade-the-parser`
- **THEN** weir finds no secret in any of them

#### Scenario: A token behind such a prefix
- **WHEN** a test reads `npm_` with 36 letters and digits, alone and behind `one-`, and `sk-ant-api03-` with 93 characters
- **AND** it reads `hf_` with 34 letters and no digit, alone and behind `one-`, and `npm_` with 36 letters and no digit
- **THEN** weir finds a secret in each

#### Scenario: A key that marks part
- **WHEN** a test reads each of the four prefixes with a UUID behind it, and with `lf-` and a UUID, and `sk-` with 22 characters of URL-safe base64, one of them a `-` or a `_`
- **THEN** weir finds a secret in each

### Requirement: A time inside a name is no secret

In names and in words alike, a time's capitals SHALL NOT make a run mixed, neither its characters nor the mark that joins it SHALL count toward the 16 behind an issuer's prefix, and it SHALL be no piece of a token. What stands beside a time SHALL count as it does without it, and a time SHALL count for the length of a mixed run.

#### Scenario: A name that ends in a time
- **WHEN** a test reads `acme-patches`, `the-patches-of-every-service-that-acme-runs`, `sk-learn-upgrades`, `pypi-releases` and `glpat-rotation`, each with `-20261119T101000Z` behind it, whole and cut anywhere
- **THEN** weir finds no secret in any of them

#### Scenario: A secret that holds a time
- **WHEN** a test reads each issuer's token, and a mixed run, with a time before it and with one behind it, and `aB3xK9qZLm2NpR7t-20261119T101000Z`
- **THEN** weir finds a secret in each

### Requirement: The form of a time inside a name

A time SHALL be a whole part of a run between `-` and `_`, written in UTC as `YYYYMMDDTHHMMSSZ` with each number in its range, or the beginning of one, as a cut leaves it.

#### Scenario: A part that is no time
- **WHEN** a test reads `the-patches-of-acme-20261119T251000Z`, and the same name with a time that has a letter or a digit right beside it
- **THEN** weir finds a mixed run in each

### Requirement: A labelled hash and a public key's name are no secret

weir SHALL find no secret in a hash in base64 after its label, as OpenSSH, Nix and npm write one, nor in the name of a security key's public key, whole or cut.

#### Scenario: Words that hold no secret
- **WHEN** a test reads a revision of 40 hexadecimal digits, a UUID, a fingerprint `SHA256:` with 43 characters of base64, `sk-ecdsa-sha2-nistp256@openssh.com`, `a bearer of news` and a prefix with no token after it
- **THEN** weir finds no secret in any of them

### Requirement: A mixed run is told from the other forms of a secret

weir SHALL say whether words hold a form of secret other than the mixed run, since an identifier can look like a mixed run.

#### Scenario: A mixed run alone
- **WHEN** a test asks for each form but the mixed run, of words that hold only a mixed run, and of words that hold a token after a prefix
- **THEN** weir finds none in the first and one in the second

### Requirement: Words from outside are cleaned by the same patterns

weir SHALL clean words with the patterns that its check of events uses. It SHALL put `<secret>` for each secret, the stand-in for each known folder, wherever it stands in the words, with the rest of the path kept, `<home>` for `~`, and `<path>` for any other path.

#### Scenario: A path and a secret that nobody named
- **WHEN** a caller names nothing, and cleans words that hold an absolute path and a token
- **THEN** the words hold `<path>` and `<secret>` in their places

#### Scenario: Many paths in one text
- **WHEN** a test cleans a text with 2 paths and one with 200
- **THEN** weir searches each for fingerprints as often

### Requirement: A name out of a repository is cleaned by its own form

weir SHALL clean a name out of a repository of the paths that the narrower form finds, of each form of secret but the mixed run, and of what the caller names, wherever that stands. But a known folder of a single name SHALL count only where the narrower form lets a path open. A name that holds none of these, as one that weir cleaned, SHALL come back unchanged.

#### Scenario: A name that holds a path
- **WHEN** a caller cleans the names `reads[/Users/ann/x.csv]` and `//home/web:test`
- **THEN** the first comes back as `reads[<path>]`, and the second as it was

#### Scenario: A known home in a name
- **WHEN** a caller cleans the name `-I/Users/ann/include`, once naming its home folder `/Users/ann` and once naming nothing
- **THEN** the first comes back as `-I<home>/include`, and the second as it was

#### Scenario: A known home of one name in a label
- **WHEN** a caller names its home folder `/root`, and cleans the name `//root/x:test`
- **THEN** it comes back as it was

### Requirement: A caller names its folders and its secrets for the cleaning

A caller SHALL be able to name the known folders, each with one of the stand-ins `<home>`, `<place>` and `<repository>`, and secrets of its own. A known folder of a single name, such as `/root`, SHALL count only where a word can begin before it, so that it is no part of a branch's name or of a web address.

#### Scenario: Known folders
- **WHEN** a caller names its home folder and a place inside it, and cleans words that hold a file of each
- **THEN** the words hold `<home>/` and `<place>/`, each with the rest of its path

#### Scenario: A known folder behind a mark
- **WHEN** a caller names its home folder, and cleans words that hold a file of it right after `-I`, after a letter or after `**`
- **THEN** the words hold `<home>/` and the rest of the path in its place

#### Scenario: A known folder of one name
- **WHEN** a caller names its home folder `/root`, and cleans `fix/root-cause`, `chroot/rootfs`, `https://host/root/repo` and `**/root/x`
- **THEN** the first three come back as they were, and the last holds `<home>/x`

#### Scenario: A secret of the caller's own
- **WHEN** a caller names the secret `open sesame`, and cleans words that hold it
- **THEN** the words hold `<secret>` in its place

### Requirement: Cleaned words always pass the check

weir SHALL find no path and no secret in words that it cleaned, nor in any beginning of them, so that a tool can cut them. It SHALL say whether the cleaned words differ from what it was given. Words that hold neither SHALL come back unchanged.

#### Scenario: Any words
- **WHEN** a property test joins any pieces of words, paths, secrets and folders, cleans them and cuts them anywhere
- **THEN** weir finds no path, no secret, none of the caller's secrets and none of its folders in what is left

#### Scenario: Words with nothing to clean
- **WHEN** weir cleans `Milk and bread, see src/lib.rs`
- **THEN** the words come back as they were, and weir says that they do not differ

### Requirement: weir says on which line a secret opens

weir SHALL give the line of words on which the first of one form of what it finds opens, counted from 1, or say that the words hold none. A line SHALL end at a line feed. The answer SHALL hold no part of the words.

#### Scenario: A secret on a line
- **WHEN** a test asks for the line of a token that stands in the first line, in the third line, in the third line of words whose lines end in a carriage return and a line feed, and in both the second and the fourth line
- **THEN** weir gives 1, 3, 3 and 2

#### Scenario: A private key's block
- **WHEN** a test asks for the line of a secret in words whose second line begins a private key's block
- **THEN** weir gives 2

#### Scenario: No secret
- **WHEN** a test asks for the line of a secret in words that hold a path alone
- **THEN** weir says that they hold none

### Requirement: weir says which form of secret it found

weir SHALL give, of the forms of secret that a caller asks for, the first line on which one opens and which form it is, or say that the words hold none. The forms SHALL be a private key, a token with a known opening, which is an issuer's prefix, that of a JSON web token or `bearer`, and a long run of mixed characters. Where more than one opens on that line, weir SHALL give the first of them in this order. The answer SHALL hold no part of the words.

#### Scenario: Each form
- **WHEN** a test asks for every form in words that hold a token, a private key's block, and a mixed run
- **THEN** weir gives the line and the form of each

#### Scenario: A token inside a mixed run
- **WHEN** a test asks for every form in a mixed run that ends in `-` and a token after an issuer's prefix
- **THEN** weir gives the token

#### Scenario: A form that was not asked for
- **WHEN** a test asks for a private key and a token in words with a mixed run on the first line and a token on the second
- **THEN** weir gives the line 2 and the token

### Requirement: A search takes a time that grows with the length of the words alone

weir's searches for a secret and for a path of the computer, and the cleaning of words of what they find, SHALL take a number of steps that grows with the length of the words, whatever the words hold. A search SHALL NOT read the rest of the words again for each thing that it finds or that could begin one.

#### Scenario: One piece many times over
- **WHEN** a test counts the steps of each search over 1000 and over 2000 copies of a piece, such as the dashes that begin a private key's block, those that end one, a fingerprint or a home's `~/`
- **THEN** twice the words take about twice the steps

### Requirement: A plain name is no secret in words that somebody wrote for others

In words that somebody wrote for others alone, weir SHALL find no secret in a mixed run where each part between `-` and `_` is empty or is one of these: letters in the shape of words, digits alone, fewer than 16, digits with letters of one case, fewer than 16 in all, or a time such as `20261119T101000Z`. weir SHALL look for every other form of secret first, whatever the parts are. Everywhere else such a run SHALL stay a mixed run.

#### Scenario: Parts that pass
- **WHEN** a test asks for a secret in written words with a mixed run whose last part is `README`, `v2`, `27T10`, `00Z`, `20261119T101000Z`, a commit's first 7 digits, or 15 digits
- **THEN** weir finds none

#### Scenario: Parts that do not pass
- **WHEN** a test asks the same of a run whose last part is `Web2`, 16 digits, or 16 hexadecimal digits
- **THEN** weir finds a mixed run in each

#### Scenario: A token of plain parts
- **WHEN** a test asks the same of a run that ends in an issuer's prefix and 20 small letters
- **THEN** weir finds the token

### Requirement: The shape of words

In a part of a plain name, letters SHALL have the shape of words where they are all small, all capitals, or at most three words, each a capital with one or more small letters behind it, of which the first can be small whole.

#### Scenario: Words that stand together
- **WHEN** a test asks for a secret in written words with a mixed run whose last part is `OpenSpec`, `myOpenSpec` or `OneTwoThree`
- **THEN** weir finds none

#### Scenario: Letters of another shape
- **WHEN** a test asks the same of a run whose last part is `OneTwoThreeFour`, `aBC` or `NotesA`
- **THEN** weir finds a mixed run in each
