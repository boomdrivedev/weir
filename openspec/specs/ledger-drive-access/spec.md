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

weir SHALL check the signature of each entry of a drive's access in the namespace `timber-grant`, under a security key or a passkey that stands for its `by` before the entry, over lines that each end in a newline: `timber-grant/2`; `drive-access-granted` or `drive-access-removed`; the domain's digest; the drive; `is` of `to`; the id that `to` names; a grant's role; the previous digest, or an empty line where a grant names none; and `by`.

#### Scenario: The messages of the examples
- **WHEN** weir builds the messages of the four examples of `v1.DriveAccessGranted` and the one of `v1.DriveAccessRemoved`, in the account's domain that the shared definitions name
- **THEN** each equals the text that the cloud's test holds, and each signature verifies over it under the examples' key

#### Scenario: Another message under an example's signature
- **WHEN** the signature of an example is checked over its lines with no line for `is`, with `timber-grant/1` as the first line, or with another kind in `is`
- **THEN** it fails

### Requirement: An entry that names a person as what they are not is passed over

weir SHALL pass over an entry of a drive's access that names as `member` a person who holds no role in the ledger at its place, one that names as `guest` a person who holds a role there, and one whose signature fails. It SHALL give each one's number, its event and why, in the ledger's order, and SHALL refuse no read for it.

#### Scenario: Entries that name each as what they are
- **WHEN** an owner grants a drive to a member with a role, to a guest with none and to a team, and ends each grant
- **THEN** the copy reads to its head, and weir passes over none

#### Scenario: A member who holds no role
- **WHEN** a grant or a removal names as `member` a person who never had a role, or one whose role a `v1.RoleRemoved` ended before it
- **THEN** the copy reads to its head, and weir passes over the entry, naming the person and that they hold no role; a grant before the role ended, and one after a role is given again, are not passed over

#### Scenario: A guest who holds a role
- **WHEN** a grant or a removal names as `guest` a person who holds a role
- **THEN** the copy reads to its head, and weir passes over the entry, naming the person and that they hold a role; a grant that names them as `guest` once their role is removed is not passed over

#### Scenario: A grant signed for a member and written for a guest
- **WHEN** the owner signs a grant to the member `m2`, `m2`'s role is removed, and the ledger then holds the grant with that signature and `m2` named as `guest`
- **THEN** the copy reads to its head, and weir passes over the entry for its signature
