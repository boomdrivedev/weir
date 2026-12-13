# shared-branch-copy Specification

## Purpose
A remote's copy of its shared branches: one fetch brings the branches a
reader names, and every branch under the prefixes it names, into the
copy in one call, and every read of the copy makes no call to the
remote.

## Requirements

### Requirement: One fetch brings the named branches and every branch under the named prefixes

A fetch SHALL be handed a remote, its copy, branch names and prefixes, a prefix being a branch's name followed by `/`. In one call to the remote it SHALL bring into the copy the remote's tip of each named branch and of every branch whose name begins with a named prefix, and SHALL make the copy, a bare repository, where it is missing. It MAY also bring a branch whose name begins with a named branch's name.

#### Scenario: Several branches and a prefix in one call
- **WHEN** the remote holds `l/main`, `l/runner/one` and `l/runner/two`, no fetch has made the copy, and a fetch names the branch `l/main` and the prefix `l/runner/`
- **THEN** the remote is called once, the copy is made, and reading each of the three branches from the copy gives the remote's tip of it

### Requirement: A branch the remote lacks fails no fetch

A fetch SHALL succeed where the remote holds no branch of a name it is handed, or no branch under a prefix it is handed, and reading such a branch from the copy SHALL then give no tip.

#### Scenario: A named branch the remote lacks
- **WHEN** a fetch names the branches `l/main` and `l/gone`, and the remote holds `l/main` alone
- **THEN** the fetch succeeds with one call to the remote, the copy holds `l/main` at the remote's tip, and reading `l/gone` from the copy gives no tip

### Requirement: A fetch leaves no branch in the copy that the remote no longer holds

Once a fetch ends, the copy SHALL hold no branch that the fetch covers, by a name or under a prefix it was handed, and that the remote no longer holds. A branch of the copy that the fetch does not cover SHALL stay as it was.

#### Scenario: A branch deleted on the remote
- **WHEN** a fetch of the prefix `l/runner/` brought `l/runner/one` and `l/runner/two` into the copy, the remote then deletes `l/runner/two`, and a fetch names the prefix `l/runner/` again
- **THEN** listing the copy's branches under `l/runner/` gives `l/runner/one` alone, and reading `l/runner/two` from the copy gives no tip

#### Scenario: A branch the fetch does not cover
- **WHEN** a fetch brought the branch `other` into the copy, the remote then deletes `other`, and a fetch names the branch `l/main` alone
- **THEN** reading `other` from the copy still gives the tip that the first fetch brought

### Requirement: A fetch of nothing makes no call

A fetch handed no branch name and no prefix SHALL make no call to the remote, SHALL make no copy, and SHALL change nothing in a copy that stands.

#### Scenario: A fetch of nothing
- **WHEN** a fetch is handed no name and no prefix
- **THEN** it succeeds, the remote is not called, and no copy is made

### Requirement: The copy lists its branches under a prefix with no call

Listing a copy's branches under a prefix SHALL give, in name order, the name of each branch that the copy holds whose name begins with the prefix, and SHALL make no call to the remote. A copy that no fetch has made SHALL list no branch.

#### Scenario: The branches under a prefix
- **WHEN** a fetch of the branch `l/main` and the prefix `l/runner/` brought `l/main`, `l/runner/two` and `l/runner/one` into the copy, and the copy's branches under `l/runner/` are listed
- **THEN** the listing gives `l/runner/one` then `l/runner/two`, and the remote is called by the fetch alone

#### Scenario: A copy that no fetch has made
- **WHEN** the branches under `l/runner/` of a copy that no fetch has made are listed
- **THEN** the listing gives no branch, makes no copy and makes no call to the remote

### Requirement: A fetch and a listing refuse what git cannot be handed

A fetch or a listing SHALL refuse a branch name that git cannot take as a branch's name, a prefix that is not such a name followed by `/`, and a remote whose address holds a password, before git runs. Each refusal SHALL name the name, the prefix or the address without its password.

#### Scenario: Names and prefixes git cannot be handed
- **WHEN** a fetch is handed, case by case, the name `-x`, the name `a..b`, the prefix `l/runner`, the prefix `/`, the prefix `l//`, and the remote `https://bot:s3cret@example.org/state.git`
- **THEN** each case is refused with its own words, naming what it refuses, no refusal holds `s3cret`, and no case makes a copy or calls the remote
