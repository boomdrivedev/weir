# store-sync-health Specification

## Purpose
What an open store of a tool answers of its sync with the cloud when its tool asks: whether it is connected, how many of its events wait to go, its sync's last error and when it happened, and the refusal that stopped its token asks.

## Requirements

### Requirement: An open store answers its sync health

An open store with the cloud as its backend SHALL answer its sync health whenever its tool asks, at once and with no call to the network: whether it is connected, the count of its events that wait to go, its sync's last error with when it happened, the refusal that stopped its token asks, and the cloud's refusal of its push. Each part SHALL be the one at the moment of the ask.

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
