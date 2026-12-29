# ledger-roles Specification

## Purpose
Each member's role events in an account's ledger, checked again as every copy checks them: what stands for each, its place among its member's role events and its signature. The read answers no role, and refuses a ledger whose role events do not hold.

## Requirements

### Requirement: A membership gives only a member's first role

weir SHALL refuse the read at a `v1.RoleGranted` whose `givenBy` is a membership where an earlier entry is a role event of that member, a grant or a removal, whoever gave it. The refusal SHALL name the entry, the member and the digest of the member's last role event.

#### Scenario: A membership after a role event of the member
- **WHEN** a membership gives `m2` a role after an entry in which a membership gave `m2` a role, in which a member gave `m2` one, or in which a member ended `m2`'s role
- **THEN** the read is refused whole, naming the entry, `v1.RoleGranted`, `m2` and the digest of `m2`'s last role event

### Requirement: Each signed role event follows its member's last one

weir SHALL hold the `previous` of a `v1.RoleGranted` that a member gives, and of a `v1.RoleRemoved`, to the digest of the last role event of the member whose role it is. A grant SHALL name null exactly where that member has no role event.

#### Scenario: A member's roles one after another
- **WHEN** a membership gives `m2` a role, and the owner `m1` then signs a change of it, its removal and a new grant, each naming the digest of the one before, and a first grant to `m3` that names null
- **THEN** the copy reads to its head

#### Scenario: A grant that names a wrong previous
- **WHEN** a grant that a member signed names null or another digest for a member with a role event, or a digest for a member with none
- **THEN** the read is refused whole, naming the entry, what the grant names and the member's last role event, if any

#### Scenario: A removal that names a wrong previous
- **WHEN** a `v1.RoleRemoved` names a digest other than that of its member's last role event, or its member has none
- **THEN** the read is refused whole, naming the entry and the digest that it names

### Requirement: Each signed role event is checked as the cloud signs it

weir SHALL check the signature of a grant that a member gives, and of a removal, in the namespace `timber-grant`, over the message that the event's schema lists. It SHALL check it under a security key or a passkey that stands for its signer, `givenBy`'s `member` or the removal's `by`, before the entry, and SHALL refuse the read where the signature fails. weir SHALL judge no signer's role: whether it grants roles, the cloud judges at the write.

#### Scenario: The schema's examples of roles
- **WHEN** weir builds the messages of the examples of `v1.RoleGranted` that a member gives and of `v1.RoleRemoved`, in the account's domain that the shared definitions name
- **THEN** each signature verifies over its message under the key that it carries

#### Scenario: A grant whose signature fails
- **WHEN** a grant that names the member `m1` in `givenBy` is signed by a key that stands for nobody or for another member, over another role, or in the namespace `timber-key`
- **THEN** the read is refused whole, naming the entry, `v1.RoleGranted`, `m1` and its signature

#### Scenario: A removal whose signature fails
- **WHEN** a `v1.RoleRemoved` by `m1` is signed by a key that stands for nobody
- **THEN** the read is refused whole, naming the entry, `v1.RoleRemoved` and `m1`

#### Scenario: A grant by a key that does not stand
- **WHEN** a grant by `m1` is signed by a key of `m1` that was revoked before the grant's entry, or registered after it
- **THEN** the read is refused whole, naming the entry and that no key that stands for `m1` signed it

#### Scenario: A grant that no touch signed
- **WHEN** plain keys are allowed, and a grant by `m1` is signed by a plain key that stands for `m1`
- **THEN** the read is refused whole, naming the entry and that no touch signed it
