## ADDED Requirements

### Requirement: weir names its revision and its build, never a version

`weir --version` and `weir -V` SHALL print one line, `weir revision <revision>, built by <compiler> for <target>`, exit 0, and name no version. `<revision>` SHALL be the commit that `WEIR_REVISION` names where the build is given a value that is not empty, else the commit that the HEAD of the build's git checkout names, else `unknown`. `<compiler>` SHALL be what the build's `rustc -V` prints, and `<target>` the build's target.

#### Scenario: The version line
- **WHEN** `weir --version` runs
- **THEN** it prints `weir revision <revision>, built by rustc <release> for <target>` and a newline, exits 0, and the line holds no `0.0.0`

#### Scenario: The short flag
- **WHEN** `weir -V` runs
- **THEN** it prints the line that `weir --version` prints

#### Scenario: A build in a checkout
- **WHEN** weir is built in a git checkout and given no `WEIR_REVISION`
- **THEN** `<revision>` is the full commit that the checkout's HEAD names

#### Scenario: A revision given
- **WHEN** weir is built in a git checkout with `WEIR_REVISION` naming another commit
- **THEN** `<revision>` is the commit that `WEIR_REVISION` names

#### Scenario: An empty revision given
- **WHEN** weir is built in a git checkout with `WEIR_REVISION` set and empty
- **THEN** `<revision>` is the full commit that the checkout's HEAD names

#### Scenario: No checkout
- **WHEN** weir is built in a folder that no git checkout holds and given no `WEIR_REVISION`
- **THEN** `<revision>` is `unknown`

#### Scenario: A commit on the branch builds the line again
- **WHEN** the checkout's HEAD names a branch
- **THEN** the build runs again when HEAD's file or the branch's file changes, each of which a commit, a checkout or a reset writes

#### Scenario: A detached HEAD
- **WHEN** the checkout's HEAD names a commit and no branch
- **THEN** the build runs again when HEAD's file changes
