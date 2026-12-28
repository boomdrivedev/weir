# git-tree Specification

## Purpose
How a build of any tool is named by its files: the tree id of a checkout and of a flake's source, what a build script gives its program from it, and when the script runs again.

## Requirements

### Requirement: The tree id is git's id of the tracked files as they are on disk

The tree id of a checkout SHALL be the id that git's `write-tree` gives the checkout's tracked files as they are on disk, those that are changed and not committed among them. A file that is new and not added SHALL NOT count. A tracked file SHALL count also where `.gitignore` names it. A tracked file that is gone from the disk SHALL NOT count.

#### Scenario: A clean checkout
- **WHEN** a checkout has no change
- **THEN** its tree id is the one that `git rev-parse HEAD^{tree}` prints

#### Scenario: Two commits of the same files
- **WHEN** a second commit holds the files of the first
- **THEN** the checkout's tree id is the same at both

#### Scenario: A changed file
- **WHEN** a tracked file is changed, to other bytes of the same length and in the same second as the last write of git's index too
- **THEN** the tree id is the one that a commit of the changed file would have

#### Scenario: A deleted file
- **WHEN** a tracked file is deleted from the disk and not from git's index
- **THEN** the tree id is the one that a commit of the deletion would have

#### Scenario: A folder below the root
- **WHEN** the id is asked for in a crate's folder below the checkout's root
- **THEN** it is the id of the whole checkout

### Requirement: Asking for the tree id writes nothing in the checkout

Asking for a checkout's tree id SHALL leave each file of the checkout and of its git folder as it was, the index and the objects among them. It SHALL read the checkout that holds the folder it is asked for, whatever checkout or index the environment names.

#### Scenario: A checkout with a change
- **WHEN** the tree id of a checkout with a changed file is asked for
- **THEN** the paths and bytes of the checkout's files and of its git folder are as before

#### Scenario: An environment of another checkout
- **WHEN** `GIT_DIR` and `GIT_INDEX_FILE` name another checkout's
- **THEN** the id is that of the checkout that holds the folder

### Requirement: A build takes the id it is given, else git's, else unknown

A build SHALL be named by the tree id that it is given, where that is not empty, else by its checkout's, else by `unknown`. It SHALL never be named by a commit. Where it is given text that is not 40 or 64 lowercase hexadecimal digits, the build SHALL fail, naming the variable and the text. Where git gives no id, the build SHALL warn with git's words.

#### Scenario: An id given
- **WHEN** a build in a checkout is given another tree's id
- **THEN** it is named by the id given

#### Scenario: An empty id given
- **WHEN** a build in a checkout is given an empty text
- **THEN** it is named by the checkout's tree id

#### Scenario: No checkout
- **WHEN** a build in a folder that no checkout holds is given nothing
- **THEN** it is named `unknown`, with a warning that holds git's words

#### Scenario: Text that is no id
- **WHEN** a build is given `v1.2.3`
- **THEN** it fails, naming the variable and `v1.2.3`

### Requirement: One call gives a build script all that its program names

One call, given a tool's name in capitals and the paths that its program is built from, SHALL give the program `<NAME>_TREE`, the tree id, and `<NAME>_BUILD`, `<compiler> for <target>`, where `<compiler>` is what the build's `rustc -V` prints. It SHALL read the id that the build is given from `<NAME>_TREE`.

#### Scenario: A tool's build
- **WHEN** a build script calls it with `WEIR`
- **THEN** the program is given `WEIR_TREE` and `WEIR_BUILD`, and no other variable

### Requirement: The build script runs again at a commit and at an edit of the program's files alone

The build script SHALL run again where `<NAME>_TREE` changes, where the checkout's HEAD moves, by a commit, a checkout or a reset, and where a tracked file under the paths that the call names changes. It SHALL NOT run again at an edit of any other file that is not committed.

#### Scenario: An edit of a document
- **WHEN** a tracked document outside the named paths is edited and not committed
- **THEN** no file that the script watches has changed

#### Scenario: An edit of code
- **WHEN** a tracked file under a named path is edited
- **THEN** a file that the script watches has changed

#### Scenario: A commit
- **WHEN** a commit is made, on a branch whose ref git holds packed, on one it holds in a file, and at a detached HEAD
- **THEN** a file that the script watches has changed

#### Scenario: No file that is missing
- **WHEN** a tracked file under a named path is deleted from the disk, or the branch's ref is packed
- **THEN** each path that the script watches exists, so a second build does not run it again

### Requirement: A flake's source gives the same id inside a Nix build

`source-tree.sh <folder>`, a file of the crate, SHALL print the tree id of every file of the folder, a flake's source, with no git folder there. It SHALL read no git configuration of the host or the user and write nothing in the folder. It SHALL fail and print no id where the folder is not there or git fails.

#### Scenario: One id for one set of files
- **WHEN** one checkout holds an executable file, a link and a tracked file that `.gitignore` names, and Nix copies it as a flake's source, first clean, then with a changed file, then with a new file that is not added too
- **THEN** at each step the script's id for Nix's copy equals the crate's id for the checkout, the first is that of HEAD's tree, the second differs from it, and the third equals the second

#### Scenario: A folder that is not there
- **WHEN** the script is given a folder that is not there
- **THEN** it exits with a failure and prints nothing on standard output

### Requirement: A program's bytes hold no commit's id

The bytes of a program that takes its name from the crate SHALL hold the tree id, and SHALL NOT hold the id of the commit that it was built at, neither whole nor in git's short form.

#### Scenario: A program built at a known commit
- **WHEN** a small program is compiled with what the crate gives at a checkout whose commit is the same at each run
- **THEN** its bytes hold the tree id, and neither the commit's whole id nor the one that `git rev-parse --short HEAD` prints

### Requirement: The crate stands by itself

The crate SHALL depend on no other package, of weir's or of anyone's, outside its own tests. So a tool names it at one revision of weir and the rest of weir at another.

#### Scenario: Its dependencies
- **WHEN** the crate's manifest is read
- **THEN** it holds no dependency and no build dependency
