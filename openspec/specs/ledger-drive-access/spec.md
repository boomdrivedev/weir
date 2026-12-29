# ledger-drive-access Specification

## Purpose
Each entry of a drive's access in an account's ledger, a grant or a removal, held to what its signer signed: whom it names, as a member, a guest or a team. An entry that fails is passed over with why. weir gives no answer yet about who can see a drive.

## Requirements

### Requirement: A drive's access entry says whom it names by a kind

weir SHALL read whom a `v1.DriveAccessGranted` or a `v1.DriveAccessRemoved` names from `is` of its `to`, `member`, `guest` or `team`, and SHALL read no kind from the form of an id.

#### Scenario: A receiver that is a bare id
- **WHEN** a grant's `to` is the bare id of a member or of a team
- **THEN** the event fails its version's check, and the read is refused, naming the entry

### Requirement: A drive's access entry is checked as its signer signed it

weir SHALL check the signature of each entry of a drive's access in the namespace `timber-grant`, under a security key or a passkey that stands for its `by` before the entry, over lines that each end in a newline: `timber-grant/1`; `drive-access-granted` or `drive-access-removed`; the domain's digest; the drive; `is` of `to`; the id that `to` names; a grant's role; the previous digest, or an empty line where a grant names none; and `by`.

#### Scenario: The messages of the examples
- **WHEN** weir builds the messages of the four examples of `v1.DriveAccessGranted` and the one of `v1.DriveAccessRemoved`, in the account's domain that the shared definitions name
- **THEN** each equals the text that the cloud's test holds, and each signature verifies over it under the examples' key

#### Scenario: Another message under an example's signature
- **WHEN** the signature of an example is checked over its lines with no line for `is`, or with another kind in `is`
- **THEN** it fails

### Requirement: A grant that names a person as what they are not is passed over

weir SHALL pass over a `v1.DriveAccessGranted` that names as `member` a person who holds no role in the ledger at its place, one that names as `guest` a person who holds a role there, and each entry of a drive's access whose signature fails. It SHALL give each one's number, its event and why, in the ledger's order, and SHALL refuse no read for it.

#### Scenario: Entries that name each as what they are
- **WHEN** an owner grants a drive to a member with a role, to a guest with none and to a team, and ends each grant
- **THEN** the copy reads to its head, and weir passes over none

#### Scenario: A member who holds no role
- **WHEN** a grant names as `member` a person who never had a role, or one whose role a `v1.RoleRemoved` ended before it
- **THEN** the copy reads to its head, and weir passes over the entry, naming the person and that they hold no role; a grant before the role ended, and one after a role is given again, are not passed over

#### Scenario: A guest who holds a role
- **WHEN** a grant names as `guest` a person who holds a role
- **THEN** the copy reads to its head, and weir passes over the entry, naming the person and that they hold a role; a grant that names them as `guest` once their role is removed is not passed over

#### Scenario: A grant signed for a member and written for a guest
- **WHEN** the owner signs a grant to the member `m2`, `m2`'s role is removed, and the ledger then holds the grant with that signature and `m2` named as `guest`
- **THEN** the copy reads to its head, and weir passes over the entry for its signature

### Requirement: A removal names its receiver as the standing grant does

weir SHALL count a `v1.DriveAccessRemoved` that names its receiver as the grant that stands on its drive does, by the same `is` and the same id, whatever role they hold in the ledger by then. One that names no standing grant so ends nothing, and weir SHALL pass it over, saying that the drive grants nothing to whom it names.

#### Scenario: A guest's grant removed once they hold a role
- **WHEN** a person holds a guest's grant, is given a role, and a removal names them as `member`, and then one as `guest`
- **THEN** weir passes over the first, since the drive grants nothing to that member, and the second ends the grant

#### Scenario: A removal that does not count
- **WHEN** a removal names a standing grant's receiver on another drive, or its signature fails
- **THEN** weir passes it over, and the grant stands until a removal that counts

#### Scenario: A ledger that the cloud writes
- **WHEN** a ledger holds a guest's grant ended once they hold a role, one changed to a member's and ended, a member's grant ended with their role, and a team's grant ended, each as the cloud writes it
- **THEN** the copy reads to its head, and weir passes over none

### Requirement: Which grants stand for a removal

weir SHALL hold a grant that counts in place of the one that stood to the same id on its drive, by whichever kind it names them. A `v1.RoleRemoved` SHALL end each grant to its member on every drive, and a later role SHALL bring none back. An entry that is passed over SHALL change no grant.

#### Scenario: A guest's grant changed once they hold a role
- **WHEN** a grant that names the person as `member` changes that guest's grant, and a removal names them as `guest`, and then one as `member`
- **THEN** weir passes over the first, and the second ends the grant

#### Scenario: A member's grant ended with their role
- **WHEN** a member holds a grant, their role is removed, and a removal then names them as `member` or as `guest`, before a new role or after it
- **THEN** weir passes over each removal, since the grant ended with the role
