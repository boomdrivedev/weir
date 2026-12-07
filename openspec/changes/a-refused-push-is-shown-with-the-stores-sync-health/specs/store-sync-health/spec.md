# Spec Delta

## MODIFIED Requirements

### Requirement: An open store answers its sync health

An open store with the cloud as its backend SHALL answer its sync health whenever its tool asks, at once and with no call to the network: whether it is connected, the count of its events that wait to go, its sync's last error with when it happened, the refusal that stopped its token asks, and the cloud's refusal of its push. Each part SHALL be the one at the moment of the ask.

#### Scenario: A store whose backend takes each event
- **WHEN** a store syncs with a backend that is connected and takes each push, and its tool commits a note and asks for the health once the backend holds the note
- **THEN** the health says connected, no event waits, no last error, no token refusal and no push refusal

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

## ADDED Requirements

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
