# store-tree Specification

## Purpose
The one tree of a store's log in weir: the leaf of each event, the tree's root at each size, a store's chain of events, each signed head read and checked under a head key, and each consistency and inclusion proof, for every tool that checks a store's log.

## Requirements

### Requirement: A leaf is the hash of its event's six members

A leaf SHALL be the SHA-256 of the byte 0 and the RFC 8785 JSON of the object of six members: `args`, the lowercase hex SHA-256 of the RFC 8785 JSON of the event's arguments or of `null`, and the event's `client`, `name`, `number`, `parent` and `session`. No other field of the event SHALL change it.

#### Scenario: The claim's example
- **WHEN** the leaf is made of `v1.Example` at number 1, parent 0, client `c1`, session `s1`, with the arguments `{"b":2,"a":"x"}`
- **THEN** its object is `{"args":"768ca668c0f84dd39bf269e25c9a3f0af4812e41026b6fead9a2666078ef16f6","client":"c1","name":"v1.Example","number":1,"parent":0,"session":"s1"}`, and its leaf is `16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138`

#### Scenario: An event with no arguments
- **WHEN** the leaf is made of the example's event with the arguments `null`
- **THEN** its `args` is `74234e98afe7498fb5daf1f36ac2d78acc339464f950703b8c019892f982b90b`, the SHA-256 of `null`

#### Scenario: Arguments in another order
- **WHEN** two events differ only in the order of their arguments' members, and a third in the order of an array among them
- **THEN** the first two have one leaf, and the third another

#### Scenario: A field more
- **WHEN** a document's event also holds `createdAt`
- **THEN** it reads as the event without it, and its leaf is the example's

### Requirement: A store's document is read whole

weir SHALL read a store's document as its store's id, its object's class, its events, its signed heads and, where it holds them, the subtrees before its first event, its consistency proofs and its events held alone. A member of no form, a member it lacks or a hash not of 64 lowercase hex digits SHALL make it unreadable, naming why. Its heads' origin SHALL be the caller's domain, its class and its store's id, joined by `/`.

#### Scenario: A document with only a whole log
- **WHEN** a document holds the store `timber_d1`, the class `TimberStore`, two events and one head
- **THEN** it reads with no subtree, no proof and no event held alone, and its origin under the domain `example.dev` is `example.dev/TimberStore/timber_d1`

#### Scenario: A document with a member of no form
- **WHEN** a document holds the member `tree`, or lacks its store, its class or its events, or is no JSON, or holds `AB` as a subtree
- **THEN** it does not read, and the words name `tree` or `AB` where it holds them

### Requirement: The tree's root at each size is RFC 9162's

The root of a store's tree at each size SHALL be RFC 9162's: the hash of no bytes for no leaf, a leaf's own hash for one, and the SHA-256 of the byte 1, the left subtree's root and the right's for more. A tree given by the roots of its perfect subtrees SHALL give the same roots at its size and after it.

#### Scenario: The vectors of RFC 9162's tree
- **WHEN** the roots are made at each size over the eight leaf inputs of transparency-dev/merkle's test constants, from no leaf and from each size's perfect subtrees
- **THEN** each root is that size's root hash of the same constants

### Requirement: A store's chain holds where each event follows the one before

A store's chain SHALL hold where its first event is numbered one more than the size that its subtrees before it cover, it holds one subtree for each perfect subtree of that size, each later event is numbered one more than the one before, and each names that one as its parent. Otherwise it SHALL fail at the first event that breaks it, with why, and give the roots up to the event before.

#### Scenario: Five events in order
- **WHEN** a document holds events 1 to 5, each naming the one before
- **THEN** the chain holds from 0 to 5, and its root at each size 0 to 5 is the tree's

#### Scenario: A missing event
- **WHEN** event 3 of events 1 to 5 is missing
- **THEN** the chain fails at event 4, "event 4 follows event 2", with the roots at sizes 0, 1 and 2

#### Scenario: A wrong parent
- **WHEN** event 3 names 1 as its parent, or a document starts at event 5 with no subtree before it
- **THEN** the chain fails at event 3, naming 1 and 2, or at event 5, naming the 4 events before it

#### Scenario: A chain from the subtrees before it
- **WHEN** a document holds events 6 to 8 and the roots of the four leaves and the one leaf before them
- **THEN** the chain holds from 5 to 8 with the tree's roots there; with one subtree too few, or a subtree before event 1, it fails at its first event

### Requirement: A signed head is read as a checkpoint of its store under a given key

weir SHALL read a signed head as a C2SP checkpoint in a C2SP signed note, and SHALL hold it signed only where its checkpoint's origin is its store's and an Ed25519 key that weir is given signed it under that origin as its key name. A note, a checkpoint, an origin or a signature that fails SHALL leave it unsigned, naming why.

#### Scenario: A head of a given key
- **WHEN** a head of `timber_d1` at size 3 is signed by the stage's key, and read under another key and the stage's
- **THEN** it reads at size 3 with its root, signed, and a key given twice is one key

#### Scenario: A head of another key
- **WHEN** a head is signed by a key that weir is not given, or its signature under the given key's name and id is changed
- **THEN** it is not signed, "no head key that the trusted root gives signed it", or "its signature does not verify"

#### Scenario: A head of another store
- **WHEN** a head of the store `notes_d1` is read as a head of `timber_d1`, under keys that sign both
- **THEN** it reads at its size, and is not signed, naming both origins

#### Scenario: A head with no checkpoint
- **WHEN** a signed note holds only an origin, or a checkpoint carries no signature
- **THEN** it is not signed, "it is no checkpoint", or "it is no signed note"

### Requirement: A head key's verifier is C2SP signed note's

A head key's verifier key under an origin SHALL be the origin, the hex of the first four bytes of the SHA-256 of the origin, a newline, the byte 1 and the key, and the base64 of the byte 1 and the key, joined by `+`. weir SHALL read a key from the base64 of the byte 1 and its 32 bytes, and from the base64 of its 32 bytes, and refuse any other text, naming why.

#### Scenario: The cloud's key of the local stage
- **WHEN** the key is read from the line `AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi`, and from `fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0+I=`
- **THEN** both are the key of the seed `d59b59727c4b742d77b543fa637ef262b20dc2233aab4b64d13b6540214f3cc6`, its verifier key under an origin is the origin, the key id that SHA-256 gives and the line, joined by `+`, and a head that the seed signs under the origin is signed

#### Scenario: Text that is no key
- **WHEN** a key is read from `no key`, from the base64 of 31 bytes, or from a line whose first byte is not 1
- **THEN** it is refused, naming no base64, the 31 bytes, or the first byte

#### Scenario: Signed note's own example
- **WHEN** the key of the verifier key `PeterNeumann+c74f20a3+ARpc2QcUPDhMQegwxbzhKqiBfsVkmqq/LDE4izWy10TW` checks the signed note of golang.org/x/mod/sumdb/note's example
- **THEN** its verifier key under `PeterNeumann` is that verifier key, and the note is signed by it and by no other key

### Requirement: A cloud's served keys are read as one list

weir SHALL read a cloud's served keys as one list, a line each, the current key first and each earlier one after it. Where a line does not read, weir SHALL refuse the whole text, naming the line by its number.

#### Scenario: One key
- **WHEN** the served text is one line, with or without its newline
- **THEN** the list is that key, and a head by it counts

#### Scenario: A line that does not read
- **WHEN** the second line of the served text is empty or `no key`
- **THEN** the whole text is refused, naming line 2

### Requirement: A cloud's keys count in the ledger's own order

Given the heads of one ledger in the ledger's order, of any store, weir SHALL answer for each whether it counts, and by which listed key. Once a head signed by a later key stands, no head after it SHALL count by an earlier key, and each head before it SHALL go on counting. A head by a key that the list does not hold SHALL count for nothing, naming that key, and SHALL end no key. weir SHALL read no time for this.

#### Scenario: Heads by two keys in order
- **WHEN** a ledger holds two heads by the earlier key and then two by the later
- **THEN** each counts, by its own key

#### Scenario: A head by the earlier key after one by the later
- **WHEN** a ledger holds a head by the earlier key, one of another store by the later key, and then one by the earlier key
- **THEN** the first two count, and the third counts for nothing, naming both keys

#### Scenario: A head by a key that the list does not hold
- **WHEN** a head by a third key comes before one by the earlier key
- **THEN** the first counts for nothing, naming the third key by its name and key id, and the second counts

### Requirement: Each head is held to the events or tied to a head that holds

A signed head SHALL hold where the store's chain gives its size and its root is the tree's there, and fail where its root is another. A head whose size the chain does not give SHALL hold where a consistency proof ties it, either way, to a head that holds, fail where such a proof fails, and be unproved where none ties it. The chain SHALL fail where no head that holds has its subtrees' root.

#### Scenario: Heads over the events held
- **WHEN** a document holds events 1 to 5 and heads at sizes 3 and 5 over them
- **THEN** both heads hold

#### Scenario: A head after an altered event
- **WHEN** event 2 of a document is altered after its head at size 3 was signed
- **THEN** the chain holds and the head fails, naming its root and the events' root at size 3

#### Scenario: A head tied by consistency
- **WHEN** a document holds events 5 to 8, the subtree of the four before, heads at sizes 2 and 4, and a proof from 2 to 4; or events 1 and 2, heads at 6, 2 and 8, and proofs from 6 to 8 and from 2 to 6
- **THEN** each head holds

#### Scenario: A head with no proof
- **WHEN** a head at size 2 has only a proof from size 3 to 4
- **THEN** it is unproved, and the head at size 4 holds

#### Scenario: A consistency proof changed
- **WHEN** a hash of the proof from 2 to 4 is changed
- **THEN** the head at size 2 fails, naming the proof that does not check

#### Scenario: Subtrees that no head gives
- **WHEN** the subtree before event 5 is not the tree's, or no head is at size 4
- **THEN** the chain fails at event 5, naming size 4 and the subtrees' root where a head is there

### Requirement: An event held alone is tied to a head that holds

An event held alone SHALL hold where its inclusion proof ties its leaf to the root of a head that holds at the proof's size, and fail where the proof does not check or no head that holds is at that size.

#### Scenario: An event held alone
- **WHEN** event 2 is held alone with its inclusion proof at size 4, beside a head at size 4 that holds
- **THEN** it holds, and event 3 with event 2's proof fails, naming size 4

#### Scenario: An event at a size with no head
- **WHEN** event 2 is held alone with its proof at size 6, and no head holds at size 6
- **THEN** it fails, "no head that holds is at size 6"

### Requirement: The tree builds for WebAssembly

The tree's crate SHALL build for wasm32-unknown-unknown, and SHALL read no file, clock, network or random source.

#### Scenario: The build for wasm32-unknown-unknown
- **WHEN** the crate is built for wasm32-unknown-unknown
- **THEN** the build passes

### Requirement: The tree's crate names no tool

The tree's crate SHALL name no tool of the family in its code, its tests or its files, and SHALL take the domain of each head's origin from its caller.

#### Scenario: The crate's files
- **WHEN** every file of the crate but its names test is read for the names of the family's tools, each as a whole word in any case
- **THEN** none holds one

### Requirement: A tool grows a store's tree one event at a time

weir SHALL let a tool give the size of a store's tree and the hashes that it kept, add the next event's leaf, and read back the tree's size, the hashes to keep and the root. The hashes SHALL be the roots of the perfect subtrees that RFC 9162 splits the size into, the largest first. The root SHALL be the one that a store's chain gives at that size, and a tree of no event SHALL keep no hash and have RFC 9162's root of no leaf.

#### Scenario: A tree of no event
- **WHEN** a tool gives size 0 and no hash
- **THEN** the root is `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`, and there is no hash to keep

#### Scenario: One event at a time
- **WHEN** a tool starts from no event and, for each of events 1 to 8, gives the size and the hashes that it kept, adds the event's leaf and keeps what it reads back
- **THEN** the root after each event is the root that the chain of the same events gives at that size

#### Scenario: The hashes to keep
- **WHEN** a tree has grown to five leaves
- **THEN** the hashes to keep are the root of the first four leaves and then the fifth leaf, at size 5

#### Scenario: Going on from any size
- **WHEN** a tree over any leaves is stopped at any size, and another is made from the size and the hashes read back
- **THEN** both have RFC 9162's root at that size and at each size after it, as the same leaves are added

### Requirement: A size that does not fit its hashes is refused

weir SHALL refuse a size of a store's tree given with more or fewer hashes than the perfect subtrees that RFC 9162 splits the size into. The refusal SHALL name the size, the number of hashes that it needs and the number given.

#### Scenario: One hash too few
- **WHEN** a tool gives size 5 and one hash
- **THEN** it is refused, "a tree of 5 leaves is kept as 2 hashes, not 1"

#### Scenario: A hash for a tree of no event
- **WHEN** a tool gives size 0 and one hash
- **THEN** it is refused, "a tree of 0 leaves is kept as 0 hashes, not 1"

#### Scenario: Any other number of hashes
- **WHEN** a tool gives any size and any number of hashes
- **THEN** it is taken where the number is that of the size's perfect subtrees, and refused otherwise
