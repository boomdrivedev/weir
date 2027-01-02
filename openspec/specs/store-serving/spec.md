# store-serving Specification

## Purpose
How a tool's resident serves its open stores to the other programs of its user on its host, on its own Unix socket: a store's events after a number, a subscription to each new event, and the commit of events that it checks.

## Requirements

### Requirement: A resident serves its open stores by their ids

weir SHALL serve each open store that a tool gives it to a caller on the resident's Unix socket. Each ask and each line of an answer SHALL be one JSON object on one line. An ask SHALL name its call as `op`, one of `after`, `subscribe` and `commit`, and its store by its id as `store`. An ask for a store that is not served, or that is shut, SHALL be refused with the code `unserved`, naming the store. A connection SHALL take one ask after another.

#### Scenario: Two stores on one socket
- **WHEN** a resident serves `notes_local` with one event and `files_local` with two, and a caller asks on one connection for the events after 0 of each
- **THEN** it gets the one event of `notes_local`, and then the two of `files_local`

#### Scenario: A store that is not served
- **WHEN** a caller asks for the events of `other_local`, which the resident does not serve
- **THEN** it is refused with the code `unserved`, naming `other_local`, and its next ask on the connection is answered

#### Scenario: A store shut and opened again
- **WHEN** a resident shuts `notes_local`, a caller asks for its events, and the resident then opens it again and serves it
- **THEN** the first ask is refused with the code `unserved`, and the same ask after the new opening gets the store's events

### Requirement: An ask that does not read does nothing

weir SHALL refuse an ask that is not in its form with the code `unread`, saying what does not read. That holds for a missing field, a field of the wrong shape and a field that the ask does not name. A line that is no JSON object, or is longer than 16 MiB, SHALL be refused so too, and SHALL end its connection.

#### Scenario: Asks out of their form
- **WHEN** a caller sends an `after` with no `after`, an `after` of `-1`, a `subscribe` with no `store`, and a `commit` with no event, with both `event` and `events`, and with `events` empty
- **THEN** each is refused with the code `unread`, and the store holds no new event

#### Scenario: A field misspelled
- **WHEN** a caller commits an event with `lats` in place of `last`
- **THEN** the ask is refused with the code `unread`, naming `lats`, and the store holds no new event

#### Scenario: A line that is no object
- **WHEN** a caller sends the line `not json`, or a line longer than 16 MiB
- **THEN** it is refused with the code `unread`, and the connection ends

### Requirement: A connection begins with a hello

A caller's first line SHALL be `{"hello": "<client>/<version>"}`. weir SHALL answer it with the resident's version, revision and build as its tool gives them, the version of the tool's protocol as `protocol`, the version of the three asks as `stores`, and the resident's process id. A first line that is not a hello SHALL be refused with the code `unread` and end the connection. A connection that sends no hello within 60 seconds SHALL end.

#### Scenario: A hello and its answer
- **WHEN** a caller sends `{"hello": "notes/1.2.0"}` to the resident of a tool of version `1.3.0` whose protocol is 4
- **THEN** the answer holds the version `1.3.0`, the tool's revision and build, `protocol` 4, `stores` 1 and the resident's process id

#### Scenario: An ask before the hello
- **WHEN** a caller's first line is an ask for the events of `notes_local`
- **THEN** it is refused with the code `unread`, and the connection ends

#### Scenario: No hello
- **WHEN** a caller connects and sends nothing for 60 seconds
- **THEN** the connection ends

### Requirement: Only a process of the resident's own user is answered

weir SHALL read the user of each connection's process from the operating system, and SHALL end a connection of any other user, or of a user that it cannot read, before it reads or writes a line. A socket that weir makes SHALL let its owner alone read and write it.

#### Scenario: A process of the resident's user
- **WHEN** a process of the resident's user connects and sends its hello
- **THEN** it is answered

#### Scenario: A process of another user
- **WHEN** a process connects whose user is not the resident's
- **THEN** the connection ends with no line

#### Scenario: The socket's mode
- **WHEN** weir makes a resident's socket
- **THEN** the socket's file has the mode 0600

### Requirement: A resident takes its socket only where none answers on it

weir SHALL make a resident's socket at the path that its tool gives. Where a socket is there that no process answers on, weir SHALL put the new one in its place. Where a process answers on it, or the path holds anything but a socket, weir SHALL refuse, naming the path, and change nothing there. weir SHALL also serve on a listening socket that the tool gives, as a service manager hands one over.

#### Scenario: A socket that an ended resident left
- **WHEN** the path holds a socket that no process answers on, and a resident starts
- **THEN** a caller at the path reaches the new resident

#### Scenario: A resident that still answers
- **WHEN** a resident answers at the path, and a second one starts there
- **THEN** the second is refused, naming the path, and a caller at the path still reaches the first

#### Scenario: A file in the socket's place
- **WHEN** the path holds a file with the text `kept`
- **THEN** weir refuses, naming the path, and the file still holds `kept`

#### Scenario: A listening socket that the tool gives
- **WHEN** a tool gives weir a socket that already listens
- **THEN** a caller of that socket is answered as on one that weir made

### Requirement: A tool answers its other asks on the same socket

weir SHALL pass each ask that has no `op` to the tool, with the caller's hello and its process id where the operating system gives it, and SHALL send what the tool answers. Where the tool gives no asks of its own, weir SHALL refuse such an ask with the code `unread`. A tool with a socket of its own SHALL be able to have weir answer one ask that has an `op` on a connection that it took, for the same users and in the same form.

#### Scenario: A tool's own ask
- **WHEN** a tool answers `{"ask": "status"}` with `{"document": "well"}`, and a caller sends that ask and then asks for the events of `notes_local`
- **THEN** it gets `{"document": "well"}` and then the events

#### Scenario: A tool with no asks of its own
- **WHEN** a caller sends `{"ask": "status"}` to a resident whose tool gives no asks
- **THEN** it is refused with the code `unread`, and its next ask is answered

#### Scenario: A tool's own socket
- **WHEN** a tool takes a connection on a socket of its own, reads a line that asks for the events of `notes_local`, and has weir answer it
- **THEN** the caller gets the same lines as on a socket that weir serves

### Requirement: A caller reads a store's events after a number

An `after` ask SHALL be answered with each event of the store's log after the number that it names, in the log's order, one line each, however long the log is. Each line SHALL give the event's number, its parent's, its name, its arguments, and the client and the session that wrote it. The answer SHALL end with one line of the store's last number and its settled number.

#### Scenario: The events after a number
- **WHEN** `notes_local` holds three events, and a caller asks for the events after 1
- **THEN** it gets the events 2 and 3, with the parents 1 and 2, each with its name and its arguments, and then a line with the last number 3

#### Scenario: A long log
- **WHEN** `notes_local` holds 250 events, and a caller asks for the events after 0
- **THEN** it gets all 250 in their order, and then the line with the last number 250

#### Scenario: No event after the number
- **WHEN** `notes_local` holds three events, and a caller asks for the events after 3
- **THEN** it gets only the line with the last number 3

### Requirement: A number past the store's last event is refused

weir SHALL refuse an `after` or a `subscribe` that names a number past the store's last event with the code `past_end`, giving the last number, since no event of this store gave the caller that number.

#### Scenario: A position from another history
- **WHEN** `notes_local` holds three events, and a caller asks for the events after 7, and then subscribes after 7
- **THEN** each is refused with the code `past_end` and the last number 3

### Requirement: Each answer gives the number up to which numbers are final

The settled number of a store SHALL be the number of its last event whose number can no longer change: the last event for a store with no backend, and the last event that the store's object holds and this host has taken for a store that syncs. An event of the host that waits to go to the object SHALL lie after it.

#### Scenario: A store with no backend
- **WHEN** `notes_local`, which has no backend, holds three events, and a caller asks for the events after 0
- **THEN** the answer's last number and its settled number are both 3

#### Scenario: An event that waits to go
- **WHEN** a store holds two events that its object took and one that waits to go, and a caller asks for the events after 0
- **THEN** the answer's last number is 3 and its settled number is 2

### Requirement: A caller's position is a settled number that the caller keeps

weir SHALL answer each `after` from the number that it names, and SHALL keep no caller's position. A caller that must miss no event and count none twice keeps as its position the settled number of an answer, never a later one, whose event can still take another number, once it has acted on the events up to it (`a-reader-keeps-its-own-position`).

#### Scenario: Another host's event comes while the caller is away
- **WHEN** a store holds two settled events and one of this host that waits to go, a caller keeps the settled number 2 of an answer and goes, and the store's object then brings another host's event as 3
- **THEN** the caller's next ask for the events after 2 gives the other host's event as 3 and its own host's event as 4

#### Scenario: One number asked twice
- **WHEN** `notes_local` holds three events, and a caller asks twice for the events after 1
- **THEN** each answer gives the events 2 and 3

### Requirement: A subscriber gets each event as it enters the store

A `subscribe` ask SHALL be answered with the events after the number that it names as `after`, or with none where it names none, then a line of the last and the settled number, and then, until the connection ends, each event as it enters the store on this host, in the log's order and none left out: one that a caller commits, one that the resident commits, and one that the cloud brings. After each group of events, and where the settled number moves, a line SHALL give both numbers.

#### Scenario: Each way that an event enters
- **WHEN** a caller subscribes to a store that syncs, another caller commits an event, the resident commits one, and the store's object then brings one that another host wrote
- **THEN** the subscriber gets the three events in the log's order

#### Scenario: A subscription from a number
- **WHEN** `notes_local` holds three events, a caller subscribes after 1, and a fourth event is then committed
- **THEN** it gets the events 2 and 3, the line with the last number 3, and then the event 4

#### Scenario: A subscription that names no number
- **WHEN** `notes_local` holds three events, a caller subscribes with no number, and a fourth event is then committed
- **THEN** it gets the line with the last number 3 first, and then the event 4

#### Scenario: Waiting events that the object takes
- **WHEN** a subscriber holds an event that waits to go, and the store's object takes it
- **THEN** the subscriber gets a line whose settled number is the event's, and does not get the event again

#### Scenario: Two subscribers
- **WHEN** two callers subscribe to `notes_local`, and 150 events are committed
- **THEN** each gets all 150 once, in their order

### Requirement: A subscriber learns which events were numbered again

Where the cloud's events take numbers that events waiting on this host had, weir SHALL send each subscriber that got such an event a line `renumbered`, with the number up to which what it got still holds, and then each event after that number as the log now holds it. An `after` answer SHALL do the same where that happens while it is sent.

#### Scenario: An event of another host at a waiting event's number
- **WHEN** a store holds three settled events and one that waits as 4, a subscriber has got it, and the object then brings another host's event as 4
- **THEN** the subscriber gets `renumbered` with 3, then the other host's event as 4, and then its own host's event as 5

### Requirement: A caller's commit is checked as the cloud checks a push

A `commit` ask SHALL give one event as `event`, or several that stand together as `events`, each its name and its arguments. weir SHALL check each as it checks a tool's own commit (commit-checks), in their order, before the store takes any. At the first that fails, it SHALL refuse them all with the code `unfit`, the event's place counted from 1, its name and the reason.

#### Scenario: The second of two does not fit
- **WHEN** a caller commits two events to `notes_local`, and the second's `id` fails its pattern
- **THEN** it is refused with the code `unfit`, the place 2, the event's name and the failure at `/id`, and the store holds neither event

#### Scenario: A property that the version lacks
- **WHEN** a caller commits an event with a property `mood` that its version lacks
- **THEN** it is refused with the code `unfit`, and the store holds no new event

#### Scenario: An event made by another
- **WHEN** a store syncs as one host, and a caller commits an event whose maker's field names another
- **THEN** it is refused with the code `unfit`, naming the field

### Requirement: A caller's events are written together or not at all

weir SHALL write the events of one `commit` as one, one after another in the log with no other event between them, and SHALL answer their numbers, in their order, only once the store's leader holds them on disk. A refused commit SHALL write none of them.

#### Scenario: Events and their numbers
- **WHEN** `notes_local` holds three events, and a caller commits two
- **THEN** it is answered the numbers 4 and 5, and the store holds the two at those numbers after it is shut and opened again

#### Scenario: Many events while others are written
- **WHEN** a caller commits 25 events in one ask while other callers commit events of their own
- **THEN** its 25 numbers follow one another, and the log holds its events at them

### Requirement: An event that the store's tables refuse stops nothing

Where an event of a caller's commit passes its checks and the tool's own tables cannot take it, weir SHALL refuse the commit with the code `untaken`, the event's place and its name, before the store's leader takes any event of it. The store SHALL go on as before.

#### Scenario: An event that breaks a table
- **WHEN** a caller commits an event that writes a note whose id the table already holds, in a store whose table refuses a second one, and then commits one that the table takes
- **THEN** the first is refused with the code `untaken`, and the second is written

### Requirement: A commit at the last event writes nothing where the store moved

A `commit` ask can name as `last` the number of the last event that its caller read. weir SHALL then write the events only where that is still the store's last event at the moment when they are written. Otherwise it SHALL refuse the commit with the code `moved` and the store's last number, and write none.

#### Scenario: The store has not moved
- **WHEN** `notes_local` holds three events, and a caller commits one with `last` 3
- **THEN** it is written as 4

#### Scenario: Another caller came first
- **WHEN** `notes_local` holds three events, two callers have read 3, and each commits one event with `last` 3
- **THEN** one is written as 4, and the other is refused with the code `moved` and the last number 4

#### Scenario: The cloud's event comes as the commit is made
- **WHEN** a caller commits an event with `last` 3, and the store's leader takes the object's event 4 after weir has checked the commit and before it writes it
- **THEN** the commit is refused with the code `moved` and the last number 4, and the caller's event is never written

#### Scenario: An empty store
- **WHEN** a caller commits an event with `last` 0 to a store that holds none
- **THEN** it is written as 1

### Requirement: A commit that names no last event is written after what came

Where a `commit` ask names no `last`, weir SHALL write its events after the store's last event, whatever came since the caller read it.

#### Scenario: The cloud's event comes as the commit is made
- **WHEN** a caller commits an event with no `last` to a store of three events, and the store's leader takes the object's event 4 before weir writes it
- **THEN** the caller's event is written as 5

#### Scenario: Any commits at once
- **WHEN** any number of callers commit any number of events each at once, with no `last`
- **THEN** every event is in the log once, each caller's in its order, and the log's numbers follow one another

### Requirement: A caller's commit and the tool's own take turns

The commits of callers and of the tool to one store SHALL take turns. Each SHALL return only once the store's leader holds its own events on disk. A tool that reads its tables after a caller's commit is answered SHALL find the commit's events there.

#### Scenario: The tool commits right after a caller
- **WHEN** a caller commits an event, the tool commits another at once, and the store is shut and opened again
- **THEN** the store holds both, the caller's first

#### Scenario: The tool reads a caller's event
- **WHEN** a caller's commit of a note is answered, and the tool then reads its table of notes
- **THEN** the note is there

### Requirement: A commit is answered within 30 seconds

weir SHALL answer each `commit` within 30 seconds, its wait for its turn counted. Where it has given the leader no event by then, it SHALL refuse the commit with the code `busy`, and none of it is ever written. Where the leader has the events and has not said that it holds them, it SHALL refuse it with the code `unheld`, saying that they may still be written. Where the store's leader has stopped, it SHALL refuse it with the code `stopped`.

#### Scenario: A leader that does not write
- **WHEN** a store's leader takes no local event for 30 seconds, and a caller commits one, and a second caller one after it
- **THEN** the first is refused with the code `unheld`, and the second with the code `busy`, and once the leader goes on, the store holds the first's event and not the second's

#### Scenario: A stopped leader
- **WHEN** a store's leader has stopped, and a caller commits an event
- **THEN** it is refused with the code `stopped`, naming the store

### Requirement: A store that closed by itself serves no ask

Once LiveStore has shut a served store by itself (resident-ends), weir SHALL refuse each ask for it, a read among them, with the code `stopped`, naming the store. It SHALL refuse the rest of a subscription to it so too.

#### Scenario: A read of a closed store
- **WHEN** a caller subscribes to `notes_local`, the store closes by itself, and the caller then asks for its events after 0
- **THEN** the subscription and the ask are both refused with the code `stopped`, and the connection stays open

### Requirement: A store that cannot answer says so

A `commit` to a store whose restored history was refused (restored-histories) SHALL be refused with the code `restore`, and write nothing, while its events stay readable. An ask whose store's log cannot be read SHALL be refused with the code `unreadable`. A connection SHALL take its next ask after either.

#### Scenario: A commit to a refused restore
- **WHEN** a store's history was refused at its opening, and a caller commits an event and then asks for the events after 0
- **THEN** the commit is refused with the code `restore`, and the events are answered

#### Scenario: A log that does not read
- **WHEN** a store's log has lost its table of events, and a caller asks for the events after 0
- **THEN** it is refused with the code `unreadable`, naming the store, and an ask for another store on the connection is answered

### Requirement: A caller that does not read holds nothing up

weir SHALL wait at most 60 seconds for a caller to take each line, and SHALL then end the connection. It SHALL queue no event in memory for a subscriber that is behind, and no caller's connection SHALL hold up another's or the store.

#### Scenario: A subscriber that stops reading
- **WHEN** a subscriber takes no line while events are committed
- **THEN** other callers' asks and commits are answered, and the subscriber's connection ends 60 seconds after the line that it did not take

### Requirement: A resident's stop ends each connection

Where the resident stops, weir SHALL take no new connection, SHALL give a commit that is being written at most 5 seconds to end and answer it, and SHALL then end each connection. Where a served store shuts while a caller subscribes to it, weir SHALL refuse the rest of the subscription with the code `unserved`.

#### Scenario: A stop with a subscriber
- **WHEN** a caller subscribes to `notes_local`, and the resident stops its tasks
- **THEN** the subscriber's connection ends, and no task of the resident is left

#### Scenario: A stop as a commit is written
- **WHEN** the resident stops while the leader writes a caller's commit
- **THEN** the caller is answered the commit's numbers, and then its connection ends

#### Scenario: A store that shuts under a subscriber
- **WHEN** a caller subscribes to `notes_local`, and the resident shuts that store alone
- **THEN** the subscriber gets a refusal with the code `unserved`, naming `notes_local`, the store's locks are free, and its next ask on the connection is answered

### Requirement: A refusal holds no argument's value

Each refusal SHALL give its code as `code` and its reason in words as `why`. No refusal SHALL hold any part of an argument's value, since a value may hold a token.

#### Scenario: A token in a refused event
- **WHEN** a caller's commit is refused as `unfit`, as `untaken` and as `moved`, each with an event whose text holds `bds1.secret`
- **THEN** no line of an answer holds `secret`
