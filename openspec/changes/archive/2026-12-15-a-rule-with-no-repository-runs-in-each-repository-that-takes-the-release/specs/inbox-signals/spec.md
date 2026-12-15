## MODIFIED Requirements

### Requirement: An own signal a rule made is its capture's title

An own signal with no nature SHALL be taken, with a rule's move or with none, only as `<key>#1` with its excerpt and assertion its capture's title, or its key where it has none, asserted by its capture's source, at `title`, with no subjects, argument or cut; any other SHALL be refused naming the field. Its excerpt stands in its capture's offer and SHALL NOT be looked for in raw material (26, 127; core.16; a-releases-work-runs-in-each-repository-that-takes-it).

#### Scenario: A rule's signal whose excerpt is not the title

- **WHEN** a take gives the inbox a capture titled `Daily stand-up` with an own signal of no nature whose excerpt is `Weekly stand-up`, and a rule's drop
- **THEN** it is refused, naming `excerpt`, and nothing is written

#### Scenario: A signal of no nature with no rule's move

- **WHEN** a take gives the inbox a capture titled `Daily stand-up`, not unread, with an own signal of no nature whose excerpt is `Daily stand-up`, and no rule's move
- **THEN** it is taken: the signal `<key>#1` is written with no nature and stands with no move, and the capture is not unread
