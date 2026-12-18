## MODIFIED Requirements

### Requirement: An open store answers its sync health

An open store with the cloud as its backend SHALL answer its sync health whenever its tool asks, at once and with no call to the network: whether it is connected, the count of its events that wait to go, its sync's last error with when it happened, the refusal that stopped its token asks, the cloud's refusal of its push, and the object's last answer to a push. Each part SHALL be the one at the moment of the ask.

#### Scenario: A store whose backend takes each event
- **WHEN** a store syncs with a backend that is connected and takes each push, and its tool commits a note and asks for the health once the backend holds the note
- **THEN** the health says connected, no event waits, no last error, no token refusal and no push refusal, its last answer is that the object took the push of 1 event, at a time no earlier than the store's opening, and it gives no words of what waits

### Requirement: A shut store answers that it is not connected

After a store's shut, its health SHALL say that it is not connected. Its count of events that wait, its last error, its token refusal, its push refusal and the object's last answer SHALL stay as they were at its shut.

#### Scenario: A store shut with an event that waits
- **WHEN** a store's backend fails each push, its tool commits a note, and then the tool shuts the store and asks for its health
- **THEN** the health says not connected, counts 1 event that waits, and holds the push's error as its last error

#### Scenario: A store shut while its push is refused
- **WHEN** a store's backend refuses each push as the cloud's object does, with the words `v1.NoteWritten needs notes.write, which the caller does not hold`, its tool commits a note, and then the tool shuts the store and asks for its health
- **THEN** the health says not connected, counts 1 event that waits, its push refusal still names `v1.NoteWritten` with those words, and its last answer still says that the object refused the push, with those words

## ADDED Requirements

### Requirement: A store's health keeps the object's last answer to a push

A store's health SHALL keep the object's last answer to a push of one event or more, with the time on the store's clock at which it came: that the object took the push and of how many events, that it is ahead of the push, or that it refused it, with the cloud's words. A push that reaches no object SHALL leave the answer as it was, and nothing else SHALL clear it while the store is open.

#### Scenario: The answer of a server that is ahead
- **WHEN** a store's backend answers the store's first push of a note that the server is ahead, with LiveStore's minimum expected 2 and provided 1
- **THEN** while the note waits, the health's last answer is `the object is ahead of the push (ServerAheadError: minimum expected 2, provided 1), so the sync pulls again from the store's head`, and it has no last error

#### Scenario: A push that the cloud refuses
- **WHEN** a store's backend refuses each push as the cloud's object does, with the words `v1.NoteWritten needs notes.write, which the caller does not hold`, and its tool commits a note
- **THEN** the health's last answer is `the object refused the push: ` and those words

### Requirement: A store's health gives the words of what waits

A store's health SHALL give, where events of the store wait to go, words that name the store, how many of its events its object has not taken, the object's last answer to a push with its time or that no push has had one, that the store is not connected where it is not, and the sync's last error with its time where there is one. Where no event waits, it SHALL give no words.

#### Scenario: The words of what waits
- **WHEN** the health of `notes_d1` is connected, counts 1 event that waits and holds no last error, and its last answer came at `2026-12-18T03:35:20Z` saying that the object is ahead of the push
- **THEN** its words are `the store notes_d1 holds 1 event that its object has not taken; the object's last answer to a push of the store, at 2026-12-18T03:35:20Z: ` and that answer

#### Scenario: The words of a store that is not connected
- **WHEN** the health of `notes_d1` is not connected, counts 2 events that wait, holds no last answer, and holds the last error `IsOfflineError: socket closed` at `2026-12-18T03:35:20Z`
- **THEN** its words are `the store notes_d1 holds 2 events that its object has not taken; no push of the store has had an answer from the object; the store is not connected to its object; the sync's last error, at 2026-12-18T03:35:20Z: IsOfflineError: socket closed`
