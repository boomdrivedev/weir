# Design

## Context

See proposal.md for why. The store's sync health is read from
LiveStore's leader and from a watch of weir-resident's on LiveStore's
backend, and the token refusal lives in the health's memory, which the
header provider reads before each ask
(`a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend@198bced1ed5c`).
The sync keeps the cloud's typed refusal of its token for an hour, and
no other failure of the ask
(`a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour@829ea74a901e`).
The backend of a synced store gives a pull's unknown error or panic as
a pull that reached no object, and a push's panic as a failed push, so
that the leader can run under `OnSyncError::Shutdown`
(`a-stores-leader-records-its-cause-and-pulls-again-after-a-failed-pull@2f671635d510`).

## Goals / Non-Goals

**Goals:**

- The health and the sync say the same thing of a store's token
  refusal at each moment.
- The health stays as it was at the shut
  (`store-sync-health`: A shut store answers that it is not connected).

**Non-Goals:**

- A change to how long the sync keeps the refusal, or to which failure
  it keeps.

## Decisions

### 1. The refusal is kept in the health's memory, with its time

The memory keeps the refusal's words and its time on tokio's clock.
Before each ask, the header provider reads the refusal; one that is
`REFUSAL_KEPT_FOR` old or older is dropped, and the provider asks. The
health reads the refusal that the memory keeps, so it names the refusal
from the moment of the refusal to the first ask after the hour.

Not taken: the health drops a refusal by its age at each read. The
health of a store shut within the hour would then change after the
shut, and the health would say that no refusal holds while the sync
has not yet asked.

### 2. The watch wraps the backend that the retries give

`leader_sync` gives the leader `watched(memory, tried_again(make(..)))`.
The watch sees each failure as the leader meets it: a pull's unknown
error as a pull that reached no object, whose words hold the unknown
error's, and a panic in a pull or a push as a failure with the panic's
words.

Not taken: the retries wrap the watch. The watch would see a pull's
unknown error in its own words alone, but a panic would unwind through
the watch and reach the health as no failure at all.

## Risks / Trade-offs

- For up to LiveStore's backoff after the hour, the health names a
  refusal that the sync no longer holds to; the next connection's ask
  drops it or keeps the cloud's next refusal.
- A pull's unknown error reaches the health inside the words of a pull
  that reached no object.
