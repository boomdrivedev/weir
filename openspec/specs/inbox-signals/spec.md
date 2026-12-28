# inbox-signals Specification

## Purpose
Records what is read from a capture and what curation decides about it:
a capture's signals and its one reading, a signal's one standing move,
and the batches moves are proposed in (25 to 33; C.2).

## Requirements

### Requirement: A signal holds every field, and its nature is one of five

A signal SHALL be recorded as `weir-signal/1` with its identity, its nature in the field `kind`, who asserted it, what it asserts, its subjects and what it argues with (each a list, possibly empty), its excerpt and where it stands (25; C.2; record 0002). A signal lacking a field, or whose nature is not constraint, ask, question, commitment or reaction, SHALL be refused naming the field, but for an own signal a rule made, which has no nature (127).

#### Scenario: A signal of an unknown nature

- **WHEN** a reading holds a signal whose nature is `complaint`
- **THEN** the reading is refused, naming that signal and its `kind`

#### Scenario: Empty lists

- **WHEN** a signal with no subjects and nothing it argues with is written and read back
- **THEN** it reads back with both lists empty

#### Scenario: An own signal a rule made has no nature

- **WHEN** a tip holds a capture, not unread, titled `Daily stand-up`, whose one signal `#1` has no `kind`, its excerpt and assertion `Daily stand-up`, asserted by its source, at `title`
- **THEN** the inbox reads, and the signal reads back with no nature

#### Scenario: A signal of no nature that no rule made

- **WHEN** a tip holds an unread capture whose reading's signal `#1` has no `kind`
- **THEN** reading the inbox is refused, naming the path of its `signals.rec` and `kind`

### Requirement: A capture's own signal is recorded in the same write as the capture

The capture, own signal and rule's move the capture crate hands over SHALL be written in one write as `capture.rec`, a `signals.rec` holding the one signal `<key>#1`, its excerpt as cut and, where cut, a `cut` field of the lines and bytes left out as `<n> lines and <b> bytes`, the move appended to `moves.rec`, and the item it makes (19, 20, 27, 126; core.13). A capture with no own signal SHALL be written with no `signals.rec`.

#### Scenario: A cut own signal

- **WHEN** the capture crate hands over `release/mise/2026.10.10` with an own signal cut leaving out 812 lines and 39 020 bytes
- **THEN** one write adds `capture.rec` and `signals.rec`, the signal `release/mise/2026.10.10#1` with `cut: 812 lines and 39020 bytes`

#### Scenario: An unread capture

- **WHEN** the capture crate hands over a capture with no own signal
- **THEN** the write adds `capture.rec` alone, marked unread

#### Scenario: A held key

- **WHEN** the capture crate hands over a capture under a key the inbox holds
- **THEN** it is refused as held and nothing is written (14)

#### Scenario: A rule's drop in the capture's write

- **WHEN** the capture crate hands over a meeting's capture, its rule's own signal and `stand-ups`' drop with the reason `a stand-up`
- **THEN** one write adds `capture.rec`, `signals.rec` and the drop of `#1` appended to `moves.rec`, its target and its note `a stand-up`

#### Scenario: A rule's join makes its item in the capture's write

- **WHEN** the capture crate hands over a release's capture, its own signal and `point-releases`' join naming `point-releases-20261112T103000Z`, and the inbox holds no item of that rule
- **THEN** one write adds `capture.rec`, `signals.rec`, the join appended to `moves.rec`, and the item's `item.rec`

#### Scenario: A daily stand-up dropped as it lands

- **WHEN** a meeting's offer titled `Daily stand-up`, with no excerpt, stating its length and three attendees, is taken with C.9's policy through an inbox over its tip
- **THEN** one write adds the capture, not unread, one own signal of the title with no nature, and a drop by `rule:stand-ups`, and no reader is charged with the capture (S27)

### Requirement: Signals are numbered in reading order

A capture's signals SHALL be numbered from 1 in the order they were read, and a signal's identity SHALL be `<key>#<n>` (27; C.2). An inbox whose `signals.rec` numbers otherwise, or names another capture's key, SHALL be refused naming the path.

#### Scenario: Three signals read

- **WHEN** a reader's reading of `meeting/file/ab12` holds three signals
- **THEN** they are written as `meeting/file/ab12#1`, `#2` and `#3`, in the order handed

#### Scenario: A gap in the numbers

- **WHEN** a tip's `signals.rec` holds `#1` and `#3`
- **THEN** reading the inbox is refused, naming the path

### Requirement: A capture has at most one reading

A reading SHALL be written only for a capture the inbox holds that has neither an own signal nor a reading; any other SHALL be refused naming the capture (28; core.17). A reading of no signals SHALL be written as a `signals.rec` holding no record, so the capture is no longer unread.

#### Scenario: A second reading

- **WHEN** a reading is written for a capture that already has one
- **THEN** it is refused, naming the capture, and nothing is written

#### Scenario: A reading of a capture with an own signal

- **WHEN** a reading is written for a capture whose offer carried an own excerpt
- **THEN** it is refused, naming the capture

#### Scenario: A reading of nothing

- **WHEN** a reader reads a capture and finds no signal
- **THEN** the write adds a `signals.rec` with no record, and the capture is no longer unread

### Requirement: A reading is written whole or refused whole

A reading SHALL be written whole, or refused whole naming each signal that could not be taken and why, writing nothing (28; core.17).

#### Scenario: One bad signal of three

- **WHEN** a reading holds three signals and the second lacks who asserted it
- **THEN** the reading is refused naming the second signal and `asserted_by`, and no signal is written

### Requirement: A signal's excerpt stands verbatim in its capture's raw material

A reader's signal whose position holds SHALL be taken only when its excerpt is one unbroken run of the text of the file its position names, beginning on the line it names, `\r\n` evened to `\n` in both; otherwise the reading SHALL be refused naming the signal and `excerpt` (26; record 0010; core.16). No whitespace or letter's case SHALL be evened, and the excerpt SHALL be written as the reader handed it. The own signal's excerpt is the own excerpt as cut and is not looked for in raw material.

#### Scenario: A paraphrase

- **WHEN** a reading's signal has an excerpt whose words are close to the transcript's second line but not its own, at `transcript.txt:2`
- **THEN** the reading is refused, naming that signal and `excerpt`

#### Scenario: Verbatim across lines

- **WHEN** a signal's excerpt is the second and third lines of a raw transcript, as they stand there, at `transcript.txt:2`
- **THEN** it is taken

#### Scenario: Words from within a line

- **WHEN** a signal's excerpt is the words after the speaker's name on the transcript's second line, at `transcript.txt:2`
- **THEN** it is taken

#### Scenario: Line endings evened

- **WHEN** a raw transcript ends its lines with `\r\n`, and a signal's excerpt is its second and third lines ended with `\n`, at `transcript.txt:2`
- **THEN** it is taken, and its signal is written with the excerpt's `\n` line endings, as the reader handed it

#### Scenario: An excerpt on another line

- **WHEN** a signal's excerpt is the transcript's third line, at `transcript.txt:2`
- **THEN** the reading is refused, naming that signal and `excerpt`

#### Scenario: An excerpt in another file

- **WHEN** a signal's excerpt stands in `transcript.txt` alone, and its position names `notes.md:1`, which the writer hands in too
- **THEN** the reading is refused, naming that signal and `excerpt`

#### Scenario: An excerpt across two files

- **WHEN** a signal's excerpt is the last line of `notes.md` followed by the first line of `transcript.txt`, at `notes.md`'s last line
- **THEN** the reading is refused, naming that signal and `excerpt`

#### Scenario: Whitespace and case kept

- **WHEN** a signal's excerpt is the transcript's second line with two spaces where it holds one, or with a capital where it holds none, at `transcript.txt:2`
- **THEN** the reading is refused, naming that signal and `excerpt`

### Requirement: A signal has at most one standing move

A move for a signal with no standing move SHALL stand once written. A move for a signal that has a standing move, and that is not a replacement, SHALL be refused naming the standing move (29; I6; core.18). A move for a signal the inbox does not hold SHALL be refused.

#### Scenario: Two moves within a second

- **WHEN** a drop and a join for one signal are each formed on one tip, the drop lands, and the join is formed again on the new tip
- **THEN** the join is refused, naming the standing drop, its maker and when (S6)

#### Scenario: A move for no signal

- **WHEN** a move names `release/x#4` and the capture has three signals
- **THEN** it is refused, naming `release/x#4`

### Requirement: Only a replacement changes a standing move

A replacement SHALL name who made it and the move it replaces, by that move's number among its signal's moves in `moves.rec`, counting from 1, and SHALL be taken only when that move is the one standing (29; C.2). It is appended; the move it replaces stays as it was (41).

#### Scenario: A drop replaced by a join

- **WHEN** the operator replaces the standing drop of `release/x#1`, its first move, with a join
- **THEN** `moves.rec` gains the join with `replaces: 1` and the operator as `by`, the drop stays as written, and the join stands

#### Scenario: Replacing a move that no longer stands

- **WHEN** a replacement names move 1 of a signal whose move 2 now stands
- **THEN** it is refused, naming move 2 as the one standing

### Requirement: A move is one of six, with its consequence

A move SHALL be drop with its reason, answered with the claim or record that settled it, challenge with the claim it weighs against, join with the item it makes or grows, attach with the sent item or the thing in progress it adds to, or route with the chore or ask it offers, and SHALL name who made it and when (30, 31). Any other word, or a missing consequence, SHALL be refused naming it.

#### Scenario: A seventh word

- **WHEN** a move's word is `promote`
- **THEN** it is refused, naming the word

#### Scenario: A drop without a reason

- **WHEN** a drop names no reason
- **THEN** it is refused, naming the missing consequence

#### Scenario: A join that makes an item

- **WHEN** a join names `shim-timeout`, which no item has had
- **THEN** the move stands and the item `shim-timeout` is made, proposed, by that join, named by the move's maker at the move's time

#### Scenario: An attach to an item not sent

- **WHEN** an attach names an item that has no send, and the caller does not say it is in progress
- **THEN** it is refused, naming the item as not sent

#### Scenario: A join to a sent item

- **WHEN** a join names an item that has been sent
- **THEN** it is refused, naming the item as sent, for which an attach is the move

### Requirement: An attach adds to what the caller says is in progress

A new attach SHALL stand where its target is a sent item of the inbox, or a name the caller says exists and is in progress, whether or not an item of the inbox has it, and SHALL make no item. Any other new attach SHALL be refused, naming its target and that the caller does not say it is in progress, in a write formed elsewhere too. A new join onto a name in progress SHALL be refused, for which an attach is the move.

#### Scenario: A target in progress

- **WHEN** the caller says `one-page` is in progress, no item of the inbox is `one-page`, and an attach names it
- **THEN** the move stands, and the write adds it to `moves.rec` and no other file

#### Scenario: A target that is done or that nobody knows

- **WHEN** an attach names `one-page`, no item of the inbox is `one-page`, and the caller does not say it is in progress
- **THEN** it is refused, naming `one-page` and the caller's missing word

#### Scenario: An item in progress before any send

- **WHEN** the inbox holds the item `one-page` with no send, and the caller says it is in progress
- **THEN** an attach onto it stands, and a join onto it is refused

#### Scenario: A batch that holds an attach

- **WHEN** a batch with an attach onto `one-page` is formed, checked and laid, the caller saying `one-page` is in progress
- **THEN** its moves stand, and without that word the batch is refused whole, naming the attach's signal

### Requirement: An attach stands whatever becomes of its target

An attach a tip holds SHALL read and stand whether or not its target is still in progress, and no record SHALL hold the caller's word that it was.

#### Scenario: A target done since

- **WHEN** a tip holds an attach onto `one-page`, and the caller no longer says it is in progress
- **THEN** the inbox reads, the attach stands, and a replacement naming its number takes its signal out

### Requirement: A move keeps the note given with it

A move given a reason or note SHALL keep it as its `note`, as given, in its `weir-move/1` record, and a drop given no note of its own SHALL carry its reason as its note, so a drop's reason is its consequence and its note at once (39; C.2). A note SHALL never stand for a missing consequence. A move record with no `note` SHALL read as a move with none.

#### Scenario: A challenge with a note

- **WHEN** a challenge of `release/x#1` names its claim and the note `the pin was chosen for the shim`
- **THEN** its record holds that `note` as given, and reads back with it

#### Scenario: A drop's reason is its note

- **WHEN** a drop of `release/x#2` gives the reason `fixed by the tile cache` and no note
- **THEN** its record holds that reason as its `target` and again as its `note`

#### Scenario: A note is not a consequence

- **WHEN** an answered move names no claim or record but gives a note
- **THEN** it is refused, naming the missing consequence

### Requirement: A batch's moves do not stand while it is proposed

A proposed batch SHALL be written whole to `inbox/moves/batches/<batch>.rec` under a name no batch of the inbox has had and holding no `/`, with who proposed it and when, and each move naming the batch; while proposed its moves SHALL NOT stand and its signals stay unmoved (31, 32; core.19).

#### Scenario: A proposed batch

- **WHEN** curation proposes batch `2026-10-25-a` of four moves on unmoved signals
- **THEN** the write adds the batch's file alone, and each of the four signals still has no standing move

#### Scenario: A batch name used before

- **WHEN** a batch is proposed under a name the inbox has had
- **THEN** it is refused, naming the batch

### Requirement: A batch is taken whole or refused whole

Proposing a batch SHALL refuse it whole, naming each move that could not be taken, when any move is invalid or two name one signal. Standing a batch SHALL append its moves to `moves.rec` and its decision to its file in one write, checked at that tip, or refuse it whole naming each move that can no longer be taken (32; core.19).

#### Scenario: A batch stands

- **WHEN** the operator accepts a proposed batch of four moves whose signals are still unmoved
- **THEN** one write appends the four moves to `moves.rec`, each naming the batch, and the batch's decision, `stands: yes` with who accepted it and when; the four moves now stand

#### Scenario: One signal moved meanwhile

- **WHEN** a batch is accepted after one of its signals was moved directly
- **THEN** the batch is refused whole, naming that move and the move that stands, and none of its moves stand

#### Scenario: A batch refused by the operator

- **WHEN** the operator refuses a proposed batch
- **THEN** its file gains `stands: no` with who and when, and none of its moves ever stand

#### Scenario: A batch decided twice

- **WHEN** a batch that already stands is accepted again
- **THEN** it is refused, naming the batch's decision

### Requirement: An unmoved signal is never discarded

No operation SHALL delete or omit a signal, however old, and every unmoved signal SHALL be listed with its age read from its capture's event time (33; core.8, core.19).

#### Scenario: An old unmoved signal

- **WHEN** a signal whose capture's event time is two years before now has no standing move
- **THEN** it is listed among the unmoved signals with that event time, and no operation removes it

### Requirement: A reader's signal names its excerpt's file and line

A reader's signal SHALL be taken only when its position names, as `<path>:<line>`, one of the raw files the writer hands in for that capture; otherwise the reading SHALL be refused naming the signal and `position`, and its excerpt is not looked for (26; record 0010; core.16). `<path>` SHALL be everything before the position's last `:`, not empty, and equal byte for byte to the path a raw file is handed in under; `<line>` SHALL be a whole number of at least 1 with no sign or leading zero.

#### Scenario: A position naming no file and line

- **WHEN** a signal's position is `the transcript`, or `transcript.txt`, or `:2`
- **THEN** the reading is refused, naming that signal and `position`

#### Scenario: A line spelled otherwise

- **WHEN** a signal's position is `transcript.txt:0`, `transcript.txt:02`, `transcript.txt:+2` or `transcript.txt:2a`
- **THEN** the reading is refused, naming that signal and `position`

#### Scenario: A position naming a file not handed in

- **WHEN** a signal's position is `minutes.txt:1`, and the writer hands in `transcript.txt` alone
- **THEN** the reading is refused, naming that signal and `position`

#### Scenario: A capture with nothing banked

- **WHEN** a reading of one signal is written for a capture, and the writer hands in no raw file
- **THEN** the reading is refused, naming that signal and `position`, and a reading of none is taken for that capture

#### Scenario: A path holding a colon

- **WHEN** the writer hands in the transcript as `meeting:12/transcript.txt`, and a signal's excerpt is its second line, at `meeting:12/transcript.txt:2`
- **THEN** it is taken

### Requirement: A position's line is counted in its evened file

A reader's signal SHALL be taken only when the `<line>` its position names is a line of the file it names, the file's lines counted from 1 after every `\r\n` is evened to `\n`, a last line with no line ending among them; otherwise the reading SHALL be refused naming the signal and `position`, and its excerpt is not looked for (26; record 0010; core.16).

#### Scenario: A line past the file's end

- **WHEN** a signal's position is `transcript.txt:4`, and the transcript has three lines, each ended by `\n`
- **THEN** the reading is refused, naming that signal and `position`

#### Scenario: A last line with no line ending

- **WHEN** a raw file holds `first\nsecond`, and a signal's excerpt is `second`, at that file's line 2
- **THEN** it is taken

### Requirement: An own signal a rule made is its capture's title

An own signal with no nature SHALL be taken, with a rule's move or with none, only as `<key>#1` with its excerpt and assertion its capture's title, or its key where it has none, asserted by its capture's source, at `title`, with no subjects, argument or cut; any other SHALL be refused naming the field. Its excerpt stands in its capture's offer and SHALL NOT be looked for in raw material (26, 127; core.16; a-releases-work-runs-in-each-repository-that-takes-it).

#### Scenario: A rule's signal whose excerpt is not the title

- **WHEN** a take gives the inbox a capture titled `Daily stand-up` with an own signal of no nature whose excerpt is `Weekly stand-up`, and a rule's drop
- **THEN** it is refused, naming `excerpt`, and nothing is written

#### Scenario: A signal of no nature with no rule's move

- **WHEN** a take gives the inbox a capture titled `Daily stand-up`, not unread, with an own signal of no nature whose excerpt is `Daily stand-up`, and no rule's move
- **THEN** it is taken: the signal `<key>#1` is written with no nature and stands with no move, and the capture is not unread

### Requirement: A rule's move stands once written, in no batch

A rule's move SHALL be a join or a drop of its capture's own signal, by `rule:<name>`, at the capture's taken-at time, in no batch, and SHALL stand once written; a drop's reason SHALL be its target and its note. A rule's move with no own signal SHALL be refused naming `signal` (29 to 32, 128; core.18, core.19, core.60).

#### Scenario: A rule's move names its rule

- **WHEN** `point-releases`' join of `release/x/1.2.1#1` is written
- **THEN** its record names `by: rule:point-releases` and the capture's taken-at time, holds no `batch`, and it is the signal's standing move

#### Scenario: A rule's move with no signal

- **WHEN** the capture crate hands over a capture with no own signal and a rule's drop
- **THEN** it is refused, naming `signal`, and nothing is written

### Requirement: The inbox keeps no rule's wait

The inbox SHALL refuse a capture that a take gives it with a rule's wait, naming `wait`, and a capture that answers a wait, naming `wait_signal`, since each tool's own store keeps a rule's wait. It SHALL refuse a rule's move of any signal but the capture's own `<key>#1`, naming `signal`. Nothing SHALL be written for a capture it refuses (a-rules-soak-waits-as-a-row-in-millpond).

#### Scenario: A capture given with a rule's wait
- **WHEN** a take gives the inbox a release's capture, its own signal and `after-production`'s wait on `<key>#1` until `2026-12-17T09:00:00Z`
- **THEN** it is refused naming `wait`, and nothing is written

#### Scenario: A capture that answers a wait
- **WHEN** a take gives the inbox a capture whose record names `wait_signal: release/x/1.4.1#1`, with no signal, and `after-production`'s join of `release/x/1.4.1#1`
- **THEN** it is refused naming `wait_signal`, and nothing is written

#### Scenario: A rule's move of another capture's signal
- **WHEN** a take gives the inbox a release's capture, its own signal and a rule's drop of `release/y/2.0.0#1`
- **THEN** it is refused naming `signal`, and nothing is written
