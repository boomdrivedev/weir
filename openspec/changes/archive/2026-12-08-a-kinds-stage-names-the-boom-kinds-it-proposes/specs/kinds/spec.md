## ADDED Requirements

### Requirement: A stage reads the kinds of claims it proposes
A stage's `proposes` SHALL read with the stage: the kinds of claims the
stage proposes, each by its name as written, in the order written. A
stage that leaves `proposes` out, or declares it empty, SHALL read
proposing none, and `proposes` SHALL never be among the stage's sections
(53, 56; an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom).

#### Scenario: A stage reads the kinds it proposes
- **WHEN** a kind's three stages declare `proposes = ["narrative", "decision"]`, `proposes = []` and no `proposes`
- **THEN** the first reads proposing `narrative` then `decision`, the second and the third proposing none, and none of the three holds `proposes` among its sections

### Requirement: Any stage may name the kinds it proposes, and what they are is the reader's
Any stage MAY declare `proposes`, a conversation or a stage with a
deliverable, one that waits, repeats or hibernates or not, and none
SHALL be refused for it but by its shape. A name SHALL be held against
no list of kinds: which kinds of claims there are, and what a stage that
proposes does, SHALL be left to the reader (53, 58).

#### Scenario: Any stage may propose
- **WHEN** a conversation that waits and hibernates declares `proposes = ["decision"]`, and a stage delivering `tasks` with `repeat = "per-task-group"` declares `proposes = ["term"]`
- **THEN** the declaration reads, the first stage proposing `decision`, waiting and hibernating, and the second proposing `term` and repeating per task group

#### Scenario: A kind of claim the format does not know
- **WHEN** a stage declares `proposes = ["ruling", "Decision"]`
- **THEN** the stage reads proposing `ruling` then `Decision`, as written, and the declaration is not refused

### Requirement: A proposes on a kind's table is a section
On a kind's own table `proposes` is no field the format names: it SHALL
be returned among the kind's sections and SHALL never be read as its
stages' (53, 56).

#### Scenario: A proposes on a kind's table is a section
- **WHEN** a kind's table declares `proposes = ["decision"]` beside its one stage, which declares no `proposes`
- **THEN** the kind reads with `proposes` returned unread among its sections, and its stage proposing none

### Requirement: A stage's proposes of the wrong shape is refused
A stage's `proposes` that is not an array of strings SHALL be refused
naming that stage's `proposes` field, and so SHALL one that names a kind
by an empty string, as a field of the wrong shape is, and the
declaration SHALL return no kind (57).

#### Scenario: A proposes of the wrong shape
- **WHEN** three stages of one kind declare `proposes = "decision"`, `proposes = ["decision", 3]` and `proposes = [""]`
- **THEN** the declaration is refused naming each stage's `proposes` field in stage order, the first two because it must be an array of strings and the third because each kind it proposes has a name, and no kind is returned

### Requirement: The pack's kinds cases hold a stage that proposes
Among its kinds cases citing 51 to 58, the pack SHALL hold a kind with a
stage that declares the kinds of claims it proposes and a stage that
declares none, read with each as written (53, 58; C.7).

#### Scenario: A stage that proposes is a case of its own
- **WHEN** a case's declaration gives `study` the stages `gather`, delivering commits and declaring no `proposes`, and `conclude`, a conversation that waits with `proposes = ["narrative", "decision", "invariant"]`
- **THEN** the case cites 53 and 58 and expects `gather` proposing none and `conclude` proposing `narrative`, `decision` then `invariant`, and the crate gives each

### Requirement: A case whose stage differs in what it proposes is named
A stage a declaration's kinds case expects with `proposes` left out
SHALL be one read proposing none, and a case whose stage differs from
the stage read in what it proposes SHALL be named, with what each stage
read proposes and what the case expects of each (53; C.7).

#### Scenario: A case whose stage differs in what it proposes is named
- **WHEN** a case expects `talk`'s one stage `draft`, a conversation, with `proposes = ["decision"]`, and the stage read proposes none
- **THEN** the crate's tests give one difference naming the case, with `draft` read proposing none and expected proposing `decision`
