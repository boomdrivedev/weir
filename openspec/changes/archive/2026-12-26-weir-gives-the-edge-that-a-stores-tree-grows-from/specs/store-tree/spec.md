# Spec Delta

## ADDED Requirements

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
