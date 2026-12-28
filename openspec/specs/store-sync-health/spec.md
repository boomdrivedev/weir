# store-sync-health Specification

## Purpose
What an open store of a tool answers of its sync with the cloud when its tool asks: whether it is connected, how many of its events wait to go, whether its copy has caught up with its object, with the object's head and the copy's, its sync's last error and when it happened, and the refusal that stopped its token asks; and the wait of a tool whose read needs the store's source, for its copy to catch up within the bound that the tool names.

## Requirements

### Requirement: An open store answers its sync health

An open store with the cloud as its backend SHALL answer its sync health whenever its tool asks, at once and with no call to the network: whether it is connected, the count of its events that wait to go, its sync's last error with when it happened, the refusal that stopped its token asks, the cloud's refusal of its push, and the cloud's refusal of what its host says of itself. Each part SHALL be the one at the moment of the ask.

#### Scenario: A store whose backend takes each event
- **WHEN** a store syncs with a backend that is connected and takes each push, and its tool commits a note and asks for the health once the backend holds the note
- **THEN** the health says connected, no event waits, no last error, no token refusal and no push refusal

### Requirement: A store's health says whether it is connected

A store's health SHALL say that it is connected while its sync's socket to the cloud is open, and not connected at all other times, as LiveStore's client reports its connection.

#### Scenario: A backend that falls and comes back
- **WHEN** the backend of a connected store goes down, and later comes up again
- **THEN** the health says not connected while the backend is down, and connected once it is up

### Requirement: A store's health counts the events that wait to go

A store's health SHALL count the events that its leader holds on the host and that the cloud has not yet confirmed.

#### Scenario: Two notes the backend does not take
- **WHEN** a store's backend fails each push, and its tool commits two notes
- **THEN** the health counts 2 events that wait, and once the backend takes pushes again and holds both notes, it counts 0

### Requirement: A store's health keeps its sync's last error

A store's health SHALL keep the last failure of its sync, of a token ask, a connection, a push or a pull, with its words and the time it happened. A later failure SHALL replace it, and nothing else SHALL clear it while the store is open. A server's answer that it is ahead SHALL NOT be a failure.

#### Scenario: A push that fails
- **WHEN** a store's backend fails each push with an error, and its tool commits a note
- **THEN** the health's last error holds the push's error, at a time no earlier than the store's opening

#### Scenario: A pull that fails
- **WHEN** a store's backend fails its next pull with an error
- **THEN** the health's last error holds the pull's error

#### Scenario: A server that is ahead
- **WHEN** a store's backend answers the store's first push that the server is ahead, then holds an event of another client, and then takes the pushes that follow
- **THEN** the health has no last error, and no event waits once the backend holds the store's note

#### Scenario: A failure that the sync gets past
- **WHEN** a store's push fails once and the backend then takes each push
- **THEN** the health is connected with no event waiting, and its last error still holds the push's error

### Requirement: A store's health names its token refusal

Where the cloud refused the ask for a store's sync token, and the store's sync keeps that refusal and asks for no token, the store's health SHALL name that refusal. The sync's first ask an hour or more after the refusal SHALL drop it from the health, and a refusal of that ask SHALL take its place. A token ask that fails in any other way SHALL be the last error alone, with no refusal.

#### Scenario: A cloud that refuses the host's key
- **WHEN** the token source refuses the ask for a store's token, naming the refusal `key`
- **THEN** the health's token refusal names the store and `key`, its last error names `key`, and it says not connected

#### Scenario: A token ask that reaches no cloud
- **WHEN** the token source fails each ask for a store's token as one that reached no cloud
- **THEN** the health has no token refusal, and its last error names that failure

#### Scenario: A refusal an hour old
- **WHEN** the token source refuses the first ask for the token of `notes_<drive>` 401 with `key` and gives a token for each later ask, and the sync opens a connection at the refusal, a second an hour less a second after it, and a third an hour after it
- **THEN** the health names the refusal after the first two connections; after the third it has no token refusal, and its last error still names `key`

### Requirement: A store's health names the cloud's refusal of its host's facts

A store's health SHALL name the cloud's refusal of what the host says of itself, at a connect or by a change: the check that refused it, the cloud's own words, and when the cloud first refused so. A connect or a call that the cloud takes, or a change of the facts, SHALL drop it. It SHALL NOT be a token refusal.

#### Scenario: Facts that name another host
- **WHEN** the cloud refuses each connect of a store with `host` and its words
- **THEN** the health names `host` with the same words and no token refusal, and once the tool gives facts that the cloud takes, it names no refusal

### Requirement: No part of a token is in a store's health

No part of a sync token, a statement or a key SHALL be in a store's health: not in its last error, its token refusal, nor its debug form.

#### Scenario: A token given, and its upgrade refused
- **WHEN** the token source gives the token `secret-token-1`, and the server refuses each upgrade with 401
- **THEN** the health's last error names the refused upgrade, and neither the health's parts nor its debug form hold `secret-token-1`

### Requirement: A store with no backend answers that it has none

A store with no backend SHALL answer that it has no backend, with no connection, no count, no last error, no token refusal and no push refusal.

#### Scenario: A store of the drive local
- **WHEN** a tool opens `notes_local`, commits a note and asks for the store's health
- **THEN** the store answers that it has no backend

### Requirement: A shut store answers that it is not connected

After a store's shut, its health SHALL say that it is not connected. Its count of events that wait, its last error, its token refusal and its push refusal SHALL stay as they were at its shut.

#### Scenario: A store shut with an event that waits
- **WHEN** a store's backend fails each push, its tool commits a note, and then the tool shuts the store and asks for its health
- **THEN** the health says not connected, counts 1 event that waits, and holds the push's error as its last error

#### Scenario: A store shut while its push is refused
- **WHEN** a store's backend refuses each push as the cloud's object does, with the words `v1.NoteWritten needs notes.write, which the caller does not hold`, its tool commits a note, and then the tool shuts the store and asks for its health
- **THEN** the health says not connected, counts 1 event that waits, and its push refusal still names `v1.NoteWritten` with those words

### Requirement: The health of a store that closed by itself says why

Where LiveStore shut a store by itself, the store SHALL answer its cause and when weir learned of it, whatever its backend, and the health of a store that syncs SHALL give the same words as its last error, in place of the one before.

#### Scenario: A synced store whose materializer fails
- **WHEN** a materializer of a store that syncs fails, and its tool asks for its health
- **THEN** the health says not connected, and its last error names the store, the cause and that it stays closed until the resident starts again

### Requirement: A store's health names the cloud's refusal of its push

Where the cloud's object refuses a push of a store, and its answer gives the cloud's words, which begin with the name of an event of the push, the store's health SHALL name that refusal: the event's name, the cloud's words as the reason, and the time on the store's clock at which the cloud first refused it. The refused push SHALL also be the health's last error.

#### Scenario: A push that the cloud refuses for a permission
- **WHEN** a store's backend refuses each push as the cloud's object does, with the words `v1.NoteWritten needs notes.write, which the caller does not hold`, and its tool commits a note
- **THEN** the health's push refusal names the event `v1.NoteWritten` with those words as its reason, at a time no earlier than the store's opening, the health counts 1 event that waits, and its last error holds the push's failure

### Requirement: A push refusal keeps the time of its first refusal

While each later refusal of a store's push names the same event and the same reason as the refusal that the health holds, the health SHALL keep that refusal with the time of the first. A refusal that names another event or another reason SHALL take its place, with the time at which it came.

#### Scenario: A push refused again for the same reason
- **WHEN** a store's backend refuses the push of a note twice as the cloud's object does, with the same words each time
- **THEN** after the second refusal, the health's push refusal has the time of the first

#### Scenario: A push refused for a new reason
- **WHEN** a store's backend refuses the push of a note with the words `v1.NoteWritten needs notes.write, which the caller does not hold`, and then refuses it with the words `v1.NoteWritten lists a file that R2 does not hold`
- **THEN** after the second refusal, the health's push refusal holds the second words, at a time later than the first refusal's

### Requirement: A push that goes through drops the push refusal

The first push of a store that the cloud's object takes after a refusal SHALL drop the push refusal from the health. No other failure, connection, pull or token ask SHALL drop it while the store is open.

#### Scenario: A refusal whose cause is fixed
- **WHEN** a store's backend refuses the first two pushes of a note as the cloud's object does, and then takes each push
- **THEN** once the backend holds the note, the health has no push refusal and no event waits, and its last error still holds the refused push's failure

#### Scenario: A failure after a refusal
- **WHEN** a store's backend refuses the first push of a note as the cloud's object does, and then fails the next push with an error that holds no words of the cloud
- **THEN** after the second push, the health still names the first refusal, and its last error holds the second push's error

### Requirement: Only the cloud's refusal is a push refusal

A push's failure SHALL be a push refusal only where it holds the cloud's words and they begin with the name of an event of the push. Each other failure of a push, such as one that reaches no object, the object's answer that it cannot check the push now, or words that name no event of the push, SHALL be the last error alone, with no push refusal.

#### Scenario: An object that cannot check the push now
- **WHEN** a store's backend fails each push as the cloud's object does, with the words `R2 did not answer the head of a file the push lists`, and its tool commits a note
- **THEN** the health has no push refusal, and its last error holds the push's failure

#### Scenario: Words that name an event of no push
- **WHEN** a store's backend refuses each push as the cloud's object does, with the words `v1.TaskMoved needs tasks.write, which the caller does not hold`, and its tool commits a note
- **THEN** the health has no push refusal, and its last error holds the push's failure

### Requirement: No argument of an event is in a push refusal

A store's push refusal SHALL hold the refused event's name and the cloud's words alone, and no value of the event's arguments: not in its event, its reason, nor the health's debug form.

#### Scenario: A refused note with a text of its own
- **WHEN** a store's tool commits a note whose text is `private-text-1`, and the backend refuses each push as the cloud's object does, with words that name the event and the reason
- **THEN** neither the push refusal's parts nor the health's debug form hold `private-text-1`

### Requirement: A store's health says whether its copy has caught up

A store's health SHALL give the object's head, as the object answered the sync's last pull when it began, and the copy's head: the number of the last of the object's events that LiveStore's own pull brought into the tables that the tool reads. It SHALL say that the copy has caught up once a pull has had the object's answer and the copy's head is at the object's head or past it, and not caught up at all other times, so a fresh copy that holds nothing yet is not caught up.

#### Scenario: A fresh copy of a store whose object holds events
- **WHEN** the store's object holds 3 notes of another client, and a fresh copy of the store opens while the object holds the copy's pull with no answer, and the object then answers it
- **THEN** while the pull waits, the health says not caught up, with no object's head and the copy's head 0, and the copy holds no note; once the copy's pull has taken the 3 notes, the health says caught up, with both heads 3, and the copy holds the 3 notes

### Requirement: The object's head is read from a pull's first answer

The object's head SHALL be the number of the last event of the sync's pull's first answer that says how many events remain after it, or the pull's cursor where that answer holds none, and that count. An answer that does not say how many remain SHALL give no head.

#### Scenario: A first answer however the object pages it
- **WHEN** a pull's cursor is at any event, the object holds any count of events after it, and its first answer to the pull holds any number of them and says how many remain, or does not say
- **THEN** the object's head that the answer gives is the cursor's number and that count, and an answer that does not say how many remain gives none

### Requirement: A store's health gives the words of a copy that is behind

Where a store's copy has not caught up, its health SHALL give words that name the store, the object's head or that no pull has had the object's answer, the copy's head or that it holds none of the object's events, that the store is not connected where it is not, and the sync's last error with its time where there is one. Where the copy has caught up, it SHALL give no words.

#### Scenario: The words of a copy that no pull has reached
- **WHEN** the health of `notes_d1` is not connected, says not caught up, has no object's head and the copy's head 0, and holds the last error `IsOfflineError: socket closed` at `2026-12-18T03:35:20Z`
- **THEN** its words are `the copy of the store notes_d1 has not caught up with its object: no pull of the sync has had the object's answer, and the copy holds none of its events; the store is not connected to its object; the sync's last error, at 2026-12-18T03:35:20Z: IsOfflineError: socket closed`

### Requirement: A store with no backend is caught up

A store with no backend is its own source, so its health SHALL say that its copy has caught up, and a wait for its copy SHALL answer at once that the store has no backend.

#### Scenario: A store of the drive local is caught up
- **WHEN** a tool opens `notes_local` and waits for its copy with a bound of zero
- **THEN** the store's health says that it has no backend and that its copy has caught up, and the wait answers at once that the store has no backend

### Requirement: A tool waits for its store's copy within its bound

A store SHALL give its tool one wait for its copy to catch up, within a bound that the tool names. The wait SHALL answer caught up, with the object's head and the copy's, once the copy has caught up, and not yet, with the store's health at the end of the wait, both heads among it, where the bound passes first or the store shuts first. The words of not yet SHALL be the health's words of a copy that has not caught up, and the bound. Opening a store SHALL NOT wait for the copy.

#### Scenario: A wait whose pull stalls
- **WHEN** the store's object holds 3 notes of another client, a fresh copy of the store opens, the object answers the copy's pull with its first note and the count of 2 that remain, and sends nothing more, the copy's leader takes the first note while LiveStore makes the copy's session, after it copies the leader's tables into the session and before it reads the leader's head, and the tool waits for the copy with a bound of 200 ms once the copy's head is 1
- **THEN** the wait answers not yet, with the bound of 200 ms, the object's head 3 and the copy's head 1, in the words `the copy of the store notes_<drive> has not caught up with its object: the object's head was event 3 when the sync connected, and the copy holds its events up to event 1, after a wait of 200 ms`, and the copy holds the first note

### Requirement: A ledger copy's health names the head that its take refused

Where a take of a ledger copy's head refuses the new head, the copy's health SHALL name the refusal: the new head's size and root, the last head's where the host took one, which root the copy's events do not produce, and the time on the store's clock of the refusal. A later take that refuses SHALL replace it, and the first take that takes a head SHALL drop it. No other take, failure or sync SHALL drop it while the store is open.

#### Scenario: A refused head in the health
- **WHEN** a ledger copy took the head at size 2, and its take refuses a head at size 4 over a ledger whose event 2 the fake cloud changed
- **THEN** the copy's health names the head refused at size 4 with its root, the head at size 2 with its root, and the root at size 4 that the copy's events do not produce, at a time no earlier than the copy's opening

#### Scenario: A head taken after a refusal
- **WHEN** a ledger copy's take refuses a head, and its next take takes a head that extends the last
- **THEN** the copy's health names no refused head

#### Scenario: A take that fails after a refusal
- **WHEN** a ledger copy's take refuses a head, and its next take fails, the fake cloud answering the key's address 404
- **THEN** the copy's health still names the refused head

### Requirement: A store's health names the proof that its restored history waits on

While a synced store's proof waits, its health SHALL name the proof, with the restored head and the ledger's head, and the store SHALL not be caught up. Its words of a copy that is behind SHALL say that the copy waits for the proof that the ledger's head extends its head, naming both heads. Once the proof holds, the health SHALL name no proof.

#### Scenario: A proof that waits in the health
- **WHEN** a copy of `notes_<drive>` restored at size 3 is opened with the object's head at size 5 as the ledger's head, and the fake cloud holds its answer to the proof's pull
- **THEN** the store's health names the proof that waits, with the restored head at size 3 and the ledger's head at size 5; it is not caught up, and its words of a copy that is behind name both heads

#### Scenario: A proof that holds leaves the health
- **WHEN** that proof then holds, and the copy takes the object's five events
- **THEN** the store's health names no proof, and the store is caught up

### Requirement: A store's health names the restore that its proof refused

Where a synced store's proof fails, its health SHALL keep the refusal for as long as the store is open: the restored head, the ledger's head, the root that the events give or the object's head, and the time on the store's clock of the refusal. The store SHALL not be caught up, and its words of a copy that is behind SHALL name the refusal. The heads are public, so the refusal SHALL hold no secret.

#### Scenario: A refused restore in the health
- **WHEN** the restore of a copy of `notes_<drive>` is refused as in "A restored copy that the object's events do not extend"
- **THEN** the store's health names the refusal, with the restored head at size 3, the ledger's head at size 5, the root that the events give at size 5, and a time no earlier than the store's opening; it is not caught up, and its words of a copy that is behind name the refusal

### Requirement: A tool waits until its store's events are settled

An open store SHALL give its tool a wait that returns once each event that the store held at the call has its place in the order of the store's object, whatever number it has by then. On a store with no backend it SHALL return at once. A later event with another name or other arguments SHALL NOT hold the wait. Where the store shuts first, the wait SHALL end, saying so.

#### Scenario: Events that the object has not taken
- **WHEN** the object does not answer the push of a store's event, a tool waits until its events are settled, and the object then takes the push
- **THEN** the wait returns only once the object has given the event back

#### Scenario: An event that gets a later number
- **WHEN** a tool waits for an event to settle, and the object orders another host's event before it
- **THEN** the wait returns once the event has its place at its later number

#### Scenario: An event that comes during the wait
- **WHEN** a tool waits for one event to settle and commits another, and the object takes the first alone
- **THEN** the wait returns

#### Scenario: A store with no backend settles at once
- **WHEN** a tool commits to `notes_local` and waits until its events are settled
- **THEN** the wait returns at once

#### Scenario: A store that shuts during the wait
- **WHEN** a tool waits for an event that the object does not take, and shuts the store
- **THEN** the wait ends, saying that the store is shut
