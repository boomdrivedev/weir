## ADDED Requirements

### Requirement: A push that meets a server ahead pulls again

Where the store's object answers a push that it is ahead, the store's sync SHALL end its pull, pull the events after the store's head after LiveStore's backoff, rebase its waiting events on them and push them again, with no act of the tool and no later event or page. Each event SHALL reach the object once, and the store SHALL stay open.

#### Scenario: Two clients of one store
- **WHEN** two clients of one store sync with its object, which leaves the second's first live pull off its list, the first commits a note that the object takes, and the second then commits a note whose push the object answers that it is ahead
- **THEN** within 10 seconds the object holds the first's note at 1 and the second's at 2, each once, no event waits on either client, both hold both notes, the second's sync has no last error, and the second opened one socket

#### Scenario: A socket that drops between the answer and the retry
- **WHEN** the same order runs, and the object closes the second's socket right after it answers the second's push that it is ahead
- **THEN** within 10 seconds the object holds the first's note at 1 and the second's at 2, each once, no event waits on either client, and the second's last pull is on its second socket, from its head

### Requirement: A push that the object takes comes back through the pull

Where no pull of the store brings back the last event of a push that its object took within 5 seconds, the store's sync SHALL end its pull, and pull the events after the store's head after LiveStore's backoff, so that no event that the object holds waits on the store.

#### Scenario: A publish and a follow back to back
- **WHEN** one client of a store commits a note that the object takes, and shuts, and then opens the store again from the same folders, and commits a second note as soon as its pull reaches the object, which lists that pull only after the next push it takes
- **THEN** within 10 seconds the object holds the first note at 1 and the second at 2, each once, no event waits on the client, and the client opened two sockets

### Requirement: A closed socket is opened again

While a store with the cloud as its backend is open, its sync SHALL open its socket again once it is closed, after LiveStore's backoff with jitter, a second at first and at most 30 seconds, whether or not a pull or a push of the store opens it, until it is open or the store shuts.

#### Scenario: A socket that closes with nothing to open it
- **WHEN** a connected store's backend falls, and no pull or push of the store opens it again
- **THEN** the store's health says connected again between 0.7 and 2 seconds after it said not connected

#### Scenario: A socket that closes as a page comes
- **WHEN** two clients of one store sync with its object, the object closes the second's socket right after it sends it the page of the first's note, and the second then commits a note
- **THEN** within 10 seconds the object holds the first's note at 1 and the second's at 2, each once, no event waits on the second, and the second opened two sockets
